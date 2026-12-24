//! Platform image-source seam for embedding pictures: the host implementation reads a fixed
//! local image file (or cancels when unset), while Android launches the system picker through
//! the thin Kotlin shell (`ImageBridge`) and reads the chosen URI's bytes via ContentResolver.

use std::path::PathBuf;

/// Raw bytes of a chosen image plus its optional display name.
#[derive(Clone, Debug)]
pub struct PickedImage {
    pub bytes: Vec<u8>,
    pub name: Option<String>,
}

/// Why an image-pick attempt failed, so the editor can show distinct non-blocking copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImagePickError {
    /// The system picker could not be launched.
    PickerUnavailable,
    /// Reading the chosen URI's bytes failed (no data / I/O error).
    ReadFailed,
    /// The chosen image file exceeds the picker input size cap.
    TooLarge,
}

/// Result of asking the platform image picker for an image.
#[derive(Clone, Debug)]
pub enum PickOutcome {
    /// The user dismissed the picker: the document must stay untouched.
    Cancelled,
    /// An image was chosen; bytes still need decoding/re-encoding.
    Picked(PickedImage),
    /// The platform picker is open asynchronously; poll [`ImagePicker::take_result`].
    Pending,
    /// The picker could not be launched or the chosen image could not be read/embedded.
    Failed(ImagePickError),
}

/// Injectable platform seam for choosing an image. Host/headless builds use
/// [`FileImagePicker`]; Android implements it over JNI (`crate::android::image_picker`).
pub trait ImagePicker {
    /// Starts one pick request.
    fn pick(&mut self) -> PickOutcome;
    /// Takes the result of a previous [`PickOutcome::Pending`] pick, once available.
    fn take_result(&mut self) -> Option<PickOutcome> {
        None
    }
}

/// Host stand-in for the system photo picker: reads a fixed local image file. With no file
/// configured it acts as the user cancelling the picker.
#[derive(Clone, Debug, Default)]
pub struct FileImagePicker {
    path: Option<PathBuf>,
}

impl FileImagePicker {
    /// Reads the fixed local image at `path` when picked.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
        }
    }

    /// No file configured: every pick is treated as a cancellation.
    pub fn unset() -> Self {
        Self { path: None }
    }
}

impl ImagePicker for FileImagePicker {
    fn pick(&mut self) -> PickOutcome {
        let Some(path) = self.path.as_ref() else {
            return PickOutcome::Cancelled;
        };
        match std::fs::read(path) {
            Ok(bytes) => PickOutcome::Picked(PickedImage {
                bytes,
                name: path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_owned),
            }),
            Err(_) => PickOutcome::Failed(ImagePickError::ReadFailed),
        }
    }
}
