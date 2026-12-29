//! Ticket 10 acceptance tests: the default block-level instant preview editor through the single
//! headless Rune app seam. Assertions use only observable roles, accessible names, visible text,
//! geometry, focus, keyboard/IME, clipboard and real disk bytes.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{KEY_WRAP_CODE, MemorySettings, SettingsStore};
use amarkdown::strings;
use amarkdown::theme::{STUDY_DARK_ID, ThemeCategory};
use rune::{Key, Mods};

fn article_label(ordinal: usize, kind: &str) -> String {
    strings::edit_block_label(ordinal, kind)
}

fn active_label(ordinal: usize, kind: &str) -> String {
    strings::editing_block_label(ordinal, kind)
}

fn block_textbox_text(rt: &rune::Runtime<amarkdown::State>) -> String {
    rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn source_textbox_text(rt: &rune::Runtime<amarkdown::State>) -> String {
    rt.find_by_role("textbox", strings::EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn click_block(rt: &mut rune::Runtime<amarkdown::State>, ordinal: usize, kind: &str) {
    let label = article_label(ordinal, kind);
    rt.click_by_role("article", &label);
    advance(rt, 0.15);
}

fn assert_active_block_present(
    rt: &rune::Runtime<amarkdown::State>,
    ordinal: usize,
    kind: &str,
) -> String {
    let label = active_label(ordinal, kind);
    assert!(
        rt.find_by_role("group", &label).is_ok(),
        "active block card {label:?} is exposed"
    );
    assert!(
        has_text(&rt.elements(), &label),
        "active block header shows {label:?}"
    );
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap_or_else(|err| panic!("inline block source editor: {err}"));
    editor.text.unwrap_or_default()
}

fn assert_active_block(rt: &rune::Runtime<amarkdown::State>, ordinal: usize, kind: &str) -> String {
    let _ = assert_active_block_present(rt, ordinal, kind);
    let label = active_label(ordinal, kind);
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap_or_else(|err| panic!("inline block source editor: {err}"));
    assert!(editor.focused, "inline block source editor holds focus");
    let _ = label;
    assert!(
        rt.elements().iter().any(|e| {
            !e.exiting
                && e.role == "group"
                && e.accessible_name.as_deref() == Some(strings::BLOCK_LIVE_PREVIEW)
        }),
        "active block exposes its live re-render"
    );
    assert!(
        has_text(&rt.elements(), strings::BLOCK_LIVE_PREVIEW_HINT),
        "active block shows the live preview caption"
    );
    assert!(
        rt.find_by_role("button", strings::BLOCK_DONE).is_ok(),
        "active block exposes a 完成 button"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "instant preview editing never opens the full-page Source editor"
    );
    editor.text.unwrap_or_default()
}

#[test]
fn default_screen_is_instant_preview_with_clickable_standard_blocks() {
    let root = TempRoot::new("instant-default");
    root.file(
        "note.md",
        "# 山间小记\n\n第一段含**粗体**。\n\n- 甲\n- 乙\n\n分隔段。\n\n- [ ] 待办\n- [x] 完成\n\n> 引用一句\n\n```rust\nfn main() {}\n```\n",
    );
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Default is the rendered instant preview, never the full-page source editor.
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());
    for name in [
        strings::BACK,
        strings::SOURCE,
        strings::READING,
        strings::OUTLINE,
    ] {
        assert!(
            rt.find_by_role("button", name).is_ok(),
            "preview top bar exposes {name:?}"
        );
    }

    // Standard blocks are rendered with no source markers.
    assert!(text_exact(&rt.elements(), "山间小记").level == Some(1));
    assert!(has_text_containing(&rt.elements(), "第一段含粗体。"));
    assert!(!has_text_containing(&rt.elements(), "**粗体**"));
    assert!(!has_text(&rt.elements(), "# 山间小记"));
    assert!(has_text(&rt.elements(), "甲"));
    assert!(has_text(&rt.elements(), "待办"));

    let expected = [
        (1usize, strings::BLOCK_HEADING),
        (2, strings::BLOCK_PARAGRAPH),
        (3, strings::BLOCK_LIST),
        (4, strings::BLOCK_PARAGRAPH),
        (5, strings::BLOCK_TASK_LIST),
        (6, strings::BLOCK_QUOTE),
        (7, strings::BLOCK_CODE),
    ];
    let elements = rt.elements();
    for (ordinal, kind) in expected {
        let label = article_label(ordinal, kind);
        let block = rt
            .find_by_role("article", &label)
            .unwrap_or_else(|err| panic!("clickable block {label:?}: {err}"));
        assert!(block.focusable, "{label:?} is keyboard focusable");
        assert!(
            block.rect[0] >= -0.5 && block.rect[0] + block.rect[2] <= WINDOW.0 + 0.5,
            "{label:?} fits horizontally: {:?}",
            block.rect
        );
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err()
                && rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
            "no editable source is shown for inactive blocks"
        );
        let _ = &elements;
    }

    // Keyboard Tab visits the pinned top bar first in visual order, then the rendered blocks.
    for expected in [
        strings::BACK,
        strings::SOURCE,
        strings::READING,
        strings::OUTLINE,
        strings::SHARE,
    ] {
        press_key(&mut rt, Key::Tab);
        advance(&mut rt, 0.05);
        let focused = rt
            .elements()
            .into_iter()
            .find(|element| element.focused)
            .expect("focused element after Tab");
        assert_eq!(
            focused.accessible_name.as_deref(),
            Some(expected),
            "top bar Tab order"
        );
    }

    // Clicking a rendered paragraph opens only its own Markdown source at its position.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "第一段含**粗体**。");
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok(),
        "inactive heading block stays rendered while paragraph is active"
    );
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_LIST))
            .is_ok(),
        "inactive list block stays rendered while paragraph is active"
    );
    assert!(has_text(&rt.elements(), "引用一句"));
    assert!(has_text_containing(&rt.elements(), "待办"));
    assert_a11y_clean(&rt, "instant-active-paragraph");

    // 完成 closes the inline editor and restores the rendered paragraph.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
    );
    assert!(has_text_containing(&rt.elements(), "第一段含粗体。"));
}

