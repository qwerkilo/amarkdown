//! Ticket 03 acceptance tests driven through the headless Rune app seam: first-run onboarding
//! with a folder picker, persisted authorization launching straight into the library, and
//! revoked/unreachable folder prompting for a reselect. The platform SAF bridge is represented by
//! a scripted root backend backed by a real temp directory, so listing and preview read real
//! files through the same `RootBackend` seam Android's SAF provider implements.

mod common;

use common::*;

use std::path::Path;
use std::sync::{Arc, Mutex};

use amarkdown::State;
use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderError, FolderState, NotesRoot, RootBackend};
use amarkdown::strings;

struct FakeControlState {
    access: FolderState,
    picks: usize,
    grant_on_pick: bool,
    pick_launches: bool,
    pending_error: Option<FolderError>,
}

/// Shared handle a test uses to inspect picker requests and change authorization mid-session.
#[derive(Clone)]
struct FakeControl(Arc<Mutex<FakeControlState>>);

impl FakeControl {
    fn new(access: FolderState, grant_on_pick: bool) -> Self {
        Self(Arc::new(Mutex::new(FakeControlState {
            access,
            picks: 0,
            grant_on_pick,
            pick_launches: true,
            pending_error: None,
        })))
    }

    fn set(&self, access: FolderState) {
        self.0.lock().unwrap().access = access;
    }

    fn set_pick_launches(&self, launches: bool) {
        self.0.lock().unwrap().pick_launches = launches;
    }

    fn set_pending_error(&self, error: Option<FolderError>) {
        self.0.lock().unwrap().pending_error = error;
    }

    fn picks(&self) -> usize {
        self.0.lock().unwrap().picks
    }
}

/// A scripted stand-in for the Android SAF provider: content comes from a real temp directory,
/// while folder authorization and picking follow the test's script.
struct FakeSaf {
    dir: LocalDir,
    control: FakeControl,
}

impl FakeSaf {
    fn new(root: &Path, control: &FakeControl) -> Self {
        Self {
            dir: LocalDir::new(root),
            control: control.clone(),
        }
    }

    fn authorized(&self) -> bool {
        self.control.0.lock().unwrap().access == FolderState::Ready
    }
}

impl FileProvider for FakeSaf {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        if !self.authorized() {
            return Err(FileError::PermissionLost);
        }
        self.dir.list_dir(dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        if !self.authorized() {
            return Err(FileError::PermissionLost);
        }
        self.dir.read(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        if !self.authorized() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::write(&self.dir, name, bytes)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        if !self.authorized() {
            return Err(FileError::PermissionLost);
        }
        self.dir.read_text(name)
    }
}

impl RootBackend for FakeSaf {
    fn root_state(&self) -> FolderState {
        self.control.0.lock().unwrap().access
    }

    fn pick_folder(&self) -> bool {
        let mut state = self.control.0.lock().unwrap();
        state.picks += 1;
        if !state.pick_launches {
            return false;
        }
        if state.grant_on_pick {
            state.access = FolderState::Ready;
        }
        true
    }

