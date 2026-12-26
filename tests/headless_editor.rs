//! Ticket 04 acceptance tests, driven through the single headless Rune app seam: the real app
//! edits a temporary copy of a fixture document and writes back through the local-directory file
//! provider.

mod common;

use common::*;

use std::path::Path;

use amarkdown::State;
use amarkdown::app::Screen;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::strings;
use rune::Key;

// ---------------------------------------------------------------------------------------------
// Slice 1: preview FAB 「编辑」 opens the monospace source editor with its 「预览」 FAB.
// ---------------------------------------------------------------------------------------------

#[test]
fn preview_edit_fab_opens_monospace_editor_and_preview_fab_returns() {
    let root = TempRoot::new("toggle");
    root.copy_fixture("preview.md");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "preview.md");
    let fixture =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/preview.md"))
            .unwrap();

    // Preview surface: bottom-right accent FAB with pencil + 编辑 text, role button and zh label.
    let elements = rt.elements();
    let edit_fab = by_key(&elements, "edit-fab").clone();
    assert_eq!(edit_fab.role, "button");
    assert_eq!(edit_fab.label.as_deref(), Some("编辑"));
    assert_eq!(edit_fab.accessible_name.as_deref(), Some("编辑"));
    assert!(edit_fab.focusable);
    assert_eq!(edit_fab.fill, color("#0e6b4f"), "accent FAB fill");
    assert!(
        near(edit_fab.rect[3], 54.0),
        "FAB height {}",
        edit_fab.rect[3]
    );
    assert!(
        edit_fab.radius >= 26.0,
        "FAB pill radius {}",
        edit_fab.radius
    );
    let right_edge = edit_fab.rect[0] + edit_fab.rect[2];
    let bottom_edge = edit_fab.rect[1] + edit_fab.rect[3];
    assert!(
        near(WINDOW.0 - right_edge, 16.0),
        "FAB sits 16pt from the right edge: {right_edge}"
    );
    assert!(
        near(WINDOW.1 - bottom_edge, 20.0),
        "FAB sits 20pt from the bottom edge: {bottom_edge}"
    );
    assert!(has_text(&elements, "编辑"), "FAB shows its 编辑 text label");
    // The pencil glyph and text sit inside the FAB pill.
    let fab_icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", edit_fab.path))
        })
        .expect("pencil icon inside 编辑 FAB");
    assert!(near(fab_icon.rect[2], 18.0) && near(fab_icon.rect[3], 18.0));
    assert!(
        elements.iter().any(|element| {
            element.text.as_deref() == Some("编辑")
                && element.path.starts_with(&format!("{}/", edit_fab.path))
        }),
        "FAB text is a child of the button"
    );

    // Tap it: edit surface with top bar doc name/status, hint line, monospace TextArea and 预览 FAB.
    tap(&mut rt, "edit-fab");
    assert_eq!(rt.state.surface.screen(), Screen::Edit);
    let elements = rt.elements();
    let hint = by_key(&elements, "editor-hint").clone();
    let card = by_key(&elements, "editor-card").clone();
    assert!(
        hint.rect[1] >= 0.0 && hint.rect[1] + hint.rect[3] <= WINDOW.1,
        "hint visible at top: {:?}",
        hint.rect
    );
    assert!(
        card.rect[1] >= 0.0 && card.rect[1] + card.rect[3] <= WINDOW.1,
        "card fits viewport: {:?}",
        card.rect
    );
    assert_eq!(
        card.fill,
        color("#fbfcf9"),
        "editor sits on 书房 paper card"
    );
    assert_eq!(
        card.border_color,
        Some(color("#dde4dc")),
        "hairline card border"
    );
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Markdown source TextArea by role + label");
    assert!(textbox.focused, "entering edit focuses the source editor");
    assert_eq!(textbox.text.as_deref(), Some(fixture.as_str()));
    let style = textbox.text_style.as_ref().expect("editor text style");
    let family = style.family.as_deref().unwrap_or("").to_lowercase();
    assert!(
        family.contains("mono") || family.contains("courier") || family.contains("code"),
        "editor uses a monospace family: {:?}",
        style.family
    );
    assert_eq!(textbox.text_color, Some(color("#14201b")), "ink on paper");
    assert!(has_text(&elements, strings::EDIT_HINT), "static slash hint");
    assert!(has_text(&elements, "/"), "slash keycap in hint");
    assert!(has_text(&elements, "preview.md"), "document name shown");
    assert!(has_text(&elements, strings::SAVED), "autosave status shown");

    let preview_fab = by_key(&elements, "preview-fab").clone();
    assert_eq!(preview_fab.role, "button");
    assert_eq!(preview_fab.label.as_deref(), Some("预览"));
    assert_eq!(preview_fab.fill, color("#0e6b4f"));
    assert!(has_text(&elements, "预览"));
    assert!(
        elements.iter().any(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", preview_fab.path))
        }),
        "eye icon inside 预览 FAB"
    );
    assert!(near(
        WINDOW.0 - (preview_fab.rect[0] + preview_fab.rect[2]),
        16.0
    ));
    assert!(near(
        WINDOW.1 - (preview_fab.rect[1] + preview_fab.rect[3]),
        20.0
    ));

    // Tap 预览: back to the rendered preview and the 编辑 FAB returns.
    tap(&mut rt, "preview-fab");
    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    assert!(rt.find_by_role("button", "编辑").is_ok());
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err());

    // Edit surface exposes zh-CN accessible names in the accessibility tree.
    tap(&mut rt, "edit-fab");
    let a11y = rt.accessibility_json().to_string();
    for expected in [
        "Markdown 源码",
        "预览",
        "preview.md",
        "已自动保存",
        "/",
        strings::EDIT_HINT,
    ] {
        assert!(
            a11y.contains(expected),
            "editor accessibility tree missing {expected:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Slice 2: Enter inserts a newline, source survives preview ↔ edit toggles. (`/` opens the slash
// palette instead of inserting a literal slash; covered by tests/headless_palette.rs.)
// ---------------------------------------------------------------------------------------------

#[test]
fn enter_inserts_newline_and_toggling_preserves_edits() {
    let root = TempRoot::new("typing");
    root.file("note.md", "# 标题\n\n正文。");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    // Plain Enter inserts a newline (does not submit/close the editor).
    type_text(&mut rt, "第一行");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "第二行");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "第三行");
    let edited = "# 标题\n\n正文。第一行\n第二行\n第三行";
    assert_eq!(rt.state.session.source(), edited);
    assert_eq!(
        rt.state.surface.screen(),
        Screen::Edit,
        "Enter keeps the editor open"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok(),
        "editor still visible after Enter"
    );
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "no palette opened without typing `/`"
    );

    // Toggle to preview: the latest source is rendered (heading + edited lines).
    tap(&mut rt, "preview-fab");
    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    let elements = rt.elements();
    assert!(rt.find_by_role("heading", "标题").is_ok());
    let edited_text = text_containing(&elements, "第一行");
    let rendered = edited_text.text.as_deref().unwrap();
    assert!(
        rendered.contains("第二行") && rendered.contains("第三行"),
        "rendered preview uses the edited source: {:?}",
        edited_text.text
    );

    // Toggle back to edit: every edit is still there, and typing continues from the latest text.
    tap(&mut rt, "edit-fab");
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor after toggling back");
    assert_eq!(textbox.text.as_deref(), Some(edited));
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "！");
    assert_eq!(rt.state.session.source(), format!("{edited}！"));
    let elements = rt.elements();
    let textbox = rt.find_by_role("textbox", strings::EDITOR_LABEL).unwrap();
    assert_eq!(
        textbox.text.as_deref(),
        Some(format!("{edited}！").as_str())
    );

    // Multiple round trips keep the source intact.
    for _ in 0..2 {
        tap(&mut rt, "preview-fab");
        tap(&mut rt, "edit-fab");
        let latest = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("editor after round trips");
        assert_eq!(latest.text.as_deref(), Some(format!("{edited}！").as_str()));
    }
    let _ = elements;
}

