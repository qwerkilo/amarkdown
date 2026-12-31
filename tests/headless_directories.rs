//! Multi-directory browsing acceptance tests through the single headless app seam: persisted
//! authorized roots, add/switch/remove manager flows, active-root isolation and CRUD, revoked
//! active root recovery, picker cancellation/error preservation, accessibility/focus/geometry
//! and AppSurface overlay cleanup.

mod common;

use common::*;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderError, FolderState, NotesRoot, RootBackend, RootInfo};
use amarkdown::{State, strings};
use rune::{BackGestureEvent, Runtime};

struct FakeRoot {
    id: String,
    name: String,
    path: PathBuf,
}

enum PickScript {
    Grant {
        id: String,
        name: String,
        path: PathBuf,
    },
    Cancel,
    Error(FolderError),
}

struct FakeData {
    roots: Vec<FakeRoot>,
    active: Option<String>,
    revoked: HashSet<String>,
    revision: u64,
    pick: PickScript,
    pick_launches: bool,
    pending_error: Option<FolderError>,
    picks: usize,
}

#[derive(Clone)]
struct MultiControl(Arc<Mutex<FakeData>>);

impl MultiControl {
    fn new(roots: &[(&str, &str, &Path)], active: Option<&str>) -> Self {
        Self(Arc::new(Mutex::new(FakeData {
            roots: roots
                .iter()
                .map(|(id, name, path)| FakeRoot {
                    id: (*id).to_owned(),
                    name: (*name).to_owned(),
                    path: path.to_path_buf(),
                })
                .collect(),
            active: active.map(str::to_owned),
            revoked: HashSet::new(),
            revision: 0,
            pick: PickScript::Cancel,
            pick_launches: true,
            pending_error: None,
            picks: 0,
        })))
    }

    fn set_pick_grant(&self, id: &str, name: &str, path: &Path) {
        self.0.lock().unwrap().pick = PickScript::Grant {
            id: id.to_owned(),
            name: name.to_owned(),
            path: path.to_path_buf(),
        };
    }

    fn set_pick_cancel(&self) {
        self.0.lock().unwrap().pick = PickScript::Cancel;
    }

    fn set_pick_error(&self, error: FolderError) {
        self.0.lock().unwrap().pick = PickScript::Error(error);
    }

    fn set_pick_launches(&self, launches: bool) {
        self.0.lock().unwrap().pick_launches = launches;
    }

    fn revoke(&self, id: &str) {
        self.0.lock().unwrap().revoked.insert(id.to_owned());
    }

    fn restore(&self, id: &str) {
        self.0.lock().unwrap().revoked.remove(id);
    }

    fn picks(&self) -> usize {
        self.0.lock().unwrap().picks
    }
}

struct MultiRootBackend {
    control: MultiControl,
}

impl MultiRootBackend {
    fn active_dir(&self) -> Result<LocalDir, FileError> {
        let data = self.control.0.lock().unwrap();
        let active = data.active.as_deref().ok_or(FileError::PermissionLost)?;
        if data.revoked.contains(active) {
            return Err(FileError::PermissionLost);
        }
        let root = data
            .roots
            .iter()
            .find(|root| root.id == active)
            .ok_or(FileError::PermissionLost)?;
        Ok(LocalDir::new(&root.path))
    }
}

impl FileProvider for MultiRootBackend {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        self.active_dir()?.list_dir(dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.active_dir()?.read(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.active_dir()?.write(name, bytes)
    }

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.active_dir()?.create_file(name, bytes)
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        self.active_dir()?.create_dir(name)
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        self.active_dir()?.rename(from, to)
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        self.active_dir()?.delete(name)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.active_dir()?.read_text(name)
    }
}

impl RootBackend for MultiRootBackend {
    fn root_state(&self) -> FolderState {
        let data = self.control.0.lock().unwrap();
        if data.roots.is_empty() {
            return FolderState::Unselected;
        }
        let Some(active) = data.active.as_deref() else {
            return FolderState::Revoked;
        };
        if !data.roots.iter().any(|root| root.id == active) || data.revoked.contains(active) {
            return FolderState::Revoked;
        }
        FolderState::Ready
    }

