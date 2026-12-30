//! Ticket 03 provider-protocol tests: the Android SAF bridge speaks a plain-Rust transport
//! protocol (status strings, UTF-8 JSON listings, byte arrays). These tests run that protocol
//! against a fake transport on the host; on-device JNI transport and SAF itself are verified
//! manually (docs/android-saf-manual-verification.md), not here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use amarkdown::files::{FileError, FileProvider};
use amarkdown::root::{FolderError, FolderState, RootBackend};
use amarkdown::saf::{SafProvider, SafTransport};
use amarkdown::theme_file::{
    ThemeFileIoError, ThemeOpenStatus, ThemeSaveStatus, parse_theme_file_launch,
    parse_theme_open_status, parse_theme_save_status,
};

#[derive(Default)]
struct FakeData {
    status: String,
    pick: String,
    pick_error: Option<String>,
    listings: HashMap<String, String>,
    files: HashMap<String, Vec<u8>>,
    last_error: String,
    write_result: String,
    create_file_result: String,
    create_dir_result: String,
    rename_result: String,
    delete_result: String,
    roots_json: String,
    roots_revision: String,
    select_result: String,
    remove_result: String,
    calls: Vec<String>,
}

struct FakeTransport {
    data: Mutex<FakeData>,
}

impl FakeTransport {
    fn new() -> Self {
        Self {
            data: Mutex::new(FakeData {
                status: "ready".to_owned(),
                pick: "ok".to_owned(),
                last_error: "unreadable".to_owned(),
                write_result: "ok".to_owned(),
                create_file_result: "ok".to_owned(),
                create_dir_result: "ok".to_owned(),
                rename_result: "ok".to_owned(),
                delete_result: "ok".to_owned(),
                roots_revision: "0".to_owned(),
                select_result: "ok".to_owned(),
                remove_result: "ok".to_owned(),
                ..FakeData::default()
            }),
        }
    }

    fn set_status(&self, status: &str) {
        self.data.lock().unwrap().status = status.to_owned();
    }

    fn set_pick(&self, pick: &str) {
        self.data.lock().unwrap().pick = pick.to_owned();
    }

    fn set_pick_error(&self, error: Option<&str>) {
        self.data.lock().unwrap().pick_error = error.map(str::to_owned);
    }

    fn set_listing(&self, path: &str, json: &str) {
        self.data
            .lock()
            .unwrap()
            .listings
            .insert(path.to_owned(), json.to_owned());
    }

    fn set_file(&self, path: &str, bytes: &[u8]) {
        self.data
            .lock()
            .unwrap()
            .files
            .insert(path.to_owned(), bytes.to_vec());
    }

    fn set_last_error(&self, error: &str) {
        self.data.lock().unwrap().last_error = error.to_owned();
    }

    fn set_write_result(&self, result: &str) {
        self.data.lock().unwrap().write_result = result.to_owned();
    }

    fn set_create_file_result(&self, result: &str) {
        self.data.lock().unwrap().create_file_result = result.to_owned();
    }

    fn set_create_dir_result(&self, result: &str) {
        self.data.lock().unwrap().create_dir_result = result.to_owned();
    }

    fn set_rename_result(&self, result: &str) {
        self.data.lock().unwrap().rename_result = result.to_owned();
    }

    fn set_delete_result(&self, result: &str) {
        self.data.lock().unwrap().delete_result = result.to_owned();
    }

    fn set_roots_json(&self, json: &str) {
        self.data.lock().unwrap().roots_json = json.to_owned();
    }

    fn set_roots_revision(&self, revision: &str) {
        self.data.lock().unwrap().roots_revision = revision.to_owned();
    }

    fn set_select_result(&self, result: &str) {
        self.data.lock().unwrap().select_result = result.to_owned();
    }

    fn set_remove_result(&self, result: &str) {
        self.data.lock().unwrap().remove_result = result.to_owned();
    }

    fn calls(&self) -> Vec<String> {
        self.data.lock().unwrap().calls.clone()
    }
}

impl SafTransport for FakeTransport {
    fn root_status(&self) -> String {
        self.data.lock().unwrap().status.clone()
    }

    fn pick_folder(&self) -> String {
        self.data.lock().unwrap().pick.clone()
    }

    fn take_pick_error(&self) -> Option<String> {
        self.data.lock().unwrap().pick_error.take()
    }