// ---------------------------------------------------------------------------------------------
// Slice 3: debounced autosave writes exact bytes, coalesces rapid edits and updates status.
// ---------------------------------------------------------------------------------------------

#[test]
fn autosave_debounces_coalesces_and_writes_latest_bytes() {
    let root = TempRoot::new("autosave");
    let original = "# 草稿\n\n原始内容。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    assert!(has_text(&rt.elements(), strings::SAVED));

    type_text(&mut rt, "改");
    // Edit happened: status is 保存中…, the file is untouched during the debounce window.
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::SAVING),
        "status turns 保存中… immediately on edit"
    );
    assert!(!has_text(&elements, strings::SAVED));
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(!textbox_text(&rt).is_empty());

    advance(&mut rt, 0.2);
    type_text(&mut rt, "写");
    let latest = "# 草稿\n\n原始内容。\n改写";
    assert_eq!(rt.state.session.source(), latest);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVING));

    // Step frame-by-frame from the second edit: the stale first-edit deadline (0.4s later) must
    // not write the intermediate snapshot; only the latest text lands around +0.6s.
    let mut wrote_at: Option<f64> = None;
    for i in 0..48 {
        rt.frame(1.0 / 60.0);
        let t = (i + 1) as f64 / 60.0;
        let bytes = root.bytes("note.md");
        if bytes != original.as_bytes() {
            assert_eq!(
                bytes,
                latest.as_bytes(),
                "autosave only ever writes the latest coalesced text"
            );
            if wrote_at.is_none() {
                wrote_at = Some(t);
            }
        }
    }
    let wrote_at = wrote_at.expect("autosave wrote after the debounce");
    assert!(
        (0.55..0.68).contains(&wrote_at),
        "write happened at +{wrote_at}s after the second edit (expected ~0.6s)"
    );
    assert_eq!(root.bytes("note.md"), latest.as_bytes());

    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::SAVED),
        "status becomes 已自动保存"
    );
    assert!(!has_text(&elements, strings::SAVING));

    // The write is non-truncating through a temp file in the same directory: no temp leftovers.
    let leftovers: Vec<String> = std::fs::read_dir(root.path())
        .expect("list temp root")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "note.md")
        .collect();
    assert!(
        leftovers.is_empty(),
        "temp files left behind: {leftovers:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 4: failed write keeps in-memory source + existing file intact, and can be retried.
// ---------------------------------------------------------------------------------------------

fn leftover_files(root: &TempRoot, expected: &[&str]) -> Vec<String> {
    std::fs::read_dir(root.path())
        .expect("list temp root")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !expected.contains(&name.as_str()))
        .collect()
}