    fn pick_folder(&self) -> bool {
        let mut data = self.control.0.lock().unwrap();
        data.picks += 1;
        if !data.pick_launches {
            return false;
        }
        let script = std::mem::replace(&mut data.pick, PickScript::Cancel);
        match script {
            PickScript::Grant { id, name, path } => {
                if let Some(existing) = data.roots.iter_mut().find(|root| root.id == id) {
                    existing.name = name;
                    existing.path = path;
                } else {
                    data.roots.push(FakeRoot {
                        id: id.clone(),
                        name,
                        path,
                    });
                }
                data.active = Some(id);
                data.revision += 1;
            }
            PickScript::Cancel => {}
            PickScript::Error(error) => {
                data.pending_error = Some(error);
            }
        }
        true
    }

    fn take_folder_error(&self) -> Option<FolderError> {
        self.control.0.lock().unwrap().pending_error.take()
    }

    fn roots(&self) -> Vec<RootInfo> {
        let data = self.control.0.lock().unwrap();
        data.roots
            .iter()
            .map(|root| RootInfo {
                id: root.id.clone(),
                name: root.name.clone(),
                active: data.active.as_deref() == Some(root.id.as_str()),
                removable: true,
            })
            .collect()
    }

    fn roots_revision(&self) -> u64 {
        self.control.0.lock().unwrap().revision
    }

    fn select_root(&mut self, id: &str) -> bool {
        let mut data = self.control.0.lock().unwrap();
        if !data.roots.iter().any(|root| root.id == id) {
            return false;
        }
        data.active = Some(id.to_owned());
        data.revision += 1;
        true
    }

    fn remove_root(&mut self, id: &str) -> bool {
        let mut data = self.control.0.lock().unwrap();
        let Some(index) = data.roots.iter().position(|root| root.id == id) else {
            return false;
        };
        let removed_active = data.active.as_deref() == Some(id);
        data.roots.remove(index);
        if removed_active {
            data.active = data.roots.first().map(|root| root.id.clone());
        }
        data.revoked.remove(id);
        data.revision += 1;
        true
    }
}

fn launch_multi(control: &MultiControl, size: (f32, f32)) -> Runtime<State> {
    let backend = MultiRootBackend {
        control: control.clone(),
    };
    launch_state_in(State::with_root(NotesRoot::new(backend)), false, size)
}

fn open_manager(rt: &mut Runtime<State>) {
    tap_button(rt, strings::LIB_PATH);
    assert!(
        rt.find_by_role("dialog", strings::DIRECTORY).is_ok(),
        "path pill opens the directory manager"
    );
}

fn manager_root_names(rt: &Runtime<State>) -> Vec<String> {
    let elements = rt.elements();
    let mut names = Vec::new();
    let mut index = 0;
    while let Some(root) = elements.iter().find(|element| {
        !element.exiting && element.key.as_deref() == Some(&format!("directory-root-{index}"))
    }) {
        let prefix = format!("{}/", root.path);
        let name = elements
            .iter()
            .find(|element| {
                !element.exiting
                    && element.path.starts_with(&prefix)
                    && element
                        .text
                        .as_deref()
                        .is_some_and(|text| text != strings::DIRECTORY_ACTIVE)
            })
            .and_then(|element| element.text.clone())
            .unwrap_or_else(|| panic!("root card {index} has a directory name"));
        names.push(name);
        index += 1;
    }
    names
}

fn fixture_pair() -> (TempRoot, TempRoot) {
    let a = TempRoot::new("multi-a");
    a.file("甲笔记.md", "# 甲\n\n甲正文。\n");
    a.file("共享.md", "# 甲共享\n\n来自甲目录。\n");
    let b = TempRoot::new("multi-b");
    b.file("乙笔记.md", "# 乙\n\n乙正文。\n");
    b.file("共享.md", "# 乙共享\n\n来自乙目录。\n");
    (a, b)
}