#[test]
fn each_standard_block_opens_its_own_markdown_source_and_live_renders_edits() {
    let root = TempRoot::new("instant-blocks");
    let source = "# 标题\n\n段落文字。\n\n- 甲\n- 乙\n\n分隔段。\n\n- [ ] 待办\n\n> 引用\n\n```rust\nfn main() {}\n```\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    let blocks = [
        (1usize, strings::BLOCK_HEADING, "# 标题"),
        (2, strings::BLOCK_PARAGRAPH, "段落文字。"),
        (3, strings::BLOCK_LIST, "- 甲\n- 乙"),
        (4, strings::BLOCK_PARAGRAPH, "分隔段。"),
        (5, strings::BLOCK_TASK_LIST, "- [ ] 待办"),
        (6, strings::BLOCK_QUOTE, "> 引用"),
        (7, strings::BLOCK_CODE, "```rust\nfn main() {}\n```"),
    ];
    for (ordinal, kind, expected) in blocks {
        click_block(&mut rt, ordinal, kind);
        assert_eq!(
            block_textbox_text(&rt),
            expected,
            "block {ordinal} source is shown alone"
        );
        assert_active_block(&rt, ordinal, kind);
        // All other standard blocks remain rendered without source markers.
        for (other_ordinal, other_kind, _) in blocks {
            if other_ordinal != ordinal {
                assert!(
                    rt.find_by_role("article", &article_label(other_ordinal, other_kind))
                        .is_ok(),
                    "inactive block {other_ordinal} stays rendered while {ordinal} is active"
                );
            }
        }
        tap_button(&mut rt, strings::BLOCK_DONE);
        advance(&mut rt, 0.1);
    }

    // Editing a heading re-renders it live while every other block remains rendered.
    click_block(&mut rt, 1, strings::BLOCK_HEADING);
    type_text(&mut rt, "增");
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "# 标题增");
    assert!(has_text(&rt.elements(), "标题增"));
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
    );
    assert!(has_text_containing(&rt.elements(), "段落文字。"));
    let edited = source.replace("# 标题", "# 标题增");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), edited);
    // Closing the block returns it to a rendered article without source markers.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(text_exact(&rt.elements(), "标题增").level == Some(1));
    assert!(!has_text(&rt.elements(), "# 标题增"));
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
}