    fn list_dir(&self, path: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("list:{path}"));
        data.listings
            .get(path)
            .cloned()
            .unwrap_or_else(|| r#"{"ok":false,"error":"not_found"}"#.to_owned())
    }

    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("read:{path}"));
        data.files.get(path).cloned()
    }

    fn last_error(&self) -> String {
        self.data.lock().unwrap().last_error.clone()
    }

    fn write_file(&self, path: &str, bytes: &[u8]) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("write:{path}"));
        let result = data.write_result.clone();
        if result == "ok" {
            data.files.insert(path.to_owned(), bytes.to_vec());
        }
        result
    }

    fn create_file(&self, path: &str, bytes: &[u8]) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("create_file:{path}"));
        let result = data.create_file_result.clone();
        if result == "ok" {
            data.files.insert(path.to_owned(), bytes.to_vec());
        }
        result
    }

    fn create_dir(&self, path: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("create_dir:{path}"));
        data.create_dir_result.clone()
    }

    fn rename(&self, from: &str, to: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("rename:{from}->{to}"));
        let result = data.rename_result.clone();
        if result == "ok"
            && let Some(bytes) = data.files.remove(from)
        {
            data.files.insert(to.to_owned(), bytes);
        }
        result
    }

    fn delete(&self, path: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("delete:{path}"));
        data.delete_result.clone()
    }

    fn roots_json(&self) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push("roots_json".to_owned());
        data.roots_json.clone()
    }

    fn roots_revision(&self) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push("roots_revision".to_owned());
        data.roots_revision.clone()
    }

    fn select_root(&self, id: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("select:{id}"));
        data.select_result.clone()
    }

    fn remove_root(&self, id: &str) -> String {
        let mut data = self.data.lock().unwrap();
        data.calls.push(format!("remove:{id}"));
        data.remove_result.clone()
    }
}

/// Lets tests keep a handle on the fake after handing it to the provider.
#[derive(Clone)]
struct SharedFake(Arc<FakeTransport>);

impl SafTransport for SharedFake {
    fn root_status(&self) -> String {
        self.0.root_status()
    }
    fn pick_folder(&self) -> String {
        self.0.pick_folder()
    }
    fn take_pick_error(&self) -> Option<String> {
        self.0.take_pick_error()
    }
    fn list_dir(&self, path: &str) -> String {
        self.0.list_dir(path)
    }
    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        self.0.read_file(path)
    }
    fn last_error(&self) -> String {
        self.0.last_error()
    }
    fn write_file(&self, path: &str, bytes: &[u8]) -> String {
        self.0.write_file(path, bytes)
    }
    fn create_file(&self, path: &str, bytes: &[u8]) -> String {
        self.0.create_file(path, bytes)
    }
    fn create_dir(&self, path: &str) -> String {
        self.0.create_dir(path)
    }
    fn rename(&self, from: &str, to: &str) -> String {
        self.0.rename(from, to)
    }
    fn delete(&self, path: &str) -> String {
        self.0.delete(path)
    }
    fn roots_json(&self) -> String {
        self.0.roots_json()
    }
    fn roots_revision(&self) -> String {
        self.0.roots_revision()
    }
    fn select_root(&self, id: &str) -> String {
        self.0.select_root(id)
    }
    fn remove_root(&self, id: &str) -> String {
        self.0.remove_root(id)
    }
}

#[test]
fn maps_root_status_and_picker_result() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    for (raw, expected) in [
        ("none", FolderState::Unselected),
        ("ready", FolderState::Ready),
        ("revoked", FolderState::Revoked),
        ("unexpected", FolderState::Revoked),
    ] {
        fake.set_status(raw);
        assert_eq!(provider.root_state(), expected, "status {raw:?}");
    }

    fake.set_pick("ok");
    assert!(provider.pick_folder());
    fake.set_pick("unavailable");
    assert!(!provider.pick_folder());

    // One-shot folder-picker failures map to distinct gate errors and are consumed once.
    fake.set_pick_error(Some("permission_denied"));
    assert_eq!(
        provider.take_folder_error(),
        Some(FolderError::PermissionDenied)
    );
    assert_eq!(provider.take_folder_error(), None);
    fake.set_pick_error(Some("failed"));
    assert_eq!(
        provider.take_folder_error(),
        Some(FolderError::PickerFailed)
    );
}

