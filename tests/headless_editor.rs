//! Ticket 04 acceptance tests, driven through the single headless Rune app seam: the real app
//! edits a temporary copy of a fixture document and writes back through the local-directory file
//! provider.

use std::path::{Path, PathBuf};

use amarkdown::app::Screen;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::{State, app_with_state, strings};
use rune::{ElementInfo, Env, Key, KeyEvent, Runtime};

const WINDOW: (f32, f32) = (390.0, 844.0);

// ---------------------------------------------------------------------------------------------
// Helpers: virtual clock, temp notes roots, element queries.
// ---------------------------------------------------------------------------------------------

fn advance(rt: &mut Runtime<State>, seconds: f64) {
    let step: f64 = 1.0 / 60.0;
    let mut remaining = seconds;
    while remaining > 1e-9 {
        let dt = step.min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    advance(rt, 0.25);
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "amarkdown-edit-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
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

    fn copy_fixture(&self, name: &str) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name);
        std::fs::copy(source, self.path.join(name)).expect("copy fixture into temp root");
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn bytes(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.path.join(rel)).expect("read temp bytes")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn launch_in(root: &Path) -> Runtime<State> {
    let mut rt = app_with_state(State::new(root)).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

/// Launches against a local root and returns a clone of its `LocalDir` handle so the test can
/// flip its host-side writability switch while the app runs (clones share the writable flag).
fn launch_with_local(root: &Path) -> (Runtime<State>, LocalDir) {
    let dir = LocalDir::new(root);
    let handle = dir.clone();
    let state = State::with_root(NotesRoot::local(dir));
    let mut rt = app_with_state(state).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    (rt, handle)
}

fn open_doc(rt: &mut Runtime<State>, name: &str) {
    rt.click_by_role("button", name);
    advance(rt, 0.2);
}

fn tap(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.2);
}

fn color(hex_color: &str) -> rune::Color {
    rune::color::hex(hex_color).expect("valid test hex colour")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?}"))
}

fn has_text(elements: &[ElementInfo], exact: &str) -> bool {
    elements
        .iter()
        .any(|element| !element.exiting && element.text.as_deref() == Some(exact))
}

fn text_containing<'a>(elements: &'a [ElementInfo], needle: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(needle))
        })
        .unwrap_or_else(|| panic!("no text element containing {needle:?}"))
}

fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

fn press_key(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent::from(key));
    rt.frame(0.0);
}

fn ensure_editor_focused(rt: &mut Runtime<State>) {
    let focused = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .map(|element| element.focused)
        .unwrap_or(false);
    if !focused {
        rt.focus_by_role("textbox", strings::EDITOR_LABEL);
        rt.frame(0.0);
        advance(rt, 0.1);
    }
}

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
    assert_eq!(rt.state.screen, Screen::Edit);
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
    assert_eq!(rt.state.screen, Screen::Preview);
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
// Slice 2: Enter inserts a newline, `/` stays literal, source survives preview ↔ edit toggles.
// ---------------------------------------------------------------------------------------------

#[test]
fn enter_inserts_newline_slash_is_literal_and_toggling_preserves_edits() {
    let root = TempRoot::new("typing");
    root.file("note.md", "# 标题\n\n正文。");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);

    // Plain Enter inserts a newline (does not submit/close the editor); `/` is ordinary text.
    type_text(&mut rt, "第一行");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "/第二行");
    press_key(&mut rt, Key::Enter);
    type_text(&mut rt, "第三行");
    let edited = "# 标题\n\n正文。第一行\n/第二行\n第三行";
    assert_eq!(rt.state.source(), edited);
    assert_eq!(rt.state.screen, Screen::Edit, "Enter keeps the editor open");
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok(),
        "editor still visible after Enter"
    );
    // `/` did not open any palette overlay or get swallowed.
    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .all(|e| e.label.as_deref() != Some("插入块"))
    );

    // Toggle to preview: the latest source is rendered (heading + edited lines).
    tap(&mut rt, "preview-fab");
    assert_eq!(rt.state.screen, Screen::Preview);
    let elements = rt.elements();
    assert!(rt.find_by_role("heading", "标题").is_ok());
    let edited_text = text_containing(&elements, "第一行");
    assert!(
        edited_text.text.as_deref().unwrap().contains("第三行"),
        "rendered preview uses the edited source: {:?}",
        edited_text.text
    );
    assert!(
        elements.iter().any(|element| element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("/第二行"))),
        "literal slash text renders in preview"
    );

    // Toggle back to edit: every edit is still there, and typing continues from the latest text.
    tap(&mut rt, "edit-fab");
    let textbox = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("editor after toggling back");
    assert_eq!(textbox.text.as_deref(), Some(edited));
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "！");
    assert_eq!(rt.state.source(), format!("{edited}！"));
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
    assert_eq!(rt.state.source(), latest);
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

fn textbox_text(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", strings::EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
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
    assert_eq!(rt.state.source(), edited);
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
    assert_eq!(rt.state.source(), edited);
    assert!(leftover_files(&root, &["note.md"]).is_empty());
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
    assert_eq!(rt.state.source(), edited);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Back to the library and reopen the same file: preview renders the saved text and the
    // editor reopens with exactly those bytes.
    tap(&mut rt, "edit-back");
    assert_eq!(rt.state.screen, Screen::Library);
    open_doc(&mut rt, "note.md");
    assert_eq!(rt.state.source(), edited);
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
    assert_eq!(fresh.state.source(), edited);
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
    assert_eq!(rt.state.screen, Screen::Library);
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