#[test]
fn inline_selection_delete_copy_paste_and_ime_compose_update_shared_source() {
    let root = TempRoot::new("instant-clipboard");
    root.file("note.md", "# 标题\n\n原段落。\n\n```\ncode\n```\n");
    let state = amarkdown::State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "原段落。");

    // Selection delete: select all then Backspace clears the block source live.
    select_all(&mut rt);
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "# 标题\n\n\n\n```\ncode\n```\n");
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_CODE))
            .is_ok(),
        "other blocks remain rendered after deleting the active block source"
    );

    // Type replacement, select all, copy through the real clipboard shortcut.
    type_text(&mut rt, "复制内容");
    advance(&mut rt, 0.1);
    select_all(&mut rt);
    press_key_mods(&mut rt, Key::Command('c'), Mods::CMD);
    rt.frame(0.0);
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some("复制内容")
    );

    // Cut the selection (copy already observed) then paste it back.
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "");
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "复制内容");
    assert!(has_text_containing(&rt.elements(), "复制内容"));

    // IME preedit is not committed until composition finishes; committed text lands in source.
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n复制内容\n\n```\ncode\n```\n",
        "preedit stays out of the shared source until commit"
    );
    rt.finish_composition();
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "复制内容日本語");
    assert!(has_text_containing(&rt.elements(), "复制内容日本語"));
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n复制内容日本語\n\n```\ncode\n```\n"
    );
}

#[test]
fn inline_undo_redo_and_source_editor_share_one_history() {
    let root = TempRoot::new("instant-undo");
    root.file("note.md", "# 标题\n\n段落。\n\n尾段。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);

    type_text(&mut rt, "甲");
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "段落。甲");
    assert!(has_text_containing(&rt.elements(), "段落。甲"));

    // Undo/redo inside the inline editor operate on the shared EditingSession history.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "段落。");
    assert_eq!(root.read_text("note.md"), "# 标题\n\n段落。\n\n尾段。\n");
    press_key_mods(
        &mut rt,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "段落。甲");

    // Switching to the Source editor carries the active block selection/caret and the same source.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    let source_editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("full-page Source editor");
    assert!(source_editor.focused);
    assert_eq!(source_textbox_text(&rt), "# 标题\n\n段落。甲\n\n尾段。\n");
    // Source-editor undo undoes the shared inline edit.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), "# 标题\n\n段落。\n\n尾段。\n");
    // Redo in source brings the inline edit back, then return to instant preview.
    press_key_mods(
        &mut rt,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), "# 标题\n\n段落。甲\n\n尾段。\n");
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。甲");
    // A final inline undo still reaches the same shared history.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "段落。");
    assert_eq!(root.read_text("note.md"), "# 标题\n\n段落。\n\n尾段。\n");
}

#[test]
fn mode_switch_preserves_selection_and_falls_back_to_nearest_block() {
    let root = TempRoot::new("instant-switch");
    root.file("note.md", "# 标题\n\n第二块。\n\n第三块。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Select the whole active block, switch to Source, and replace the preserved selection.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    select_all(&mut rt);
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok());
    type_text(&mut rt, "替换段");
    advance(&mut rt, 0.1);
    assert_eq!(
        source_textbox_text(&rt),
        "# 标题\n\n替换段\n\n第三块。\n",
        "only the block selection carried into Source is replaced"
    );

    // Returning to preview preserves the same active block and its edited source.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "替换段");

    // Editing in Source inside the active block updates the same active block on return.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "乙");
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), "# 标题\n\n替换段乙\n\n第三块。\n");
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "替换段乙");
    assert!(has_text_containing(&rt.elements(), "替换段乙"));

    // Moving the caret to the document end in Source and returning selects the last block.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    press_key(&mut rt, Key::Right);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 3, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "第三块。");

    // Moving the caret to the document start selects the first block.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    press_key(&mut rt, Key::Left);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 1, strings::BLOCK_HEADING);
    assert_eq!(block_textbox_text(&rt), "# 标题");
}