#[test]
fn lists_entries_from_saf_json_sorted_by_name() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_listing(
        "",
        r#"{"ok":true,"entries":[
            {"name":"周末.md","is_dir":false,"size":12,"modified":1700000000},
            {"name":"旅行","is_dir":true,"size":0,"modified":null},
            {"name":"a.md","is_dir":false,"size":3}
        ]}"#,
    );
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    let entries = provider.list_dir("").expect("root listing");
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["a.md", "周末.md", "旅行"]);
    assert_eq!(entries[0].size, 3);
    assert_eq!(entries[0].modified, None);
    assert_eq!(entries[1].size, 12);
    assert_eq!(entries[1].modified, Some(1_700_000_000));
    assert!(entries[2].is_dir);
    assert_eq!(entries[2].modified, None);
    assert_eq!(fake.calls(), ["list:"]);
}

#[test]
fn reads_writes_and_reads_back_bytes_through_bridge() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_file("旅行/周末.md", b"old bytes".as_slice());
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    assert_eq!(provider.read("旅行/周末.md").unwrap(), b"old bytes");
    provider
        .write("旅行/周末.md", "# 周末\n\n新内容。\n".as_bytes())
        .expect("write succeeds");
    assert_eq!(
        provider.read("旅行/周末.md").unwrap(),
        "# 周末\n\n新内容。\n".as_bytes(),
        "bytes written through the bridge read back identically"
    );
    assert_eq!(
        provider.read_text("旅行/周末.md").unwrap(),
        "# 周末\n\n新内容。\n"
    );
    assert_eq!(
        fake.calls(),
        [
            "read:旅行/周末.md",
            "write:旅行/周末.md",
            "read:旅行/周末.md",
            "read:旅行/周末.md"
        ]
    );
}

#[test]
fn maps_transport_errors_to_displayable_file_errors() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    for (code, expected) in [
        ("not_found", FileError::NotFound),
        ("already_exists", FileError::AlreadyExists),
        ("revoked", FileError::PermissionLost),
        ("unreadable", FileError::Unreadable),
        ("invalid_name", FileError::InvalidName),
    ] {
        fake.set_listing("", &format!(r#"{{"ok":false,"error":"{code}"}}"#));
        assert_eq!(provider.list_dir("").unwrap_err(), expected, "list {code}");
    }
    fake.set_listing("", "not json");
    assert_eq!(provider.list_dir("").unwrap_err(), FileError::Unreadable);

    for (code, expected) in [
        ("not_found", FileError::NotFound),
        ("revoked", FileError::PermissionLost),
        ("unwritable", FileError::Unwritable),
        ("too_large", FileError::TooLarge),
    ] {
        fake.set_last_error(code);
        assert_eq!(
            provider.read("missing.md").unwrap_err(),
            expected,
            "read {code}"
        );
    }

    for (code, expected) in [
        ("not_found", FileError::NotFound),
        ("already_exists", FileError::AlreadyExists),
        ("revoked", FileError::PermissionLost),
        ("unwritable", FileError::Unwritable),
        ("invalid_name", FileError::InvalidName),
        ("too_large", FileError::TooLarge),
        ("anything_else", FileError::Unreadable),
    ] {
        fake.set_write_result(code);
        assert_eq!(
            provider.write("note.md", b"x").unwrap_err(),
            expected,
            "write {code}"
        );
    }
}

#[test]
fn creates_renames_and_deletes_documents_through_the_bridge() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    provider
        .create_file("旅行/新笔记.md", b"")
        .expect("exclusive create");
    assert_eq!(provider.read("旅行/新笔记.md").unwrap(), b"");
    provider.create_dir("旅行/新文件夹").expect("create dir");
    provider
        .rename("旅行/新笔记.md", "旅行/改名.md")
        .expect("rename file");
    assert_eq!(provider.read("旅行/改名.md").unwrap(), b"");
    provider
        .rename("旅行/新文件夹", "旅行/改名文件夹")
        .expect("rename folder");
    provider.delete("旅行/改名文件夹").expect("delete");
    assert_eq!(
        fake.calls(),
        [
            "create_file:旅行/新笔记.md",
            "read:旅行/新笔记.md",
            "create_dir:旅行/新文件夹",
            "rename:旅行/新笔记.md->旅行/改名.md",
            "read:旅行/改名.md",
            "rename:旅行/新文件夹->旅行/改名文件夹",
            "delete:旅行/改名文件夹",
        ]
    );

    for (code, expected, label) in [
        ("already_exists", FileError::AlreadyExists, "already exists"),
        ("not_found", FileError::NotFound, "not found"),
        ("revoked", FileError::PermissionLost, "revoked"),
        ("unwritable", FileError::Unwritable, "unwritable"),
        ("invalid_name", FileError::InvalidName, "invalid name"),
    ] {
        fake.set_create_file_result(code);
        assert_eq!(
            provider.create_file("a.md", b"x").unwrap_err(),
            expected,
            "create file {label}"
        );
    }
    for (code, expected, label) in [
        ("already_exists", FileError::AlreadyExists, "already exists"),
        ("not_found", FileError::NotFound, "not found"),
        ("revoked", FileError::PermissionLost, "revoked"),
        ("unwritable", FileError::Unwritable, "unwritable"),
        ("invalid_name", FileError::InvalidName, "invalid name"),
    ] {
        fake.set_create_dir_result(code);
        assert_eq!(
            provider.create_dir("a").unwrap_err(),
            expected,
            "create dir {label}"
        );
        fake.set_rename_result(code);
        assert_eq!(
            provider.rename("a", "b").unwrap_err(),
            expected,
            "rename {label}"
        );
        fake.set_delete_result(code);
        assert_eq!(
            provider.delete("a").unwrap_err(),
            expected,
            "delete {label}"
        );
    }
}