#[test]
fn permission_revoked_during_pending_autosave_preserves_draft_and_recovers() {
    let root = TempRoot::new("revoked-pending-autosave");
    let original = "# 原文\n\n草稿不能丢。\n";
    root.file("note.md", original);
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);

    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::EDIT);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "未保存");
    let edited = "# 原文\n\n草稿不能丢。\n未保存";
    assert_eq!(textbox_text(&rt), edited);
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    // Revoke the folder after typing but before the 600ms autosave debounce fires.
    control.set_state(FolderState::Revoked);
    advance(&mut rt, 0.8);
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::REVOKED_TITLE),
        "revoked folder gate takes over after the failed autosave"
    );
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "failed PermissionLost save must not touch disk"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "the revoked gate replaces the edit screen"
    );

    // Restoring authorization re-enters the library; the dirty draft is still preserved with
    // 保存失败 and retry available, and retrying writes the latest in-memory source. The focus
    // loss happens while still revoked so it cannot flush-and-clear the pending failure.
    rt.window_focus(false);
    rt.frame(0.0);
    control.set_state(FolderState::Ready);
    rt.window_focus(true);
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE).is_ok(),
        "failed draft retry stays available after reauthorization"
    );
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    tap_button(&mut rt, strings::RETRY_SAVE);
    pump(&mut rt);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVED));
    assert!(!has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
}

#[test]
fn autosave_preserves_utf8_bom_and_mixed_line_endings_byte_for_byte() {
    let root = TempRoot::new("bom-line-endings");
    // BOM + CRLF, LF, and a real lone CR (0x0D) between 「第三段」 and 「第四段」.
    let original = "\u{feff}# 标题\r\n\r\n第一段\r\n第二段\n第三段\r第四段\r\n\r\n目标段\n\n尾段";
    let bytes = original.as_bytes();
    assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    assert!(bytes.windows(2).any(|pair| pair == b"\r\n"));
    assert!(
        bytes
            .iter()
            .enumerate()
            .any(|(i, &byte)| byte == b'\r' && bytes.get(i + 1) != Some(&b'\n')),
        "fixture contains a lone CR"
    );
    assert!(
        bytes
            .iter()
            .enumerate()
            .any(|(i, &byte)| byte == b'\n' && (i == 0 || bytes[i - 1] != b'\r')),
        "fixture contains a lone LF"
    );
    root.write_bytes("mixed.md", bytes);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "mixed.md");
    tap_button(&mut rt, strings::EDIT);
    ensure_editor_focused(&mut rt);

    // Move the caret from the end back over the trailing suffix so the edit lands in the middle
    // of the document, then let the real debounced autosave write through LocalDir.
    let suffix = "\n\n尾段";
    press_repeat(
        &mut rt,
        Key::Left,
        rune::Mods::default(),
        suffix.chars().count(),
    );
    type_text(&mut rt, "新增");
    advance(&mut rt, 0.8);
    let expected = original.replacen("目标段", "目标段新增", 1);
    assert_eq!(
        root.bytes("mixed.md"),
        expected.as_bytes(),
        "BOM, CRLF, LF and lone CR bytes stay intact outside the edit"
    );
    let shown = textbox_text(&rt);
    assert_eq!(
        shown, expected,
        "editor source preserves BOM and mixed breaks"
    );
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE).is_err(),
        "autosave succeeded without a failure retry state"
    );
    assert!(has_text(&rt.elements(), strings::SAVED));
}