#[test]
fn first_pick_creates_active_root_and_empty_gate_has_no_manager_entry() {
    let a = TempRoot::new("multi-first");
    a.file("欢迎.md", "# 欢迎\n\n第一目录。\n");
    let control = MultiControl::new(&[], None);
    control.set_pick_grant("tree://a", "甲目录", a.path());
    let mut rt = launch_multi(&control, WINDOW);

    assert!(has_text(&rt.elements(), strings::ONBOARD_TITLE));
    tap_button(&mut rt, strings::SETTINGS);
    let settings = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings dialog");
    assert!(
        rt.find_by_role_in(&settings.path, "button", strings::DIRECTORY)
            .is_err(),
        "empty gate does not expose the directory manager"
    );
    tap_button(&mut rt, strings::CLOSE);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());

    tap_button(&mut rt, strings::PICK_FOLDER);
    pump(&mut rt);
    assert_eq!(control.picks(), 1);
    assert!(!has_text(&rt.elements(), strings::ONBOARD_TITLE));
    assert!(has_text(&rt.elements(), "欢迎.md"));
    assert!(rt.find_by_role("button", "欢迎.md").is_ok());

    open_manager(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "甲目录"));
    assert!(has_text(&elements, strings::DIRECTORY_ACTIVE));
    assert!(
        rt.find_by_role("button", &strings::directory_remove_label("甲目录"))
            .is_ok()
    );
    assert!(
        rt.find_by_role("button", &strings::directory_switch_label("甲目录"))
            .is_err(),
        "active root has no switch action"
    );
}

#[test]
fn add_second_root_keeps_first_switches_roots_and_isolates_search_crud() {
    let (a, b) = fixture_pair();
    let control = MultiControl::new(&[("tree://a", "甲目录", a.path())], Some("tree://a"));
    control.set_pick_grant("tree://b", "乙目录", b.path());
    let mut rt = launch_multi(&control, WINDOW);

    assert!(has_text(&rt.elements(), "甲笔记.md"));
    assert!(!has_text(&rt.elements(), "乙笔记.md"));

    // Open a shared-name note in A so switching roots must clear the current document.
    open_card(&mut rt, "共享.md");
    pump(&mut rt);
    assert!(has_text_containing(&rt.elements(), "来自甲目录。"));
    tap_button(&mut rt, strings::BACK);
    assert!(has_role_name(&rt, "image", strings::CURRENT_FILE));

    // Search in A, then add B from the manager; B becomes active and the manager closes.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "甲");
    assert!(has_text_containing(&rt.elements(), "1 个匹配"));
    open_manager(&mut rt);
    assert_eq!(manager_root_names(&rt), ["甲目录"]);
    tap_button(&mut rt, strings::DIRECTORY_ADD);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    let elements = rt.elements();
    assert!(has_text(&elements, "乙笔记.md"));
    assert!(!has_text(&elements, "甲笔记.md"));
    assert!(
        !has_role_name(&rt, "image", strings::CURRENT_FILE),
        "switching active root clears the previous root's open document marker"
    );
    assert_eq!(
        input_text(&rt, strings::SEARCH_NOTES),
        "",
        "switching active root clears the search query"
    );

    // Both roots persist; B is active and A can be switched to.
    open_manager(&mut rt);
    assert_eq!(manager_root_names(&rt), ["甲目录", "乙目录"]);
    assert!(
        rt.find_by_role("button", &strings::directory_switch_label("甲目录"))
            .is_ok()
    );
    assert!(
        rt.find_by_role("button", &strings::directory_switch_label("乙目录"))
            .is_err()
    );
    tap_button(&mut rt, &strings::directory_switch_label("甲目录"));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(has_text(&rt.elements(), "甲笔记.md"));
    assert!(!has_text(&rt.elements(), "乙笔记.md"));
    assert!(
        !has_role_name(&rt, "image", strings::CURRENT_FILE),
        "returning to A does not resurrect the old open-document marker"
    );

    // Search is scoped to the active root only.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "乙");
    assert!(has_text(&rt.elements(), strings::NO_SEARCH_MATCHES));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "甲");
    assert!(has_text_containing(&rt.elements(), "1 个匹配"));
    tap_button(&mut rt, strings::CLEAR_SEARCH);

    // Create and edit a note in A; bytes land in A only and survive switching to B and back.
    tap_button(&mut rt, strings::NEW);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "持久化");
    tap_button(&mut rt, strings::CREATE);
    pump(&mut rt);
    type_text(&mut rt, "# 甲持久");
    pump(&mut rt);
    assert_eq!(a.read_text("持久化.md"), "# 甲持久");
    assert!(!b.path().join("持久化.md").exists());
    tap_button(&mut rt, strings::BACK);

    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_switch_label("乙目录"));
    pump(&mut rt);
    assert!(!has_text(&rt.elements(), "持久化.md"));
    open_card(&mut rt, "共享.md");
    pump(&mut rt);
    assert!(has_text_containing(&rt.elements(), "来自乙目录。"));
    tap_button(&mut rt, strings::BACK);

    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_switch_label("甲目录"));
    pump(&mut rt);
    assert!(has_text(&rt.elements(), "持久化.md"));
    open_card(&mut rt, "共享.md");
    pump(&mut rt);
    assert!(has_text_containing(&rt.elements(), "来自甲目录。"));
    tap_button(&mut rt, strings::BACK);
    open_card(&mut rt, "持久化.md");
    pump(&mut rt);
    assert!(has_text(&rt.elements(), "甲持久"));

    // Removing the inactive root B keeps the manager open and never deletes B's files.
    tap_button(&mut rt, strings::BACK);
    open_manager(&mut rt);
    let b_before = b.bytes("乙笔记.md");
    tap_button(&mut rt, &strings::directory_remove_label("乙目录"));
    assert!(
        rt.find_by_role("dialog", strings::DIRECTORY).is_ok(),
        "removing an inactive root refreshes the open manager"
    );
    assert_eq!(manager_root_names(&rt), ["甲目录"]);
    assert_eq!(b.bytes("乙笔记.md"), b_before);

    // Removing the last (active) root returns to the onboarding gate without deleting files.
    tap_button(&mut rt, &strings::directory_remove_label("甲目录"));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(has_text(&rt.elements(), strings::ONBOARD_TITLE));
    assert!(!has_text(&rt.elements(), "甲笔记.md"));
    assert!(a.path().join("甲笔记.md").is_file());
    assert!(a.path().join("持久化.md").is_file());
    assert_eq!(b.bytes("乙笔记.md"), b_before);
}