#[test]
fn instant_preview_edit_autosaves_fails_keeps_draft_retries_and_blocks_navigation() {
    let root = TempRoot::new("instant-failure");
    let original = "# 原文\n\n不可丢失。\n";
    root.file("note.md", original);
    root.file("other.md", "# 另一篇\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);

    // Normal debounced autosave writes the inline edit bytes to disk.
    type_text(&mut rt, "一");
    advance(&mut rt, 0.8);
    let first_edit = "# 原文\n\n不可丢失。一\n";
    assert_eq!(root.read_text("note.md"), first_edit);
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Become unwritable: debounce fails, the draft stays in memory and on screen.
    local.set_writable(false);
    type_text(&mut rt, "二");
    advance(&mut rt, 0.8);
    let edited = "# 原文\n\n不可丢失。一二\n";
    assert_eq!(block_textbox_text(&rt), "不可丢失。一二");
    assert_eq!(root.bytes("note.md"), first_edit.as_bytes());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(!has_text(&elements, strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());

    // Back navigation is blocked while the failed write keeps the draft unsaved.
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_active_block_present(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "不可丢失。一二");
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());

    // Retrying while still unwritable keeps both the draft and the failure state.
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert_eq!(root.bytes("note.md"), first_edit.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));

    // Restoring write access and retrying writes the latest in-memory draft.
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert_eq!(root.read_text("note.md"), edited);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    assert_eq!(block_textbox_text(&rt), "不可丢失。一二");
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(has_text_containing(&rt.elements(), "不可丢失。一二"));
}

#[test]
fn appearance_and_theme_switch_keep_active_block_editor_focus_and_unsaved_draft() {
    let root = TempRoot::new("instant-theme");
    root.file("note.md", "# 标题\n\n段落。\n\n另一个段落。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    assert_eq!(block_textbox_text(&rt), "段落。草稿");

    // Runtime appearance switch (light -> dark) keeps the active block, focus, text and draft.
    rt.set_system_dark(true);
    rt.frame(0.0);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。草稿");
    assert!(has_text_containing(&rt.elements(), "段落。草稿"));
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok()
    );
    // Typing continues at the preserved caret inside the active block.
    type_text(&mut rt, "续");
    assert_eq!(block_textbox_text(&rt), "段落。草稿续");

    // A fixed light theme slot switch also keeps active block state and unsaved draft.
    rt.update(|s, _| s.set_theme_slot(ThemeCategory::Light, STUDY_DARK_ID));
    rt.frame(0.0);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。草稿续");
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n段落。草稿续\n\n另一个段落。\n"
    );
}

#[test]
fn small_viewports_and_keyboard_insets_keep_active_editor_usable() {
    for (viewport, keyboard) in [((390.0, 844.0), 260.0), ((360.0, 640.0), 240.0)] {
        let root = TempRoot::new(&format!("instant-geom-{}-{}", viewport.0, viewport.1));
        root.file(
            "note.md",
            "# 标题\n\n可编辑的段落内容，用于检查小屏和软键盘几何，不换到整页源码。\n\n- 项一\n- 项二\n",
        );
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_doc(&mut rt, "note.md");
        click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
        let visible = (viewport.0, viewport.1 - keyboard);

        let card = rt
            .find_by_role("group", &active_label(2, strings::BLOCK_PARAGRAPH))
            .expect("active block card");
        assert_rect_inside_viewport(card.rect, (viewport.0, viewport.1), "active block card");
        let header = rt
            .find_by_role("group", &active_label(2, strings::BLOCK_PARAGRAPH))
            .unwrap();
        assert!(header.rect[0] >= -0.5);
        let editor = rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline editor");
        assert!(editor.focusable);
        assert!(
            editor.rect[0] >= -0.5 && editor.rect[0] + editor.rect[2] <= viewport.0 + 0.5,
            "inline editor fits width at {viewport:?}: {:?}",
            editor.rect
        );
        let done = rt.find_by_role("button", strings::BLOCK_DONE).unwrap();
        assert_rect_inside_viewport(done.rect, visible, "done button with keyboard");

        // Opening the soft keyboard keeps the active inline editor focused and live-rendering.
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.2);
        let editor = rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline editor after keyboard inset");
        assert!(editor.focused);
        assert!(
            editor.rect[0] >= -0.5 && editor.rect[0] + editor.rect[2] <= viewport.0 + 0.5,
            "inline editor fits after keyboard inset at {viewport:?}: {:?}",
            editor.rect
        );
        assert!(
            editor.rect[1] >= -0.5 && editor.rect[1] + editor.rect[3] <= visible.1 + 0.5,
            "inline editor stays visible above the soft keyboard at {viewport:?}: visible={visible:?} rect={:?}",
            editor.rect
        );
        assert!(
            rt.find_by_role("button", strings::BLOCK_DONE).is_ok(),
            "done button remains reachable"
        );
        type_text(&mut rt, "改");
        advance(&mut rt, 0.1);
        assert_eq!(
            block_textbox_text(&rt),
            "可编辑的段落内容，用于检查小屏和软键盘几何，不换到整页源码。改"
        );
        assert!(has_text_containing(&rt.elements(), "改"));
        let card = rt
            .find_by_role("group", &active_label(2, strings::BLOCK_PARAGRAPH))
            .unwrap();
        assert!(
            card.rect[0] >= -0.5 && card.rect[0] + card.rect[2] <= viewport.0 + 0.5,
            "active card fits width after edit at {viewport:?}: {:?}",
            card.rect
        );
        // Inactive blocks remain rendered, unclipped horizontally.
        for (ordinal, kind) in [(1usize, strings::BLOCK_HEADING), (3, strings::BLOCK_LIST)] {
            let block = rt
                .find_by_role("article", &article_label(ordinal, kind))
                .unwrap_or_else(|err| panic!("inactive block {ordinal}: {err}"));
            assert!(
                block.rect[0] >= -0.5 && block.rect[0] + block.rect[2] <= viewport.0 + 0.5,
                "inactive block fits width at {viewport:?}: {:?}",
                block.rect
            );
        }
    }
}