#[test]
fn failed_save_keeps_source_and_existing_file_then_retry_succeeds() {
    let root = TempRoot::new("failure");
    let original = "# 原文\n\n不能丢的内容。\n";
    root.file("note.md", original);
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    // Simulate the target becoming unwritable (read-only directory / lost SAF write permission).
    local.set_writable(false);
    type_text(&mut rt, "新增");
    advance(&mut rt, 0.8);

    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::SAVE_FAILED),
        "status shows 保存失败 after the debounced write fails"
    );
    assert!(!has_text(&elements, strings::SAVED));
    // The in-memory edit is kept and still shown in the editor.
    let edited = "# 原文\n\n不能丢的内容。\n新增";
    assert_eq!(rt.state.session.source(), edited);
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor still shows source");
    assert_eq!(textbox.text.as_deref(), Some(edited));
    // The existing file is neither truncated nor partially overwritten, and no temp file leaks.
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "failed write leaves the existing file byte-for-byte intact"
    );
    assert!(
        leftover_files(&root, &["note.md"]).is_empty(),
        "failed write cleans up its temp file"
    );

    // A retry affordance is offered; retrying while still unwritable stays 保存失败 and safe.
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE).is_ok(),
        "retry button shown with 保存失败"
    );
    tap(&mut rt, "save-retry");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    // Permission restored: retry succeeds, writes the latest in-memory text and clears the error.
    local.set_writable(true);
    tap(&mut rt, "save-retry");
    advance(&mut rt, 0.1);
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::SAVED),
        "retry returns to 已自动保存"
    );
    assert!(!has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert_eq!(rt.state.session.source(), edited);
    assert!(leftover_files(&root, &["note.md"]).is_empty());
}

#[test]
fn failed_save_blocks_navigation_and_preserves_memory_until_retry_succeeds() {
    let root = TempRoot::new("blocked-nav");
    let original = "# 原文\n\n旧内容。\n";
    root.file("note.md", original);
    root.file("other.md", "# 另一篇\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    local.set_writable(false);
    type_text(&mut rt, "新增");
    advance(&mut rt, 0.8);
    let edited = "# 原文\n\n旧内容。\n新增";
    assert_eq!(rt.state.session.source(), edited);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));

    // Back from edit is blocked while the pending write fails; we stay in the editor with the
    // failed status, retry affordance and in-memory source intact.
    tap(&mut rt, "edit-back");
    assert_eq!(
        rt.state.surface.screen(),
        Screen::Edit,
        "back is blocked on failed flush"
    );
    assert_eq!(rt.state.session.source(), edited);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor still shows source");
    assert_eq!(textbox.text.as_deref(), Some(edited));

    // Toggling to preview keeps the unsaved source and failed status; back is blocked there too.
    tap(&mut rt, "preview-fab");
    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    let preview_back = rt
        .find_by_role("button", strings::BACK)
        .expect("back button");
    assert!(preview_back.focusable);
    tap(&mut rt, "nav-back");
    assert_eq!(
        rt.state.surface.screen(),
        Screen::Preview,
        "leaving the preview is blocked while the save is failing"
    );
    assert_eq!(rt.state.session.source(), edited);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));

    // Simulate a failed-save document left behind on the library surface (e.g. restored state):
    // tapping another card must not replace the dirty document; the library header exposes the
    // failed status + retry instead.
    rt.update(|s, _| s.surface.show_library());
    rt.frame(0.0);
    let library = rt.elements();
    assert!(has_text(&library, strings::SAVE_FAILED));
    rt.click_by_role("button", "other.md");
    advance(&mut rt, 0.2);
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("note.md"),
        "failed flush blocks opening another card"
    );
    assert_eq!(
        rt.state.session.source(),
        edited,
        "dirty in-memory source preserved"
    );
    assert_eq!(rt.state.surface.screen(), Screen::Library);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));

    // Once writable again, retrying the failed save writes the in-memory bytes and unblocks
    // navigation; the other card can then be opened.
    local.set_writable(true);
    tap(&mut rt, "save-retry");
    advance(&mut rt, 0.2);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(!has_text(&rt.elements(), strings::SAVE_FAILED));
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(leftover_files(&root, &["note.md", "other.md"]).is_empty());

    rt.click_by_role("button", "other.md");
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("other.md")
    );
    assert_eq!(rt.state.session.source(), "# 另一篇\n");
}