#[test]
fn multi_directory_instant_preview_inline_edits_stay_in_active_root() {
    let (a, b) = fixture_pair();
    let control = MultiControl::new(
        &[
            ("tree://a", "甲目录", a.path()),
            ("tree://b", "乙目录", b.path()),
        ],
        Some("tree://a"),
    );
    let mut rt = launch_multi(&control, WINDOW);

    // Inline-edit a paragraph in A: autosave writes only into A's shared-name note.
    open_card(&mut rt, "共享.md");
    rt.click_by_role(
        "article",
        &strings::edit_block_label(2, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.15);
    type_text(&mut rt, "甲增");
    advance(&mut rt, 0.8);
    assert_eq!(a.read_text("共享.md"), "# 甲共享\n\n来自甲目录。甲增\n");
    assert_eq!(b.read_text("共享.md"), "# 乙共享\n\n来自乙目录。\n");
    tap_button(&mut rt, strings::BACK);

    // Switch to B: the same-named note opens B's content and inline edits stay in B.
    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_switch_label("乙目录"));
    pump(&mut rt);
    open_card(&mut rt, "共享.md");
    assert!(has_text_containing(&rt.elements(), "来自乙目录。"));
    rt.click_by_role(
        "article",
        &strings::edit_block_label(2, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.15);
    type_text(&mut rt, "乙增");
    advance(&mut rt, 0.8);
    assert_eq!(b.read_text("共享.md"), "# 乙共享\n\n来自乙目录。乙增\n");
    assert_eq!(a.read_text("共享.md"), "# 甲共享\n\n来自甲目录。甲增\n");
    tap_button(&mut rt, strings::BACK);

    // Switching back to A shows A's edited bytes with a clean idle instant preview.
    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_switch_label("甲目录"));
    pump(&mut rt);
    open_card(&mut rt, "共享.md");
    assert!(has_text_containing(&rt.elements(), "来自甲目录。甲增"));
    assert!(!has_text_containing(&rt.elements(), "乙增"));
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "a root switch does not leak an active inline editor into the other root's note"
    );
}