    fn take_folder_error(&self) -> Option<FolderError> {
        self.control.0.lock().unwrap().pending_error.take()
    }
}

fn launch_saf(root: &Path, control: &FakeControl) -> rune::Runtime<State> {
    launch_state(
        State::with_root(NotesRoot::new(FakeSaf::new(root, control))),
        false,
    )
}

fn notes_fixture() -> TempRoot {
    let root = TempRoot::new("fixture");
    root.file("欢迎.md", "# 欢迎\n\n来自「我的笔记」的真实内容。\n");
    root.file("旅行/周末.md", "# 周末\n\n周六出发。\n");
    root
}

// ---------------------------------------------------------------------------------------------
// First run onboarding, persisted launch, revoked prompt.
// ---------------------------------------------------------------------------------------------

#[test]
fn first_run_onboards_and_opens_picker_then_lists_and_reads_real_files() {
    let files = notes_fixture();
    let control = FakeControl::new(FolderState::Unselected, true);
    let mut rt = launch_saf(files.path(), &control);

    let elements = rt.elements();
    assert!(has_text(&elements, strings::ONBOARD_TITLE));
    assert!(has_text(&elements, strings::ONBOARD_BODY));
    assert!(
        strings::ONBOARD_BODY.contains("我的笔记"),
        "onboarding explains the 「我的笔记」 folder"
    );
    let pick = rt
        .find_by_role("button", strings::PICK_FOLDER)
        .expect("onboarding exposes the folder picker action");
    assert_eq!(pick.role, "button");
    assert!(
        !has_text(&elements, "欢迎.md"),
        "file list stays hidden until a folder is authorized"
    );
    assert!(rt.find("library-empty").is_none());

    rt.click("pick-folder");
    assert_eq!(control.picks(), 1, "tap requests the native folder picker");
    pump(&mut rt);

    let elements = rt.elements();
    assert!(
        !has_text(&elements, strings::ONBOARD_TITLE),
        "onboarding dismissed after a folder is granted"
    );
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, "欢迎.md"));
    assert!(has_text(&elements, "周末.md"));
    assert!(has_text(&elements, "旅行"));

    rt.click_by_role("button", "欢迎.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_eq!(text_exact(&preview, "欢迎").role, "heading");
    assert!(has_text(&preview, "来自「我的笔记」的真实内容。"));
}

#[test]
fn persisted_folder_launches_straight_into_library_without_onboarding() {
    let files = notes_fixture();
    let control = FakeControl::new(FolderState::Ready, false);
    let mut rt = launch_saf(files.path(), &control);

    let elements = rt.elements();
    assert!(!has_text(&elements, strings::ONBOARD_TITLE));
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, "欢迎.md"));
    assert_eq!(control.picks(), 0, "persisted folder needs no picker");

    rt.click_by_role("button", "欢迎.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_eq!(text_exact(&preview, "欢迎").role, "heading");
    assert!(has_text(&preview, "来自「我的笔记」的真实内容。"));
}

#[test]
fn revoked_folder_shows_clear_prompt_and_reselect_returns_to_library() {
    let files = notes_fixture();
    let control = FakeControl::new(FolderState::Revoked, true);
    let mut rt = launch_saf(files.path(), &control);

    let elements = rt.elements();
    let gate = by_key(&elements, "folder-revoked");
    assert_eq!(gate.role, "alert");
    assert!(has_text(&elements, strings::REVOKED_TITLE));
    assert!(has_text(&elements, strings::REVOKED_BODY));
    assert!(
        rt.find_by_role("button", strings::RESELECT_FOLDER).is_ok(),
        "revoked state offers to reselect the folder"
    );
    assert!(
        !has_text(&elements, "欢迎.md"),
        "no stale listing while access is revoked"
    );
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::REVOKED_TITLE),
        "revoked prompt is announced to accessibility services"
    );

    rt.click("pick-folder");
    assert_eq!(control.picks(), 1);
    pump(&mut rt);

    let elements = rt.elements();
    assert!(!has_text(&elements, strings::REVOKED_TITLE));
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, "欢迎.md"));
}

#[test]
fn revocation_while_browsing_switches_to_prompt_and_reselect_recovers() {
    let files = notes_fixture();
    let control = FakeControl::new(FolderState::Ready, true);
    let mut rt = launch_saf(files.path(), &control);

    rt.click_by_role("button", "欢迎.md");
    pump(&mut rt);
    assert_eq!(text_exact(&rt.elements(), "欢迎").role, "heading");

    control.set(FolderState::Revoked);
    // Authorization is re-checked on lifecycle transitions, not by a timer poll.
    rt.window_focus(false);
    rt.frame(0.0);
    rt.window_focus(true);
    pump(&mut rt);
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "folder-revoked").role, "alert");
    assert!(has_text(&elements, strings::REVOKED_TITLE));
    assert!(has_text(&elements, strings::REVOKED_BODY));

    rt.click("pick-folder");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, "欢迎.md"));
}