#[test]
fn open_note_flushes_before_read_and_keeps_previous_document_on_read_failure() {
    let root = TempRoot::new("open-read-fail");
    root.file("note.md", "# 原文\n");
    root.file("other.md", "# 另一篇\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "改");
    let edited = "# 原文\n改";
    assert_eq!(rt.state.session.source(), edited);
    assert_eq!(root.bytes("note.md"), "# 原文\n".as_bytes());

    // Simulate a dirty session browsing the library (e.g. restored state), while the card to
    // open disappears before the read attempt.
    rt.update(|s, _| s.surface.show_library());
    rt.frame(0.0);
    std::fs::remove_file(root.path().join("other.md")).unwrap();
    rt.click_by_role("button", "other.md");
    advance(&mut rt, 0.2);

    // The pending draft was flushed before the read attempt (still inside the 600ms debounce).
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    // The read failure shows the banner but keeps the previous document/session intact.
    assert_eq!(rt.state.surface.screen(), Screen::Library);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::OPEN_ERROR_TITLE));
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.rel_path.as_str()),
        Some("note.md")
    );
    assert_eq!(rt.state.session.source(), edited);
    assert!(
        !rt.state.session.is_dirty(),
        "successful flush cleared dirty state"
    );
    assert!(has_text(&elements, strings::SAVED));
}

#[test]
fn open_note_flush_failure_keeps_current_document_without_library_banner() {
    let root = TempRoot::new("open-flush-fail");
    root.file("note.md", "# 原文\n");
    root.file("other.md", "# 另一篇\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    local.set_writable(false);
    type_text(&mut rt, "改");
    let edited = "# 原文\n改";

    rt.update(|s, _| s.surface.show_library());
    rt.frame(0.0);
    rt.click_by_role("button", "other.md");
    advance(&mut rt, 0.2);

    // A failed flush blocks the switch: no read of the other file and no open-error banner.
    assert_eq!(rt.state.surface.screen(), Screen::Library);
    let elements = rt.elements();
    assert!(!has_text(&elements, strings::OPEN_ERROR_TITLE));
    assert!(rt.find("library-error").is_none());
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("note.md")
    );
    assert_eq!(rt.state.session.source(), edited);
    assert_eq!(root.bytes("note.md"), "# 原文\n".as_bytes());
    assert_eq!(root.bytes("other.md"), "# 另一篇\n".as_bytes());

    // Clearing the failure lets the retry write the preserved draft.
    local.set_writable(true);
    tap(&mut rt, "save-retry");
    advance(&mut rt, 0.2);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));
}

#[test]
fn autosave_does_not_recreate_a_deleted_target_file() {
    let root = TempRoot::new("missing-target");
    let original = "# 原文\n\n内容。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    type_text(&mut rt, "修改");
    std::fs::remove_file(root.path().join("note.md")).expect("delete open note from disk");
    advance(&mut rt, 0.8);

    let edited = "# 原文\n\n内容。\n修改";
    assert_eq!(
        rt.state.session.source(),
        edited,
        "in-memory edit is preserved"
    );
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::SAVE_FAILED),
        "missing target reports 保存失败"
    );
    assert!(
        !root.path().join("note.md").exists(),
        "writing must never silently recreate a deleted/moved file"
    );
    assert!(leftover_files(&root, &[]).is_empty());
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
}

// ---------------------------------------------------------------------------------------------
// Slice 5: reopening the file (same session and a fresh app launch) shows the last saved text.
// ---------------------------------------------------------------------------------------------