#[test]
fn rejects_escaping_or_malformed_paths_before_reaching_the_bridge() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_listing("", r#"{"ok":true,"entries":[]}"#);
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    assert_eq!(provider.list_dir("").unwrap(), []);
    for path in ["/abs", "../escape", "a/../b", "a//b", "a/", "..", "."] {
        assert_eq!(
            provider.list_dir(path).unwrap_err(),
            FileError::InvalidName,
            "list_dir({path:?})"
        );
    }
    for path in [
        "",
        "/abs",
        "../escape",
        "a/../b",
        "a//b",
        ".",
        "..",
        "a\\b",
        "a\u{1}b",
    ] {
        assert_eq!(
            provider.read(path).unwrap_err(),
            FileError::InvalidName,
            "read({path:?})"
        );
        assert_eq!(
            provider.write(path, b"x").unwrap_err(),
            FileError::InvalidName,
            "write({path:?})"
        );
        assert_eq!(
            provider.create_file(path, b"x").unwrap_err(),
            FileError::InvalidName,
            "create_file({path:?})"
        );
        assert_eq!(
            provider.create_dir(path).unwrap_err(),
            FileError::InvalidName,
            "create_dir({path:?})"
        );
        assert_eq!(
            provider.delete(path).unwrap_err(),
            FileError::InvalidName,
            "delete({path:?})"
        );
        assert_eq!(
            provider.rename(path, "ok.md").unwrap_err(),
            FileError::InvalidName,
            "rename({path:?})"
        );
        assert_eq!(
            provider.rename("ok.md", path).unwrap_err(),
            FileError::InvalidName,
            "rename(to {path:?})"
        );
    }
    assert_eq!(
        fake.calls(),
        ["list:"],
        "invalid paths never cross the bridge"
    );
}

