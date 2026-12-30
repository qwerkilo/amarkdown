//! System back gesture regression tests through the single headless app seam.

mod common;

use common::*;

use amarkdown::strings;
use rune::BackGestureEvent;

#[test]
fn system_back_returns_from_preview_to_library_instead_of_exiting() {
    let root = TempRoot::new("back-gesture-preview");
    root.file("a.md", "# 甲文档\n\n正文。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "a.md");
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());

    let handled = rt.back_gesture(BackGestureEvent::Committed);
    pump(&mut rt);
    assert!(
        handled,
        "system back from a document must be consumed by the app"
    );
    assert!(
        rt.find_by_role("heading", strings::LIB_TITLE).is_ok(),
        "system back returns to the library instead of leaving the app"
    );
}

#[test]
fn system_back_in_edit_returns_to_library_after_flushing_draft() {
    let root = TempRoot::new("back-gesture-edit");
    root.file("a.md", "# 甲文档\n\n正文。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "a.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "新增");
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    let saved = String::from_utf8(root.bytes("a.md")).expect("utf8 note");
    assert!(
        saved.contains("新增"),
        "back gesture flushes pending edit: {saved:?}"
    );
}

#[test]
fn system_back_exits_reading_mode_and_closes_outline_overlay() {
    let root = TempRoot::new("back-gesture-overlays");
    root.file("a.md", "# 甲文档\n\n正文。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "a.md");
    tap_button(&mut rt, strings::READING);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());
    assert!(rt.find_by_role("button", strings::SOURCE).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());

    tap_button(&mut rt, strings::OUTLINE);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(rt.find_by_role("button", strings::SOURCE).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
}

#[test]
fn system_back_on_library_is_left_to_the_system() {
    let root = TempRoot::new("back-gesture-library");
    root.file("a.md", "# 甲文档\n\n正文。\n");
    let mut rt = launch_in(root.path());
    assert!(!rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
}