#[test]
fn removing_active_root_switches_to_remaining_root_and_keeps_files() {
    let (a, b) = fixture_pair();
    let control = MultiControl::new(
        &[
            ("tree://a", "甲目录", a.path()),
            ("tree://b", "乙目录", b.path()),
        ],
        Some("tree://a"),
    );
    let mut rt = launch_multi(&control, WINDOW);
    assert!(has_text(&rt.elements(), "甲笔记.md"));

    let a_before = a.bytes("甲笔记.md");
    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_remove_label("甲目录"));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(has_text(&rt.elements(), "乙笔记.md"));
    assert!(!has_text(&rt.elements(), "甲笔记.md"));
    assert_eq!(a.bytes("甲笔记.md"), a_before);

    open_manager(&mut rt);
    assert_eq!(manager_root_names(&rt), ["乙目录"]);
    assert!(has_text(&rt.elements(), strings::DIRECTORY_ACTIVE));
    assert!(
        rt.find_by_role("button", &strings::directory_remove_label("甲目录"))
            .is_err()
    );
}

#[test]
fn picker_cancel_and_errors_preserve_roots_and_show_manager_error() {
    let (a, b) = fixture_pair();
    let control = MultiControl::new(&[("tree://a", "甲目录", a.path())], Some("tree://a"));
    let mut rt = launch_multi(&control, WINDOW);
    open_manager(&mut rt);
    let revision_before = control.0.lock().unwrap().revision;

    // Cancel: picker launches, nothing changes, manager stays open.
    control.set_pick_cancel();
    tap_button(&mut rt, strings::DIRECTORY_ADD);
    pump(&mut rt);
    assert_eq!(control.picks(), 1);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_ok());
    assert_eq!(manager_root_names(&rt), ["甲目录"]);
    assert_eq!(control.0.lock().unwrap().revision, revision_before);
    assert!(rt.find("directory-manager-error").is_none());

    // Permission error from the platform picker result preserves roots and surfaces the error.
    control.set_pick_error(FolderError::PermissionDenied);
    tap_button(&mut rt, strings::DIRECTORY_ADD);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_ok());
    assert_eq!(manager_root_names(&rt), ["甲目录"]);
    let elements = rt.elements();
    let error = by_key(&elements, "directory-manager-error");
    assert_eq!(error.role, "alert");
    assert_eq!(
        error.label.as_deref(),
        Some(strings::FOLDER_PERMISSION_ERROR)
    );
    assert_eq!(control.0.lock().unwrap().revision, revision_before);

    // Launch failure also preserves roots and replaces the error copy.
    control.set_pick_launches(false);
    tap_button(&mut rt, strings::DIRECTORY_ADD);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_ok());
    assert_eq!(manager_root_names(&rt), ["甲目录"]);
    let elements = rt.elements();
    let error = by_key(&elements, "directory-manager-error");
    assert_eq!(error.label.as_deref(), Some(strings::FOLDER_PICK_ERROR));

    // Recovering from failure and adding B works from the still-open manager.
    control.set_pick_launches(true);
    control.set_pick_grant("tree://b", "乙目录", b.path());
    tap_button(&mut rt, strings::DIRECTORY_ADD);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(has_text(&rt.elements(), "乙笔记.md"));
    assert!(!has_text(&rt.elements(), "甲笔记.md"));
}

#[test]
fn revoked_active_root_gate_exposes_manager_and_can_switch_or_remove_to_other_root() {
    let (a, b) = fixture_pair();
    let control = MultiControl::new(
        &[
            ("tree://a", "甲目录", a.path()),
            ("tree://b", "乙目录", b.path()),
        ],
        Some("tree://a"),
    );
    control.revoke("tree://a");
    let mut rt = launch_multi(&control, WINDOW);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));

    // Settings -> 目录 exposes the manager on the revoked gate.
    tap_button(&mut rt, strings::SETTINGS);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    tap_button(&mut rt, strings::DIRECTORY);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_ok());
    assert_eq!(manager_root_names(&rt), ["甲目录", "乙目录"]);
    assert!(has_text(&rt.elements(), strings::DIRECTORY_ACTIVE));
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());

    // Path pill on the gate also opens the manager; switching to B leaves the gate.
    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_switch_label("乙目录"));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(!has_text(&rt.elements(), strings::REVOKED_TITLE));
    assert!(has_text(&rt.elements(), "乙笔记.md"));

    // Removing the active revoked root on the gate switches directly to the remaining root.
    control.restore("tree://a");
    control.revoke("tree://b");
    rt.window_focus(false);
    rt.frame(0.0);
    rt.window_focus(true);
    pump(&mut rt);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    open_manager(&mut rt);
    tap_button(&mut rt, &strings::directory_remove_label("乙目录"));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
    assert!(has_text(&rt.elements(), "甲笔记.md"));
    assert!(!has_text(&rt.elements(), strings::REVOKED_TITLE));
}

