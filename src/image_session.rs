//! Image session: the in-progress operation of choosing, preparing, and embedding an image into
//! the open note, including its pending state and any error.
//!
//! The session owns the injectable [`ImagePicker`] seam, the asynchronous JPEG re-encode job
//! (latest request wins), and the user-facing error copy. It never touches the UI runtime,
//! screens, documents or editing sessions; operations return an explicit [`ImageEffect`] for the
//! app coordinator to apply.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use crate::image_picker::{ImagePickError, ImagePicker, PickOutcome};
use crate::images::{self, EmbedError};
use crate::strings;

/// How often the app poll checks an asynchronous platform picker for its result.
const PICK_POLL_INTERVAL: Duration = Duration::from_millis(250);
/// How often the app poll checks an active background encode job for its result.
const ENCODE_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// Worker thread name for background image decode/re-encode jobs.
const ENCODE_THREAD_NAME: &str = "amarkdown-image-encode";
/// Upper bound for one background encode job, so a hung worker degrades to an error instead of
/// leaving the session pending forever.
const ENCODE_TIMEOUT: Duration = Duration::from_secs(30);

/// A background image decode/re-encode job whose result is collected by [`ImageSession::poll`].
struct ImageJob {
    result: Receiver<Result<Vec<u8>, EmbedError>>,
    name: Option<String>,
    started: Instant,
}

/// Observable outcome of an image-session operation, applied by the app coordinator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageEffect {
    /// True when image-session state changed and a redraw/poll wake is due.
    pub changed: bool,
    /// Close the slash palette and return focus to the source editor (only while embeddable).
    pub close_palette_focus: bool,
    /// Markdown image syntax to insert at the editor caret (only while embeddable).
    pub insert_markdown: Option<String>,
}

impl ImageEffect {
    /// An effect that changes nothing and requests no UI action.
    pub fn none() -> Self {
        Self::default()
    }

    fn changed_only() -> Self {
        Self {
            changed: true,
            ..Self::default()
        }
    }

    fn close_focus() -> Self {
        Self {
            changed: true,
            close_palette_focus: true,
            insert_markdown: None,
        }
    }

    fn merge(&mut self, other: Self) {
        self.changed |= other.changed;
        self.close_palette_focus |= other.close_palette_focus;
        if other.insert_markdown.is_some() {
            self.insert_markdown = other.insert_markdown;
        }
    }
}

/// The in-progress image choice/preparation/embedding operation for the open note.
pub struct ImageSession {
    /// Platform image picker seam (fixed local file on host/headless; system picker on Android).
    picker: Box<dyn ImagePicker>,
    /// True while an asynchronous platform picker is open and its result is polled.
    pick_pending: bool,
    /// Background decode/re-encode job for a picked or pasted image.
    job: Option<ImageJob>,
    /// Non-blocking image warning shown on the edit screen until the next successful embed.
    error: Option<&'static str>,
}

impl ImageSession {
    /// Builds an idle image session around the platform picker seam.
    pub fn new(picker: Box<dyn ImagePicker>) -> Self {
        Self {
            picker,
            pick_pending: false,
            job: None,
            error: None,
        }
    }

    /// Starts the platform picker flow, clearing any previous error. Picked bytes go through the
    /// shared re-encode pipeline; pending/cancel/failure close the palette and refocus the editor.
    pub fn request_pick(&mut self) -> ImageEffect {
        self.error = None;
        let outcome = self.picker.pick();
        self.apply_pick_outcome(outcome)
    }

    /// Starts a background re-encode job for image bytes (picked or pasted), replacing any active
    /// job so the latest request wins. Thread-creation failure falls back to encoding synchronously
    /// and returns the resulting insertion/error effect.
    pub fn embed_bytes(&mut self, bytes: &[u8], name: Option<&str>) -> ImageEffect {
        self.error = None;
        // Dropping the previous receiver cancels any older in-flight job/result (latest wins).
        self.job = None;
        let owned = bytes.to_vec();
        let (sender, receiver) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name(ENCODE_THREAD_NAME.to_owned())
            .spawn(move || {
                let result = images::encode_image_for_embed(&owned);
                let _ = sender.send(result);
            });
        if spawned.is_err() {
            let result = images::encode_image_for_embed(bytes);
            return self.finish_job(result, name.map(str::to_owned));
        }
        self.job = Some(ImageJob {
            result: receiver,
            name: name.map(str::to_owned),
            started: Instant::now(),
        });
        ImageEffect::changed_only()
    }

