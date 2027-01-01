//! Manual save acceptance through the single headless Rune app seam: explicit save buttons flush
//! the active document immediately, report a notice, and keep failed drafts recoverable.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::strings;

#[test]
fn preview_save_flushes_without_waiting_for_autosave_and_shows_notice() {
    let root = TempRoot::new("manual-save-preview");
    let original = "# 原文\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "手动保存");
    let edited = textbox_text(&rt);
    assert_ne!(edited, original);
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    tap_button(&mut rt, strings::PREVIEW);
    let save = rt
        .find_by_role("button", strings::SAVE)
        .expect("save button");
    assert_eq!(save.help.as_deref(), Some(strings::SAVE_HELP));
    tap_button(&mut rt, strings::SAVE);

    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVED_MANUAL));
}

#[test]
fn edit_save_button_writes_immediately_and_reports_success() {
    let root = TempRoot::new("manual-save-edit");
    let original = "# 标题\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "编辑保存");

    let edited = textbox_text(&rt);
    assert_ne!(edited, original);
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    tap_button(&mut rt, strings::SAVE);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED_MANUAL));
}

#[test]
fn manual_save_failure_keeps_draft_and_recovers_on_retry() {
    let root = TempRoot::new("manual-save-failure");
    let original = "# 原文\n";
    root.file("note.md", original);
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "失败草稿");
    let edited = textbox_text(&rt);

    control.fail_write(Some(amarkdown::files::FileError::Unwritable));
    tap_button(&mut rt, strings::SAVE);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());

    control.fail_write(None);
    tap_button(&mut rt, strings::SAVE);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVED_MANUAL));
    assert!(!has_text(&elements, strings::SAVE_FAILED));
}