#[test]
fn reopening_file_shows_last_saved_content() {
    let root = TempRoot::new("reopen");
    let original = "# 原文\n\n第一段。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "第一次修改");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "第二行");
    advance(&mut rt, 0.8);
    let edited = "# 原文\n\n第一段。\n第一次修改\n第二行";
    assert_eq!(rt.state.session.source(), edited);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Back to the library and reopen the same file: preview renders the saved text and the
    // editor reopens with exactly those bytes.
    tap(&mut rt, "edit-back");
    assert_eq!(rt.state.surface.screen(), Screen::Library);
    open_doc(&mut rt, "note.md");
    assert_eq!(rt.state.session.source(), edited);
    let elements = rt.elements();
    let paragraph = text_containing(&elements, "第一次修改");
    assert!(
        paragraph.text.as_deref().unwrap().contains("第二行"),
        "preview renders the last saved content: {:?}",
        paragraph.text
    );
    tap(&mut rt, "edit-fab");
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor reopened");
    assert_eq!(textbox.text.as_deref(), Some(edited));

    // A fresh app launch over the same directory also reads the saved content from disk.
    drop(rt);
    let mut fresh = launch_in(root.path());
    open_doc(&mut fresh, "note.md");
    assert_eq!(fresh.state.session.source(), edited);
    let elements = fresh.elements();
    assert!(text_containing(&elements, "第一次修改").text.is_some());
    tap(&mut fresh, "edit-fab");
    let textbox = fresh
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor in fresh launch");
    assert_eq!(textbox.text.as_deref(), Some(edited));
}

// ---------------------------------------------------------------------------------------------
// Slice 6: background / focus loss flushes pending edits immediately instead of waiting 600ms.
// ---------------------------------------------------------------------------------------------

#[test]
fn background_focus_loss_and_visibility_flush_pending_edits_immediately() {
    let root = TempRoot::new("flush");
    let original = "# 原文\n\n内容。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    // Focus loss (another app takes focus / window goes inactive) flushes before the debounce.
    type_text(&mut rt, "焦点前");
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "still inside debounce"
    );
    assert!(has_text(&rt.elements(), strings::SAVING));
    rt.window_focus(false);
    rt.frame(0.0);
    let after_focus = "# 原文\n\n内容。\n焦点前";
    assert_eq!(
        root.bytes("note.md"),
        after_focus.as_bytes(),
        "losing focus flushes pending edits immediately"
    );
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Window off-screen / backgrounded (on_visibility(false)) also flushes immediately.
    rt.window_focus(true);
    rt.frame(0.0);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "离屏");
    assert_eq!(root.bytes("note.md"), after_focus.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVING));
    rt.set_live_visible(false);
    rt.frame(0.0);
    let after_visibility = "# 原文\n\n内容。\n焦点前离屏";
    assert_eq!(
        root.bytes("note.md"),
        after_visibility.as_bytes(),
        "going off-screen/background flushes pending edits immediately"
    );
    assert!(has_text(&rt.elements(), strings::SAVED));

    // No duplicate/late write after the original debounce would have elapsed.
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("note.md"), after_visibility.as_bytes());
    assert!(leftover_files(&root, &["note.md"]).is_empty());
}

#[test]
fn leaving_the_document_flushes_pending_edits_and_closing_flushes_too() {
    let root = TempRoot::new("flush-close");
    let original = "# 原文\n\n内容。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "离开前");
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    // Tapping back right after an edit flushes instead of losing the pending debounce.
    tap(&mut rt, "edit-back");
    assert_eq!(rt.state.surface.screen(), Screen::Library);
    let after_back = "# 原文\n\n内容。\n离开前";
    assert_eq!(root.bytes("note.md"), after_back.as_bytes());

    // Reopen, edit and close the window: the close hook flushes the pending debounce.
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "关闭前");
    assert_eq!(root.bytes("note.md"), after_back.as_bytes());
    rt.request_close();
    rt.frame(0.0);
    assert_eq!(
        root.bytes("note.md"),
        "# 原文\n\n内容。\n离开前关闭前".as_bytes(),
        "closing flushes pending edits"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 3b: a pending debounced save still completes after toggling to the rendered preview.
// ---------------------------------------------------------------------------------------------

#[test]
fn autosave_completes_while_viewing_preview() {
    let root = TempRoot::new("autosave-preview");
    let original = "# 原文\n\n内容。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "预览中");
    let latest = "# 原文\n\n内容。\n预览中";

    // Immediately switch to preview inside the debounce window: status is still 保存中….
    tap(&mut rt, "preview-fab");
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVING));
    assert!(
        text_containing(&elements, "预览中").text.is_some(),
        "preview renders the unsaved latest source immediately"
    );
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "write still debounced"
    );

    // The timer keeps running while reading the preview and lands the latest bytes.
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), latest.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVED));
    assert!(!has_text(&elements, strings::SAVING));
    assert!(leftover_files(&root, &["note.md"]).is_empty());
}