    /// Polls one asynchronous picker result and/or one active encode job for a one-shot result.
    pub fn poll(&mut self) -> ImageEffect {
        let mut effect = ImageEffect::none();
        if self.pick_pending
            && let Some(outcome) = self.picker.take_result()
        {
            self.pick_pending = false;
            effect.merge(self.apply_pick_outcome(outcome));
        }
        if self.job.is_some() {
            let timed_out = self
                .job
                .as_ref()
                .is_some_and(|job| job.started.elapsed() >= ENCODE_TIMEOUT);
            if timed_out {
                let job = self.job.take().expect("checked above");
                effect.merge(self.finish_job(Err(EmbedError::Timeout), job.name));
            } else {
                let received = self.job.as_ref().expect("checked above").result.try_recv();
                match received {
                    Ok(result) => {
                        let job = self.job.take().expect("checked above");
                        effect.merge(self.finish_job(result, job.name));
                    }
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        let job = self.job.take().expect("checked above");
                        effect.merge(self.finish_job(Err(EmbedError::InvalidImage), job.name));
                    }
                }
            }
        }
        effect
    }

    /// The non-blocking edit-screen image warning, if any.
    pub fn error(&self) -> Option<&'static str> {
        self.error
    }

    /// True while an asynchronous platform picker is open and its result is polled.
    pub fn pick_pending(&self) -> bool {
        self.pick_pending
    }

    /// True while a picked/pasted image is still being decoded and re-encoded in the background.
    pub fn encoding(&self) -> bool {
        self.job.is_some()
    }

    /// Poll wake interval while work is pending: 50 ms for an encode job, else 250 ms for a platform
    /// picker, else none.
    pub fn poll_interval(&self) -> Option<Duration> {
        if self.job.is_some() {
            Some(ENCODE_POLL_INTERVAL)
        } else if self.pick_pending {
            Some(PICK_POLL_INTERVAL)
        } else {
            None
        }
    }

    /// Discards pending picker/job work and clears any error (used on navigation).
    pub fn reset(&mut self) {
        self.error = None;
        self.pick_pending = false;
        self.job = None;
    }

    fn apply_pick_outcome(&mut self, outcome: PickOutcome) -> ImageEffect {
        match outcome {
            PickOutcome::Picked(image) => {
                self.pick_pending = false;
                self.embed_bytes(&image.bytes, image.name.as_deref())
            }
            PickOutcome::Pending => {
                self.pick_pending = true;
                ImageEffect::close_focus()
            }
            PickOutcome::Cancelled => {
                self.pick_pending = false;
                ImageEffect::close_focus()
            }
            PickOutcome::Failed(error) => {
                self.pick_pending = false;
                self.error = Some(pick_error_message(error));
                ImageEffect::close_focus()
            }
        }
    }

    fn finish_job(
        &mut self,
        result: Result<Vec<u8>, EmbedError>,
        name: Option<String>,
    ) -> ImageEffect {
        match result {
            Ok(jpeg) => {
                let alt = images::sanitize_alt(name.as_deref());
                let data_url = images::jpeg_data_url(&jpeg);
                let markdown = images::markdown_image(&alt, &data_url);
                self.error = None;
                ImageEffect {
                    changed: true,
                    close_palette_focus: true,
                    insert_markdown: Some(markdown),
                }
            }
            Err(error) => {
                self.error = Some(error.message());
                ImageEffect::close_focus()
            }
        }
    }
}

fn pick_error_message(error: ImagePickError) -> &'static str {
    match error {
        ImagePickError::PickerUnavailable => strings::IMAGE_ERROR_PICKER,
        ImagePickError::ReadFailed => strings::IMAGE_ERROR_READ,
        ImagePickError::TooLarge => strings::IMAGE_ERROR_TOO_LARGE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_picker::FileImagePicker;

    #[test]
    fn hung_encode_job_times_out_with_error_instead_of_pending_forever() {
        let mut session = ImageSession::new(Box::new(FileImagePicker::unset()));
        let (_sender, receiver) = mpsc::channel();
        session.job = Some(ImageJob {
            result: receiver,
            name: Some("slow.png".to_owned()),
            started: Instant::now() - ENCODE_TIMEOUT - Duration::from_millis(1),
        });

        let effect = session.poll();
        assert!(effect.changed);
        assert!(!session.encoding(), "timed-out job is cleared");
        assert_eq!(session.error(), Some(strings::IMAGE_ERROR_TIMEOUT));
    }
}