#[test]
fn filters_invalid_saf_listing_entry_names() {
    // Regression: before filtering, provider entries named `..`, `a/b.md`, or containing control
    // characters were returned by SafProvider::list_dir; this test failed on that listing.
    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_listing(
        "",
        r#"{"ok":true,"entries":[
            {"name":"..","is_dir":false,"size":9},
            {"name":".","is_dir":true,"size":0},
            {"name":"a/b.md","is_dir":false,"size":7},
            {"name":"/abs.md","is_dir":false,"size":6},
            {"name":"bad\\name.md","is_dir":false,"size":5},
            {"name":"bad\u0001name.md","is_dir":false,"size":4},
            {"name":"","is_dir":false,"size":3},
            {"name":"valid.md","is_dir":false,"size":12,"modified":1700000000},
            {"name":".hidden.md","is_dir":false,"size":2},
            {"name":"旅行","is_dir":true,"size":0},
            {"name":"valid.md","is_dir":false,"size":4}
        ]}"#,
    );
    let provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    let entries = provider.list_dir("").expect("root listing");
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(
        names,
        [".hidden.md", "valid.md", "valid.md", "旅行"],
        "invalid names are dropped while valid entries stay sorted"
    );
    assert_eq!(entries[1].size, 12);
    assert_eq!(entries[1].modified, Some(1_700_000_000));
    assert!(entries[3].is_dir);

    fake.set_listing(
        "",
        r#"{"ok":true,"entries":[
            {"name":""},
            {"name":"."},
            {"name":".."},
            {"name":"a/b"},
            {"name":"/abs"},
            {"name":"bad\\name"},
            {"name":"bad\u0002name"}
        ]}"#,
    );
    assert_eq!(
        provider.list_dir("").unwrap(),
        [],
        "an all-invalid listing is an empty folder, not a listing error"
    );

    fake.set_listing("", r#"{"ok":true}"#);
    assert_eq!(provider.list_dir("").unwrap_err(), FileError::Unreadable);
    fake.set_listing("", r#"{"ok":true,"entries":[{"name":7}]}"#);
    assert_eq!(provider.list_dir("").unwrap_err(), FileError::Unreadable);
}

#[test]
fn theme_file_wire_status_codes_map_known_and_unknown_safely() {
    assert_eq!(parse_theme_file_launch("ok"), Ok(()));
    assert_eq!(
        parse_theme_file_launch("unavailable"),
        Err(ThemeFileIoError::Unavailable)
    );
    assert_eq!(
        parse_theme_file_launch("failed"),
        Err(ThemeFileIoError::Failed)
    );
    for unknown in ["", "unknown", "OK", " ok ", "pending"] {
        assert_eq!(
            parse_theme_file_launch(unknown),
            Err(ThemeFileIoError::Failed),
            "unknown launch code {unknown:?} fails safely"
        );
    }

    for (status, expected) in [
        ("none", ThemeOpenStatus::None),
        ("pending", ThemeOpenStatus::Pending),
        ("picked", ThemeOpenStatus::Picked),
        ("cancelled", ThemeOpenStatus::Cancelled),
        ("read_error", ThemeOpenStatus::ReadFailed),
        ("too_large", ThemeOpenStatus::TooLarge),
        ("unknown", ThemeOpenStatus::Failed),
        ("", ThemeOpenStatus::Failed),
        ("PICKED", ThemeOpenStatus::Failed),
    ] {
        assert_eq!(
            parse_theme_open_status(status),
            expected,
            "open status {status:?}"
        );
    }
    for (status, expected) in [
        ("none", ThemeSaveStatus::None),
        ("pending", ThemeSaveStatus::Pending),
        ("saved", ThemeSaveStatus::Saved),
        ("cancelled", ThemeSaveStatus::Cancelled),
        ("write_error", ThemeSaveStatus::WriteFailed),
        ("unknown", ThemeSaveStatus::Failed),
        ("", ThemeSaveStatus::Failed),
        ("SAVED", ThemeSaveStatus::Failed),
    ] {
        assert_eq!(
            parse_theme_save_status(status),
            expected,
            "save status {status:?}"
        );
    }
}

#[test]
fn maps_multi_root_envelopes_selection_removal_and_revision() {
    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://b","roots":[
            {"uri":"tree://a","name":"甲","active":false},
            {"uri":"tree://b","name":"乙","active":true},
            {"uri":"tree://a","name":"重复"},
            {"uri":""},
            {"name":"缺少标识"},
            {"uri":"tree://c"}
        ]}"#,
    );
    fake.set_roots_revision("7");
    let mut provider = SafProvider::new(SharedFake(Arc::clone(&fake)));

    let roots = provider.roots();
    assert_eq!(roots.len(), 3);
    assert_eq!(roots[0].id, "tree://a");
    assert_eq!(roots[0].name, "甲");
    assert!(!roots[0].active);
    assert!(roots[0].removable);
    assert_eq!(roots[1].id, "tree://b");
    assert_eq!(roots[1].name, "乙");
    assert!(roots[1].active);
    assert_eq!(roots[2].id, "tree://c");
    assert_eq!(
        roots[2].name, "tree://c",
        "missing display name falls back to id"
    );
    assert!(!roots[2].active);
    assert_eq!(provider.roots_revision(), 7);

    fake.set_select_result("ok");
    assert!(provider.select_root("tree://a"));
    fake.set_select_result("not_found");
    assert!(!provider.select_root("missing"));
    fake.set_remove_result("ok");
    assert!(provider.remove_root("tree://a"));
    fake.set_remove_result("revoked");
    assert!(!provider.remove_root("tree://a"));
    let calls = fake.calls();
    assert_eq!(
        calls[calls.len() - 4..],
        [
            "select:tree://a",
            "select:missing",
            "remove:tree://a",
            "remove:tree://a"
        ]
    );

    // Top-level active marker is honored when per-item active flags are absent.
    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://a","roots":[{"uri":"tree://a","name":"甲"},{"uri":"tree://b","name":"乙"}]}"#,
    );
    let roots = provider.roots();
    assert!(roots[0].active);
    assert!(!roots[1].active);

    // Malformed or error envelopes fail safely as an empty root list.
    for malformed in [
        "",
        "not json",
        r#"{"ok":false,"error":"unreadable"}"#,
        r#"{"ok":true}"#,
        r#"{"ok":true,"roots":{}}"#,
    ] {
        fake.set_roots_json(malformed);
        assert!(
            provider.roots().is_empty(),
            "malformed roots envelope {malformed:?}"
        );
    }
    fake.set_roots_revision("not-a-number");
    assert_eq!(provider.roots_revision(), 0);
}