#[test]
fn long_document_keeps_inactive_blocks_stable_and_scrolls_back_to_same_block() {
    let root = TempRoot::new("instant-long");
    let mut source = String::new();
    for index in 1..=24 {
        source.push_str(&format!(
            "## 小节 {index}\n\n这是第 {index} 段普通正文，保持渲染不显示 Markdown 源标记。\n\n"
        ));
    }
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    let before: Vec<String> = (1..=12)
        .map(|ordinal| article_label((ordinal - 1) * 2 + 1, strings::BLOCK_HEADING))
        .collect();
    let elements_before = rt.elements();
    let heading_rects: Vec<[f32; 4]> = before
        .iter()
        .filter_map(|label| {
            elements_before
                .iter()
                .find(|e| {
                    !e.exiting && e.role == "article" && e.accessible_name.as_deref() == Some(label)
                })
                .map(|e| e.rect)
        })
        .collect();
    assert!(!heading_rects.is_empty());

    // Activate an early paragraph and edit it: already-rendered inactive blocks above stay stable
    // and every inactive block remains present without exiting/duplication or clipping.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "新增");
    advance(&mut rt, 0.1);
    let elements = rt.elements();
    let article_count = elements
        .iter()
        .filter(|e| !e.exiting && e.role == "article")
        .count();
    assert_eq!(article_count, 47, "24*2 - 1 active block stays rendered");
    let first_label = &before[0];
    let first_rect = rt
        .find_by_role("article", first_label)
        .unwrap_or_else(|err| panic!("inactive heading {first_label}: {err}"))
        .rect;
    assert_eq!(
        first_rect, heading_rects[0],
        "inactive block above the active block keeps its geometry and is not rebuilt/clipped"
    );
    for label in &before {
        let heading = rt
            .find_by_role("article", label)
            .unwrap_or_else(|err| panic!("inactive heading {label}: {err}"));
        assert!(
            heading.rect[0] >= -0.5 && heading.rect[0] + heading.rect[2] <= WINDOW.0 + 0.5,
            "inactive heading {label} stays unclipped"
        );
    }
    assert!(
        elements
            .iter()
            .filter(|e| !e.exiting && e.role == "article")
            .all(|e| e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= WINDOW.0 + 0.5),
        "no inactive block is clipped horizontally"
    );
    assert_eq!(
        text_count(
            &elements,
            "这是第 24 段普通正文，保持渲染不显示 Markdown 源标记。"
        ),
        1
    );
    let live = rt
        .find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
        .expect("live preview group");
    assert!(
        live.rect[0] >= -0.5 && live.rect[0] + live.rect[2] <= WINDOW.0 + 0.5,
        "live preview fits card width: {:?}",
        live.rect
    );
    assert_eq!(
        block_textbox_text(&rt),
        "这是第 1 段普通正文，保持渲染不显示 Markdown 源标记。新增"
    );

    // Return to the rendered block, then locate a far block through the Source editor and return:
    // the preview scrolls the same block into view.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    press_key(&mut rt, Key::Right);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.3);
    let last_article = rt
        .find_by_role("article", &article_label(48, strings::BLOCK_PARAGRAPH))
        .expect("last block rendered");
    let main = rt.find_by_role("main", strings::PREVIEW_MAIN).unwrap();
    assert!(
        last_article.rect[1] < main.rect[1] + main.rect[3]
            && last_article.rect[1] + last_article.rect[3] > main.rect[1],
        "returning from Source scrolls the same last block into view: block={:?} main={:?}",
        last_article.rect,
        main.rect
    );
    // Inactive rendered blocks still show no source markers.
    assert!(has_text(&rt.elements(), "小节 24"));
    assert!(!has_text(&rt.elements(), "## 小节 24"));

    // Clicking the last rendered block opens its inline editor and keeps it on screen.
    rt.click_by_role("article", &article_label(48, strings::BLOCK_PARAGRAPH));
    advance(&mut rt, 0.2);
    assert_active_block(&rt, 48, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        block_textbox_text(&rt),
        "这是第 24 段普通正文，保持渲染不显示 Markdown 源标记。"
    );
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap();
    let main = rt.find_by_role("main", strings::PREVIEW_MAIN).unwrap();
    assert!(
        editor.rect[1] + editor.rect[3] > main.rect[1]
            && editor.rect[1] < main.rect[1] + main.rect[3]
            && editor.rect[0] >= -0.5
            && editor.rect[0] + editor.rect[2] <= WINDOW.0 + 0.5,
        "last block inline editor is scrolled into view: editor={:?} main={:?}",
        editor.rect,
        main.rect
    );
}