#[test]
fn sync_while_folder_ready_keeps_preview_and_edit_screens() {
    let files = notes_fixture();
    let control = FakeControl::new(FolderState::Ready, false);
    let mut rt = launch_saf(files.path(), &control);

    rt.click_by_role("button", "欢迎.md");
    pump(&mut rt);
    assert_eq!(text_exact(&rt.elements(), "欢迎").role, "heading");

    // Focus return re-checks a folder that is still authorized: the preview stays put.
    rt.window_focus(false);
    rt.frame(0.0);
    rt.window_focus(true);
    pump(&mut rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    let elements = rt.elements();
    assert_eq!(text_exact(&elements, "欢迎").role, "heading");
    assert!(!has_text(&elements, strings::LIB_TITLE));

    // Same on the edit screen: a ready sync never forces navigation back to the library.
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok());
    rt.window_focus(false);
    rt.frame(0.0);
    rt.window_focus(true);
    pump(&mut rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok());
    assert!(!has_text(&rt.elements(), strings::LIB_TITLE));
}

#[test]
fn open_failure_while_folder_not_ready_keeps_gate_without_library_banner() {
    let files = notes_fixture();
    for folder_state in [FolderState::Unselected, FolderState::Revoked] {
        let control = FakeControl::new(folder_state, false);
        let mut rt = launch_saf(files.path(), &control);
        assert!(
            rt.find("library-error").is_none(),
            "{folder_state:?}: no banner on the gate"
        );

        rt.update(|s, _| {
            assert!(
                !s.open_note("欢迎.md"),
                "unauthorized read fails without entering preview"
            );
        });
        pump(&mut rt);
        let elements = rt.elements();
        assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Library);
        assert!(rt.state.session.doc().is_none());
        assert!(
            rt.find("library-error").is_none(),
            "{folder_state:?}: open failure must not surface a library banner while gated"
        );
        let gate = if folder_state == FolderState::Revoked {
            "folder-revoked"
        } else {
            "folder-onboarding"
        };
        let gate_el = by_key(&elements, gate);
        assert_eq!(
            gate_el.role,
            if folder_state == FolderState::Revoked {
                "alert"
            } else {
                "status"
            }
        );
    }
}

#[test]
fn folder_picker_launch_and_permission_failures_surface_gate_errors() {
    let files = notes_fixture();

    // Launch failure: the gate stays usable and shows a non-blocking error; retrying recovers.
    let control = FakeControl::new(FolderState::Unselected, true);
    control.set_pick_launches(false);
    let mut rt = launch_saf(files.path(), &control);
    rt.click("pick-folder");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::ONBOARD_TITLE));
    let error = by_key(&elements, "folder-gate-error");
    assert_eq!(error.role, "alert");
    assert_eq!(error.label.as_deref(), Some(strings::FOLDER_PICK_ERROR));
    assert!(has_text(&elements, strings::FOLDER_PICK_ERROR));
    assert!(!has_text(&elements, "欢迎.md"));
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::FOLDER_PICK_ERROR)
    );

    control.set_pick_launches(true);
    rt.click("pick-folder");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, "欢迎.md"));
    assert!(rt.find("folder-gate-error").is_none());

    // Persisted-permission rejection reported by the platform bridge surfaces on the next sync.
    let denied = FakeControl::new(FolderState::Unselected, true);
    denied.set_pending_error(Some(FolderError::PermissionDenied));
    let mut rt = launch_saf(files.path(), &denied);
    rt.window_focus(false);
    rt.frame(0.0);
    rt.window_focus(true);
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::ONBOARD_TITLE));
    let error = by_key(&elements, "folder-gate-error");
    assert_eq!(error.role, "alert");
    assert_eq!(
        error.label.as_deref(),
        Some(strings::FOLDER_PERMISSION_ERROR)
    );
}