#[test]
fn notes_root_revision_detects_picker_result_and_root_mutations() {
    use amarkdown::root::NotesRoot;

    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_status("ready");
    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://a","roots":[{"uri":"tree://a","name":"甲","active":true}]}"#,
    );
    fake.set_roots_revision("1");
    let mut root = NotesRoot::new(SafProvider::new(SharedFake(Arc::clone(&fake))));
    assert_eq!(root.state(), FolderState::Ready);
    assert_eq!(root.active_root_id(), Some("tree://a"));
    assert!(!root.sync(), "unchanged snapshot is not a transition");

    // Async picker result: status stays ready, active root and revision change.
    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://b","roots":[
            {"uri":"tree://a","name":"甲","active":false},
            {"uri":"tree://b","name":"乙","active":true}
        ]}"#,
    );
    fake.set_roots_revision("2");
    assert!(root.sync());
    assert_eq!(root.state(), FolderState::Ready);
    assert_eq!(root.active_root_id(), Some("tree://b"));
    assert_eq!(root.roots().len(), 2);
    assert!(!root.sync());

    // Selecting and removing roots refresh the cached snapshot through the same seam.
    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://a","roots":[
            {"uri":"tree://a","name":"甲","active":true},
            {"uri":"tree://b","name":"乙","active":false}
        ]}"#,
    );
    fake.set_roots_revision("3");
    fake.set_select_result("ok");
    assert!(root.select_root("tree://a"));
    assert_eq!(root.active_root_id(), Some("tree://a"));
    fake.set_select_result("not_found");
    assert!(!root.select_root("missing"));
    assert_eq!(root.active_root_id(), Some("tree://a"));

    fake.set_roots_json(
        r#"{"ok":true,"active":"tree://b","roots":[{"uri":"tree://b","name":"乙","active":true}]}"#,
    );
    fake.set_roots_revision("4");
    fake.set_remove_result("ok");
    assert!(root.remove_root("tree://a"));
    assert_eq!(root.active_root_id(), Some("tree://b"));
    assert_eq!(root.roots().len(), 1);
}

#[test]
fn notes_root_reports_saf_state_changes_from_the_transport() {
    use amarkdown::root::NotesRoot;

    let fake = std::sync::Arc::new(FakeTransport::new());
    fake.set_status("none");
    let mut root = NotesRoot::new(SafProvider::new(SharedFake(Arc::clone(&fake))));
    assert_eq!(root.state(), FolderState::Unselected);
    assert!(!root.sync(), "unchanged status is not a transition");

    fake.set_status("ready");
    assert!(root.sync());
    assert_eq!(root.state(), FolderState::Ready);
    fake.set_pick_error(Some("permission_denied"));
    assert_eq!(
        root.take_folder_error(),
        Some(FolderError::PermissionDenied)
    );

    fake.set_status("revoked");
    assert!(root.sync());
    assert_eq!(root.state(), FolderState::Revoked);
}
