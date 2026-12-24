//! Ticket 03 acceptance tests driven through the headless Rune app seam: first-run onboarding
//! with a folder picker, persisted authorization launching straight into the library, and
//! revoked/unreachable folder prompting for a reselect. The platform SAF bridge is represented by
//! a scripted root backend backed by a real temp directory, so listing and preview read real
//! files through the same `RootBackend` seam Android's SAF provider implements.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use amarkdown::app;
use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderState, NotesRoot, RootBackend};
use amarkdown::strings;
use amarkdown::{State, view};
use rune::{ElementInfo, Env, Runtime};

const WINDOW: (f32, f32) = (390.0, 844.0);

// ---------------------------------------------------------------------------------------------
// Helpers: headless launch, temp files, scripted folder authorization backend.
// ---------------------------------------------------------------------------------------------

fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn launch(root: NotesRoot) -> Runtime<State> {
    let mut rt = Runtime::new(State::with_root(root), view, WINDOW, Env::new(false, 2.0));
    rt.poll = Some(app::poll);
    pump(&mut rt);
    rt
}

fn text_exact<'a>(elements: &'a [ElementInfo], exact: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.text.as_deref() == Some(exact))
        .unwrap_or_else(|| panic!("no text element equal to {exact:?}"))
}

fn has_text(elements: &[ElementInfo], exact: &str) -> bool {
    elements
        .iter()
        .any(|element| element.text.as_deref() == Some(exact))
}

fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?}"))
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "amarkdown-shell-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp notes root");
        Self { path }
    }

    fn file(&self, rel: &str, content: &str) {
        let path = self.path.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, content).expect("write fixture file");
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct FakeControlState {
    access: FolderState,
    picks: usize,
    grant_on_pick: bool,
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
        })))
    }

    fn set(&self, access: FolderState) {
        self.0.lock().unwrap().access = access;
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
        if state.grant_on_pick {
            state.access = FolderState::Ready;
        }
        true
    }

    fn watches_access(&self) -> bool {
        true
    }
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
    let mut rt = launch(NotesRoot::new(FakeSaf::new(files.path(), &control)));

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
    let mut rt = launch(NotesRoot::new(FakeSaf::new(files.path(), &control)));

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
    let mut rt = launch(NotesRoot::new(FakeSaf::new(files.path(), &control)));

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
    let mut rt = launch(NotesRoot::new(FakeSaf::new(files.path(), &control)));

    rt.click_by_role("button", "欢迎.md");
    pump(&mut rt);
    assert_eq!(text_exact(&rt.elements(), "欢迎").role, "heading");

    control.set(FolderState::Revoked);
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