#[test]
fn reading_mode_hides_inline_editing_and_custom_blocks_degrade_without_corruption() {
    let root = TempRoot::new("instant-reading-custom");
    let source = "# 标题\n\n标准段落。\n\n<!-- tabs -->\n# | 甲\n- 标签正文\n\n# | 乙\n- 另一段\n<!-- /tabs -->\n\n<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->\n\n```rust\nfn main() {}\n```\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Custom blocks stay rendered and interactive; they are not wrapped as standard editable
    // articles, while standard blocks around them remain clickable with exact source.
    assert!(rt.find_by_role("tab", "甲").is_ok());
    assert!(rt.find_by_role("button", "摘要").is_ok());
    let heading = rt
        .find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
        .expect("standard heading block");
    assert!(heading.focusable);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "标准段落。");
    type_text(&mut rt, "改");
    advance(&mut rt, 0.8);
    let expected = source.replace("标准段落。", "标准段落。改");
    assert_eq!(root.read_text("note.md"), expected);
    assert!(
        rt.find_by_role("tab", "甲").is_ok(),
        "custom tabs block source stayed intact while editing a standard block"
    );
    rt.click_by_role("tab", "乙");
    advance(&mut rt, 0.1);
    assert!(has_text_containing(&rt.elements(), "另一段"));
    assert_eq!(root.read_text("note.md"), expected);
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);

    // Reading mode is read-only: top bar editing entry points and inline editing wrappers vanish.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
    assert!(rt.find_by_role("button", strings::SOURCE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_err()
    );
    assert!(has_text_containing(&rt.elements(), "标准段落。改"));
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("button", strings::SOURCE).is_ok());
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
    );
    assert_eq!(root.read_text("note.md"), expected);
}

#[test]
fn unsupported_markdown_and_empty_document_degrade_safely() {
    let root = TempRoot::new("instant-degrade");
    let source = "<!-- unknown -->\n普通文字\n<!-- /unknown -->\n\n```\n未闭合代码块\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text(&rt.elements(), "普通文字"));
    // At least one standard editable block exists; editing it never rewrites unknown custom
    // blocks or drops bytes.
    let articles: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.role == "article")
        .filter_map(|e| e.accessible_name)
        .collect();
    assert!(
        !articles.is_empty(),
        "standard blocks degrade to editable blocks"
    );
    if let Some(label) = articles.last().cloned() {
        rt.click_by_role("article", &label);
        advance(&mut rt, 0.15);
        let before = block_textbox_text(&rt);
        type_text(&mut rt, "!");
        advance(&mut rt, 0.8);
        let after = root.read_text("note.md");
        let expected = source.replacen(&before, &format!("{before}!"), 1);
        assert_eq!(
            after, expected,
            "editing the degraded block changes only its own bytes"
        );
        assert!(
            after.contains("<!-- unknown -->") && after.contains("普通文字"),
            "unknown block bytes remain intact after editing: {after:?}"
        );
    }

    // A brand-new empty note opens instant preview with an empty inline block ready to type.
    root.file("empty.md", "");
    let mut rt = launch_in(root.path());
    rt.click_by_role("button", "empty.md");
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text(&rt.elements(), strings::BLOCK_EMPTY_HINT));
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "");
    type_text(&mut rt, "# 草稿");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("empty.md"), "# 草稿");
}