#[test]
fn host_local_dir_stays_single_root_in_the_directory_manager() {
    let root = TempRoot::new("multi-host");
    root.file("本地.md", "# 本地\n\n正文。\n");
    let mut rt = launch_in(root.path());

    open_manager(&mut rt);
    assert_eq!(manager_root_names(&rt), [strings::DEFAULT_ROOT_NAME]);
    assert!(has_text(&rt.elements(), strings::DIRECTORY_ACTIVE));
    assert!(
        rt.find_by_role(
            "button",
            &strings::directory_switch_label(strings::DEFAULT_ROOT_NAME)
        )
        .is_err()
    );
    assert!(
        rt.find_by_role(
            "button",
            &strings::directory_remove_label(strings::DEFAULT_ROOT_NAME)
        )
        .is_err(),
        "host LocalDir root is not removable"
    );
    assert!(rt.find_by_role("button", strings::DIRECTORY_ADD).is_ok());
    press_escape(&mut rt);
    tap_button(&mut rt, strings::SETTINGS);
    let settings = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings dialog");
    assert!(
        rt.find_by_role_in(&settings.path, "button", strings::DIRECTORY)
            .is_ok()
    );
}

#[test]
fn directory_manager_a11y_focus_geometry_and_surface_cleanup() {
    let (a, b) = fixture_pair();
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        let control = MultiControl::new(
            &[
                ("tree://a", "甲目录", a.path()),
                ("tree://b", "乙目录", b.path()),
            ],
            Some("tree://a"),
        );
        let mut rt = launch_multi(&control, viewport);
        open_manager(&mut rt);
        assert_a11y_clean(&rt, &format!("directory-manager-{viewport:?}"));
        let dialog = rt
            .find_by_role("dialog", strings::DIRECTORY)
            .expect("directory manager dialog");
        assert_rect_inside_viewport(dialog.rect, viewport, "directory manager dialog");
        for name in [
            strings::directory_switch_label("乙目录").as_str(),
            strings::directory_remove_label("甲目录").as_str(),
            strings::directory_remove_label("乙目录").as_str(),
            strings::DIRECTORY_ADD,
        ] {
            let button = rt
                .find_by_role("button", name)
                .unwrap_or_else(|err| panic!("{viewport:?}: button {name}: {err}"));
            assert!(button.focusable);
            assert_rect_inside_viewport(button.rect, viewport, &format!("{viewport:?}: {name}"));
        }
        assert!(has_text(&rt.elements(), strings::DIRECTORY_REMOVE_NOTE));

        // Escape closes the manager and returns focus to the path-pill trigger.
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
        let trigger = rt
            .find_by_role("button", strings::LIB_PATH)
            .expect("path pill trigger");
        assert!(trigger.focused, "{viewport:?}: focus returns to path pill");

        // System back closes the manager as an in-app overlay.
        open_manager(&mut rt);
        assert!(rt.back_gesture(BackGestureEvent::Committed));
        pump(&mut rt);
        assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());

        // Opening another overlay replaces the manager (exclusive overlays).
        open_manager(&mut rt);
        rt.update(|s, _| s.surface.open_settings());
        pump(&mut rt);
        assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
        press_escape(&mut rt);

        // Screen change clears the manager overlay.
        open_manager(&mut rt);
        rt.update(|s, _| {
            assert!(s.open_note("共享.md"));
        });
        pump(&mut rt);
        assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
        assert!(has_text_containing(&rt.elements(), "来自甲目录。"));
        tap_button(&mut rt, strings::BACK);

        // Revocation sync clears the manager and returns to the revoked gate.
        open_manager(&mut rt);
        control.revoke("tree://a");
        rt.window_focus(false);
        rt.frame(0.0);
        rt.window_focus(true);
        pump(&mut rt);
        assert!(rt.find_by_role("dialog", strings::DIRECTORY).is_err());
        assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    }
}