#[test]
fn active_inline_editor_passes_accessibility_audit_in_both_themes() {
    let root = TempRoot::new("instant-a11y");
    root.file("note.md", "# 标题\n\n正文段落。\n\n- 列表项\n");
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let mut rt = launch_local(root.path(), dark);
        open_doc(&mut rt, "note.md");
        assert_a11y_clean(&rt, &format!("instant-preview-{theme}"));
        click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
        assert_a11y_clean(&rt, &format!("instant-active-{theme}"));
        let a11y = rt.accessibility_json().to_string();
        assert!(a11y.contains(&active_label(2, strings::BLOCK_PARAGRAPH)));
        assert!(a11y.contains(strings::BLOCK_EDITOR_LABEL));
        assert!(a11y.contains(strings::BLOCK_LIVE_PREVIEW));
        tap_button(&mut rt, strings::BLOCK_DONE);
        advance(&mut rt, 0.1);
        assert_a11y_clean(&rt, &format!("instant-closed-{theme}"));
    }
}

#[test]
fn source_editor_from_idle_preview_preserves_legacy_caret_and_returns_rendered_blocks() {
    let root = TempRoot::new("instant-idle-source");
    root.file("note.md", "# 标题\n\n第一段。\n\n第二段。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "前");
    advance(&mut rt, 0.1);
    assert_eq!(
        source_textbox_text(&rt),
        "# 标题\n\n第一段。\n\n第二段。\n前",
        "idle preview entering Source keeps the session caret position"
    );
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "returning from idle Source shows rendered instant preview blocks"
    );
    assert!(has_text_containing(&rt.elements(), "前"));
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok(),
        "heading block remains rendered after idle mode switch"
    );
}

#[test]
fn unwrapped_code_block_taps_open_inline_editor_and_swipe_scrolls_without_editing() {
    let root = TempRoot::new("instant-wrap-off");
    root.file(
        "long.md",
        "# 长行\n\n```rust\nlet built_in_long_line = \"abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz0123456789\";\n```\n",
    );
    let store = MemorySettings::new();
    store.set(KEY_WRAP_CODE, "false").expect("seed wrap off");
    let state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
    let mut rt = launch_state_in(state, false, (390.0, 844.0));
    open_card(&mut rt, "long.md");
    advance(&mut rt, 0.15);

    // The clickable code content lives inside the horizontal scroller, so tapping it still opens
    // exactly this block's Markdown source.
    click_block(&mut rt, 2, strings::BLOCK_CODE);
    assert_active_block_present(&rt, 2, strings::BLOCK_CODE);
    assert_eq!(
        block_textbox_text(&rt),
        "```rust\nlet built_in_long_line = \"abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz0123456789\";\n```"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "closing returns the code block to rendered form"
    );

    // A horizontal swipe scrolls the unwrapped code frame instead of activating the block editor.
    let elements = rt.elements();
    let text = elements
        .iter()
        .find(|e| {
            e.text
                .as_deref()
                .is_some_and(|text| text.contains("let built_in_long_line"))
        })
        .expect("built-in long line");
    let mut scroll_idx = text.parent;
    while let Some(index) = scroll_idx {
        if elements[index].scroll_axes[0] {
            break;
        }
        scroll_idx = elements[index].parent;
    }
    let viewport = &elements[scroll_idx.expect("horizontal scroller")];
    let y = viewport.rect[1] + viewport.rect[3] / 2.0;
    let from = (viewport.rect[0] + viewport.rect[2] - 24.0, y);
    let to = (viewport.rect[0] + 24.0, y);
    swipe(&mut rt, from, to);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "swiping a horizontally scrollable code block must not open the inline editor"
    );
}
