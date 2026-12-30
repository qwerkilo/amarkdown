//! Ticket 11 acceptance tests: block structure edits, the 11 selection format actions and the
//! 12 slash commands inside the block-level instant preview editor, all through the single
//! headless app seam. Assertions use only observable roles, accessible names, visible text,
//! geometry, focus, keyboard/IME/clipboard, rendered PNGs and real disk bytes.

mod common;

use common::*;

use std::path::Path;

use amarkdown::State;
use amarkdown::image_picker::{FileImagePicker, ImagePicker};
use amarkdown::strings;
use rune::{Key, Mods, Runtime};

fn block_source(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn rendered_has_text(rt: &Runtime<State>, text: &str) -> bool {
    rt.elements().iter().any(|element| {
        !element.exiting && element.role != "textbox" && element.text.as_deref() == Some(text)
    })
}

fn rendered_has_containing(rt: &Runtime<State>, needle: &str) -> bool {
    rt.elements().iter().any(|element| {
        !element.exiting
            && element.role != "textbox"
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(needle))
    })
}

fn active_label(ordinal: usize, kind: &str) -> String {
    strings::editing_block_label(ordinal, kind)
}

fn click_block(rt: &mut Runtime<State>, ordinal: usize, kind: &str) {
    rt.click_by_role("article", &strings::edit_block_label(ordinal, kind));
    advance(rt, 0.15);
}

fn open_instant(tag: &str, content: &str) -> (TempRoot, Runtime<State>) {
    let root = TempRoot::new(tag);
    root.file("note.md", content);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    (root, rt)
}

fn open_active(tag: &str, content: &str, ordinal: usize, kind: &str) -> (TempRoot, Runtime<State>) {
    let (root, mut rt) = open_instant(tag, content);
    click_block(&mut rt, ordinal, kind);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline block editor")
            .focused,
        "clicked block editor holds focus"
    );
    (root, rt)
}

fn assert_active(rt: &Runtime<State>, ordinal: usize, kind: &str, source: &str) {
    let label = active_label(ordinal, kind);
    assert!(
        rt.find_by_role("group", &label).is_ok(),
        "active block card {label:?} is exposed"
    );
    assert_eq!(block_source(rt), source, "active block source");
}

fn move_caret_start(rt: &mut Runtime<State>) {
    select_all(rt);
    press_key(rt, Key::Left);
    advance(rt, 0.05);
}

fn move_caret_end(rt: &mut Runtime<State>) {
    select_all(rt);
    press_key(rt, Key::Right);
    advance(rt, 0.05);
}

fn rects_overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn reveal_toolbar_action(rt: &mut Runtime<State>, viewport: (f32, f32), name: &str) {
    for _ in 0..6 {
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar landmark");
        let y = toolbar.rect[1] + toolbar.rect[3] / 2.0;
        let button = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("format action {name:?}: {err}"));
        let right = button.rect[0] + button.rect[2];
        let bar_right = toolbar.rect[0] + toolbar.rect[2];
        if button.rect[0] >= toolbar.rect[0] - 0.5 && right <= bar_right + 0.5 {
            return;
        }
        let left = toolbar.rect[0];
        let right_edge = toolbar.rect[0] + toolbar.rect[2];
        if right > bar_right {
            swipe(rt, (right_edge - 16.0, y), (left + 16.0, y));
        } else {
            swipe(rt, (left + 16.0, y), (right_edge - 16.0, y));
        }
    }
    panic!("could not reveal format action {name:?} in the toolbar on {viewport:?}");
}

fn tap_format(rt: &mut Runtime<State>, viewport: (f32, f32), name: &str) {
    reveal_toolbar_action(rt, viewport, name);
    tap_button(rt, name);
    advance(rt, 0.1);
}

fn reveal_palette_command(rt: &mut Runtime<State>, viewport: (f32, f32), name: &str) {
    for _ in 0..10 {
        let dialog = rt
            .find_by_role("dialog", strings::PALETTE_TITLE)
            .expect("palette dialog");
        let item = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("palette command {name:?}: {err}"));
        let dialog_bottom = dialog.rect[1] + dialog.rect[3];
        if item.rect[1] >= dialog.rect[1] - 0.5
            && item.rect[1] + item.rect[3] <= dialog_bottom + 0.5
        {
            return;
        }
        let x = dialog.rect[0] + dialog.rect[2] / 2.0;
        if item.rect[1] + item.rect[3] > dialog_bottom {
            swipe(rt, (x, dialog_bottom - 24.0), (x, dialog.rect[1] + 24.0));
        } else {
            swipe(rt, (x, dialog.rect[1] + 24.0), (x, dialog_bottom - 24.0));
        }
    }
    panic!("could not scroll palette to reveal {name:?} on {viewport:?}");
}

#[test]
fn structure_prefixes_backspace_and_undo_redo_change_active_block_kind_live() {
    let (root, mut rt) = open_active(
        "instant-structure-prefix",
        "标题\n",
        1,
        strings::BLOCK_PARAGRAPH,
    );
    assert_eq!(block_source(&rt), "标题");

    // Typing a Markdown prefix at the block start re-parses into a heading live.
    move_caret_start(&mut rt);
    type_text(&mut rt, "# ");
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_HEADING, "# 标题");
    let elements = rt.elements();
    assert_eq!(
        text_exact(&elements, "标题").level,
        Some(1),
        "live preview renders an h1"
    );
    assert!(
        !rendered_has_text(&rt, "# 标题"),
        "rendered preview hides the source prefix"
    );

    // Undo/redo traverse the shared history for prefix edits (space then '#').
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "#标题");
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "标题");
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
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "#标题");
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
    assert_active(&rt, 1, strings::BLOCK_HEADING, "# 标题");
    assert_eq!(text_exact(&rt.elements(), "标题").level, Some(1));

    // Backspace immediately after the prefix removes the whole block marker.
    move_caret_start(&mut rt);
    press_key(&mut rt, Key::Right);
    press_key(&mut rt, Key::Right);
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "标题");

    // List, quote and fence prefixes each change structure live; smart Backspace removes them.
    type_text(&mut rt, "- ");
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_LIST, "- 标题");
    assert!(
        rt.elements()
            .iter()
            .any(|element| !element.exiting && element.role == "listitem")
    );
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "标题");

    type_text(&mut rt, "> ");
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_QUOTE, "> 标题");
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "标题");

    type_text(&mut rt, "```");
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_CODE, "```标题");
    press_key(&mut rt, Key::Backspace);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "标题");

    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "标题\n");
}

#[test]
fn enter_splits_paragraph_and_continues_lists_and_tasks_with_undo_redo() {
    let (root, mut rt) = open_active(
        "instant-structure-split",
        "甲乙\n\n尾段\n",
        1,
        strings::BLOCK_PARAGRAPH,
    );
    // Put the caret between 甲 and 乙.
    move_caret_start(&mut rt);
    press_key(&mut rt, Key::Right);
    advance(&mut rt, 0.05);

    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert_eq!(
        block_source(&rt),
        "甲\n乙",
        "one Enter keeps the soft break inside the same paragraph block"
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.15);
    assert_active(&rt, 2, strings::BLOCK_PARAGRAPH, "乙");
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(1, strings::BLOCK_PARAGRAPH)
        )
        .is_ok(),
        "the split-off first paragraph renders as an inactive article"
    );
    assert!(has_text(&rt.elements(), "甲"));

    type_text(&mut rt, "改");
    advance(&mut rt, 0.1);
    assert_active(&rt, 2, strings::BLOCK_PARAGRAPH, "改乙");
    assert!(has_text(&rt.elements(), "改乙"));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "甲\n\n改乙\n\n尾段\n");

    // Undo typing, then undo the split newline, then redo both back into the second block.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(root.read_text("note.md"), "甲\n\n改乙\n\n尾段\n");
    assert!(block_source(&rt).contains("乙"));
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert!(
        block_source(&rt).contains("甲") && block_source(&rt).contains("乙"),
        "undoing the split restores one paragraph block: {:?}",
        block_source(&rt)
    );
    press_key_mods(
        &mut rt,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt, 0.15);
    assert_eq!(
        block_source(&rt),
        "乙",
        "redo the split re-targets the caret's second paragraph block"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "甲\n\n乙\n\n尾段\n");

    // Enter on a list line continues the list with the next marker.
    let (root_list, mut rt_list) =
        open_active("instant-list-continue", "- 甲", 1, strings::BLOCK_LIST);
    move_caret_end(&mut rt_list);
    press_key(&mut rt_list, Key::Enter);
    advance(&mut rt_list, 0.1);
    assert_eq!(block_source(&rt_list), "- 甲\n- ");
    type_text(&mut rt_list, "乙");
    advance(&mut rt_list, 0.1);
    assert_active(&rt_list, 1, strings::BLOCK_LIST, "- 甲\n- 乙");
    assert!(has_text(&rt_list.elements(), "乙"));
    advance(&mut rt_list, 0.8);
    assert_eq!(root_list.read_text("note.md"), "- 甲\n- 乙");

    // Ordered and task list continuation increment numbers and keep unchecked task markers.
    let (root_ordered, mut rt_ordered) =
        open_active("instant-ordered-continue", "1. 甲", 1, strings::BLOCK_LIST);
    move_caret_end(&mut rt_ordered);
    press_key(&mut rt_ordered, Key::Enter);
    advance(&mut rt_ordered, 0.1);
    assert_eq!(block_source(&rt_ordered), "1. 甲\n2. ");
    type_text(&mut rt_ordered, "乙");
    advance(&mut rt_ordered, 0.1);
    assert_active(&rt_ordered, 1, strings::BLOCK_LIST, "1. 甲\n2. 乙");
    advance(&mut rt_ordered, 0.8);
    assert_eq!(root_ordered.read_text("note.md"), "1. 甲\n2. 乙");

    let (root_task, mut rt_task) = open_active(
        "instant-task-continue",
        "- [ ] 待办",
        1,
        strings::BLOCK_TASK_LIST,
    );
    move_caret_end(&mut rt_task);
    press_key(&mut rt_task, Key::Enter);
    advance(&mut rt_task, 0.1);
    assert_eq!(block_source(&rt_task), "- [ ] 待办\n- [ ] ");
    type_text(&mut rt_task, "完成");
    advance(&mut rt_task, 0.1);
    assert_active(
        &rt_task,
        1,
        strings::BLOCK_TASK_LIST,
        "- [ ] 待办\n- [ ] 完成",
    );
    advance(&mut rt_task, 0.8);
    assert_eq!(root_task.read_text("note.md"), "- [ ] 待办\n- [ ] 完成");

    // Enter on an empty list item removes the marker and leaves a blank paragraph gap.
    let (root_exit, mut rt_exit) = open_active("instant-list-exit", "- 甲", 1, strings::BLOCK_LIST);
    move_caret_end(&mut rt_exit);
    press_key(&mut rt_exit, Key::Enter);
    advance(&mut rt_exit, 0.1);
    assert_eq!(block_source(&rt_exit), "- 甲\n- ");
    press_key(&mut rt_exit, Key::Enter);
    advance(&mut rt_exit, 0.1);
    assert_active(&rt_exit, 1, strings::BLOCK_LIST, "- 甲\n\n");
    advance(&mut rt_exit, 0.8);
    assert_eq!(root_exit.read_text("note.md"), "- 甲\n\n");
    // Backspace removes a full leading marker after content: list becomes paragraph.
    let (root_prefix, mut rt_prefix) =
        open_active("instant-prefix-remove", "- 标题", 1, strings::BLOCK_LIST);
    move_caret_start(&mut rt_prefix);
    press_key(&mut rt_prefix, Key::Right);
    press_key(&mut rt_prefix, Key::Right);
    press_key(&mut rt_prefix, Key::Backspace);
    advance(&mut rt_prefix, 0.1);
    assert_active(&rt_prefix, 1, strings::BLOCK_PARAGRAPH, "标题");
    advance(&mut rt_prefix, 0.8);
    assert_eq!(root_prefix.read_text("note.md"), "标题");
}

#[test]
fn format_toolbar_inline_actions_apply_to_active_block_selection_and_live_render() {
    for (name, expected) in [
        (strings::FORMAT_BOLD, "**word**"),
        (strings::FORMAT_ITALIC, "*word*"),
        (strings::FORMAT_STRIKETHROUGH, "~~word~~"),
        (strings::FORMAT_INLINE_CODE, "`word`"),
        (strings::FORMAT_INLINE_MATH, "$word$"),
    ] {
        let (root, mut rt) =
            open_active("instant-format-inline", "word", 1, strings::BLOCK_PARAGRAPH);
        select_all(&mut rt);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(block_source(&rt), expected, "{name} wraps active selection");
        assert_eq!(
            block_source(&rt),
            expected,
            "{name} keeps live source in active block"
        );
        assert!(
            rendered_has_containing(&rt, "word"),
            "{name} re-renders the wrapped text live"
        );
        assert!(has_text(&rt.elements(), strings::SAVING));
        advance(&mut rt, 0.8);
        assert_eq!(root.read_text("note.md"), expected);
        assert!(has_text(&rt.elements(), strings::SAVED));
        // Inner text stays selected so typing replaces it.
        type_text(&mut rt, "X");
        assert_eq!(
            block_source(&rt),
            expected.replace("word", "X"),
            "{name} keeps inner selection"
        );
        advance(&mut rt, 0.8);
        assert_eq!(root.read_text("note.md"), expected.replace("word", "X"));

        // Undo twice: first the typed replacement, then the toolbar format itself; redo restores
        // the format action through the shared history.
        press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
        advance(&mut rt, 0.1);
        assert_eq!(
            block_source(&rt),
            expected,
            "{name} undo restores the formatted word before undoing typing"
        );
        press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
        advance(&mut rt, 0.1);
        assert_eq!(
            block_source(&rt),
            "word",
            "{name} undo removes the toolbar format action"
        );
        assert!(
            rendered_has_text(&rt, "word"),
            "{name} live render restores the unformatted word"
        );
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
        assert_eq!(
            block_source(&rt),
            expected,
            "{name} redo reapplies the toolbar format action"
        );
        advance(&mut rt, 0.8);
        assert_eq!(
            root.read_text("note.md"),
            expected,
            "{name} autosaves the redone format"
        );
    }

    // Link wraps selected text and selects the URL placeholder.
    let (root_link, mut rt_link) =
        open_active("instant-format-link", "word", 1, strings::BLOCK_PARAGRAPH);
    select_all(&mut rt_link);
    tap_format(&mut rt_link, WINDOW, strings::FORMAT_LINK);
    let wrapped = format!("[word]({})", strings::FORMAT_LINK_URL);
    assert_eq!(block_source(&rt_link), wrapped);
    assert!(rendered_has_text(&rt_link, "word"));
    type_text(&mut rt_link, "target");
    assert_eq!(block_source(&rt_link), "[word](target)");
    advance(&mut rt_link, 0.8);
    assert_eq!(root_link.read_text("note.md"), "[word](target)");

    // Block format actions convert the active block structurally and toggle back off.
    for (name, prefixed, kind) in [
        (strings::FORMAT_HEADING, "## word", strings::BLOCK_HEADING),
        (strings::FORMAT_QUOTE, "> word", strings::BLOCK_QUOTE),
        (strings::FORMAT_BULLET_LIST, "- word", strings::BLOCK_LIST),
        (strings::FORMAT_ORDERED_LIST, "1. word", strings::BLOCK_LIST),
        (
            strings::FORMAT_TASK_LIST,
            "- [ ] word",
            strings::BLOCK_TASK_LIST,
        ),
    ] {
        let (root, mut rt) =
            open_active("instant-format-block", "word", 1, strings::BLOCK_PARAGRAPH);
        tap_format(&mut rt, WINDOW, name);
        assert_active(&rt, 1, kind, prefixed);
        assert!(rendered_has_text(&rt, "word"));
        advance(&mut rt, 0.8);
        assert_eq!(root.read_text("note.md"), prefixed, "{name} autosaves");
        tap_format(&mut rt, WINDOW, name);
        assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "word");
        advance(&mut rt, 0.8);
        assert_eq!(root.read_text("note.md"), "word", "{name} toggles off");
    }

    // Keyboard activation of a focused toolbar action applies at the active block caret.
    let (root_key, mut rt_key) =
        open_active("instant-format-keyboard", "", 1, strings::BLOCK_PARAGRAPH);
    rt_key.focus_by_role("button", strings::FORMAT_BOLD);
    advance(&mut rt_key, 0.1);
    press_key(&mut rt_key, Key::Enter);
    advance(&mut rt_key, 0.1);
    assert!(
        rt_key
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline editor after keyboard format")
            .focused
    );
    type_text(&mut rt_key, "K");
    assert_eq!(block_source(&rt_key), "**K**");
    advance(&mut rt_key, 0.8);
    assert_eq!(root_key.read_text("note.md"), "**K**");

    // Block kind change via toolbar is covered by shared undo/redo.
    let (root_undo, mut rt_undo) = open_active(
        "instant-format-undo-kind",
        "word",
        1,
        strings::BLOCK_PARAGRAPH,
    );
    tap_format(&mut rt_undo, WINDOW, strings::FORMAT_HEADING);
    assert_active(&rt_undo, 1, strings::BLOCK_HEADING, "## word");
    press_key_mods(&mut rt_undo, Key::Command('z'), Mods::CMD);
    advance(&mut rt_undo, 0.1);
    assert_active(&rt_undo, 1, strings::BLOCK_PARAGRAPH, "word");
    press_key_mods(
        &mut rt_undo,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt_undo, 0.1);
    assert_active(&rt_undo, 1, strings::BLOCK_HEADING, "## word");
    advance(&mut rt_undo, 0.8);
    assert_eq!(root_undo.read_text("note.md"), "## word");
}

#[test]
fn slash_palette_all_twelve_commands_insert_in_instant_preview_with_live_render_and_autosave() {
    let cases = [
        (
            strings::PALETTE_UNORDERED_LIST_NAME,
            strings::SNIPPET_UNORDERED_LIST,
            strings::BLOCK_LIST,
            "- 列表项",
        ),
        (
            strings::PALETTE_ORDERED_LIST_NAME,
            strings::SNIPPET_ORDERED_LIST,
            strings::BLOCK_LIST,
            "1. 列表项",
        ),
        (
            strings::PALETTE_TASK_LIST_NAME,
            strings::SNIPPET_TASK_LIST,
            strings::BLOCK_TASK_LIST,
            "- [ ] 待办事项",
        ),
        (
            strings::PALETTE_QUOTE_NAME,
            strings::SNIPPET_QUOTE,
            strings::BLOCK_QUOTE,
            "> 引用",
        ),
        (
            strings::PALETTE_TABLE_NAME,
            strings::SNIPPET_TABLE,
            strings::BLOCK_TABLE,
            "| 名称 | 说明 |\n| --- | --- |\n| 项目一 | 内容一 |\n| 项目二 | 内容二 |",
        ),
        (
            strings::PALETTE_DIVIDER_NAME,
            strings::SNIPPET_DIVIDER,
            strings::BLOCK_THEMATIC_BREAK,
            "---",
        ),
        (
            strings::PALETTE_MATH_NAME,
            strings::SNIPPET_MATH,
            strings::BLOCK_MATH,
            "$$\nE = mc^2\n$$",
        ),
        (
            strings::PALETTE_MERMAID_NAME,
            strings::SNIPPET_MERMAID,
            strings::BLOCK_CODE,
            "```mermaid\ngraph TD\n  A[开始] --> B[结束]\n```",
        ),
    ];
    for (name, snippet, kind, expected_source) in cases {
        let (root, mut rt) =
            open_active("instant-slash-command", "正文", 1, strings::BLOCK_PARAGRAPH);
        tap_button(&mut rt, strings::PALETTE_OPEN);
        advance(&mut rt, 0.4);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
        reveal_palette_command(&mut rt, WINDOW, name);
        rt.click_by_role("button", name);
        advance(&mut rt, 0.15);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
        let expected_doc = format!("正文{snippet}");
        assert_eq!(
            root.read_text("note.md"),
            "正文",
            "{name} write stays debounced"
        );
        assert!(has_text(&rt.elements(), strings::SAVING));
        advance(&mut rt, 0.8);
        assert_eq!(
            root.read_text("note.md"),
            expected_doc,
            "{name} autosaves its snippet"
        );
        assert_active(&rt, 2, kind, expected_source);
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .expect("active block editor")
                .focused,
            "{name} returns focus to the active inline editor"
        );
        assert!(rendered_has_text(&rt, "正文"));
        match kind {
            strings::BLOCK_LIST | strings::BLOCK_TASK_LIST | strings::BLOCK_QUOTE => {
                assert!(
                    rendered_has_text(&rt, "列表项")
                        || rendered_has_text(&rt, "待办事项")
                        || rendered_has_text(&rt, "引用")
                );
            }
            strings::BLOCK_TABLE => {
                assert!(rendered_has_text(&rt, "名称"));
                assert!(rendered_has_text(&rt, "项目一"));
            }
            strings::BLOCK_MATH => {
                assert!(
                    rt.find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
                        .is_ok(),
                    "math block keeps its live preview surface"
                );
            }
            strings::BLOCK_CODE => {
                assert!(has_role_name(&rt, "figure", "Flowchart"));
                assert!(rendered_has_text(&rt, "开始"));
            }
            _ => {}
        }
    }

    // Upstream custom commands turn the active block into rendered custom blocks and close the
    // inline editor cleanly.
    let custom_cases = [
        (strings::PALETTE_TABS_NAME, strings::SNIPPET_TABS, "tabs"),
        (strings::PALETTE_FOLD_NAME, strings::SNIPPET_FOLD, "fold"),
        (strings::PALETTE_CODE_NAME, strings::SNIPPET_CODE, "code"),
    ];
    for (name, snippet, expected_block) in custom_cases {
        let (root, mut rt) =
            open_active("instant-slash-custom", "正文", 1, strings::BLOCK_PARAGRAPH);
        tap_button(&mut rt, strings::PALETTE_OPEN);
        advance(&mut rt, 0.4);
        rt.click_by_role("button", name);
        advance(&mut rt, 0.2);
        // Focus may move to the rendered custom block target; the inline editor closes.
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err(),
            "{name} custom block does not stay in the inline source editor"
        );
        advance(&mut rt, 0.8);
        assert_eq!(
            root.read_text("note.md"),
            format!("正文{snippet}"),
            "{name} autosaves the custom snippet"
        );
        match expected_block {
            "tabs" => {
                assert!(rt.find_by_role("tablist", strings::TABLIST).is_ok());
                assert!(rt.find_by_role("tab", "标签一").is_ok());
            }
            "fold" => {
                assert!(rt.find_by_role("button", "补充备注…").is_ok());
            }
            "code" => {
                assert!(
                    rt.find_by_role("code", &strings::code_block_label("rust", Some("demo.rs")))
                        .is_ok()
                );
            }
            _ => unreachable!(),
        }
        assert!(has_text(&rt.elements(), "正文"));
    }

    // Inserting a custom block before trailing text still creates the rendered custom block,
    // closes the inline editor and preserves the trailing text without retargeting it.
    for (name, snippet, expected_block) in custom_cases {
        let (root, mut rt) = open_active(
            "instant-slash-custom-middle",
            "前文后文",
            1,
            strings::BLOCK_PARAGRAPH,
        );
        move_caret_start(&mut rt);
        press_key(&mut rt, Key::Right);
        press_key(&mut rt, Key::Right);
        advance(&mut rt, 0.05);
        tap_button(&mut rt, strings::PALETTE_OPEN);
        advance(&mut rt, 0.4);
        rt.click_by_role("button", name);
        advance(&mut rt, 0.2);
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err(),
            "{name} custom block closes the inline editor even before trailing text"
        );
        assert!(rt.find_by_role("toolbar", strings::FORMAT_BAR).is_err());
        assert!(rt.find_by_role("button", strings::PALETTE_OPEN).is_err());
        advance(&mut rt, 0.8);
        assert_eq!(
            root.read_text("note.md"),
            format!("前文{snippet}后文"),
            "{name} preserves trailing text bytes"
        );
        assert!(rendered_has_text(&rt, "前文"));
        assert!(rendered_has_text(&rt, "后文"));
        match expected_block {
            "tabs" => {
                assert!(rt.find_by_role("tablist", strings::TABLIST).is_ok());
                assert!(rt.find_by_role("tab", "标签一").is_ok());
            }
            "fold" => {
                assert!(rt.find_by_role("button", "补充备注…").is_ok());
            }
            "code" => {
                assert!(
                    rt.find_by_role("code", &strings::code_block_label("rust", Some("demo.rs")))
                        .is_ok()
                );
            }
            _ => unreachable!(),
        }
    }
}

fn small_png() -> Vec<u8> {
    let (w, h) = (48u32, 32u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 255 / (w - 1)) as u8,
                (y * 255 / (h - 1)) as u8,
                96,
                255,
            ]);
        }
    }
    rune::image::encode_png_rgba8(w, h, &rgba).expect("encode small PNG fixture")
}

fn launch_with_picker(root: &Path, picker: impl ImagePicker + 'static) -> Runtime<State> {
    launch_state(State::new(root).with_image_picker(Box::new(picker)), false)
}

#[test]
fn slash_image_embed_inserts_into_empty_active_block_and_renders_as_new_image_block() {
    let root = TempRoot::new("instant-image");
    root.file("empty.md", "");
    let image_path = root.bytes_file("holiday]photo.png", &small_png());
    let mut rt = launch_with_picker(root.path(), FileImagePicker::new(&image_path));
    open_doc(&mut rt, "empty.md");
    assert!(
        rt.find_by_role("toolbar", strings::FORMAT_BAR).is_err(),
        "idle preview hides the format toolbar"
    );
    assert!(
        rt.find_by_role("button", strings::PALETTE_OPEN).is_err(),
        "idle preview hides the slash trigger"
    );
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_source(&rt), "");
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", strings::PALETTE_IMAGE_NAME);
    let elements = pump_until_elements(&mut rt, "embedded preview image", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(strings::BLOCK_EDITOR_LABEL)
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.starts_with("![holiday photo.png]("))
        })
    });
    let _ = elements;
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline editor remains")
            .focused
    );
    let source = block_source(&rt);
    let open = "![holiday photo.png](";
    assert!(source.starts_with(open));
    assert!(source.ends_with(')'));
    let data_url = &source[open.len()..source.len() - 1];
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    let bytes =
        amarkdown::images::decode_base64_data_url(data_url).expect("valid embedded JPEG data URL");
    assert!(bytes.len() <= amarkdown::images::MAX_IMAGE_BYTES);
    assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF]);
    assert_active(&rt, 1, strings::BLOCK_IMAGE, &source);
    assert!(
        rt.find_by_role("image", "holiday photo.png").is_ok(),
        "live preview renders the embedded image"
    );
    assert!(has_text(&rt.elements(), strings::SAVING));
    assert_eq!(root.read_text("empty.md"), "");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("empty.md"), source);
    assert!(has_text(&rt.elements(), strings::SAVED));
    // Closing the active block removes the editing tools while the rendered image stays.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(rt.find_by_role("toolbar", strings::FORMAT_BAR).is_err());
    assert!(rt.find_by_role("button", strings::PALETTE_OPEN).is_err());
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(1, strings::BLOCK_IMAGE)
        )
        .is_ok()
    );

    // Reading mode hides the active tools and editor while keeping the rendered image.
    click_block(&mut rt, 1, strings::BLOCK_IMAGE);
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("toolbar", strings::FORMAT_BAR).is_err());
    assert!(rt.find_by_role("button", strings::PALETTE_OPEN).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    assert!(rt.find_by_role("image", "holiday photo.png").is_ok());
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);

    // Cancelling the picker leaves the active block source, disk and autosave untouched.
    let cancel_root = TempRoot::new("instant-image-cancel");
    cancel_root.file("note.md", "原文");
    let mut cancel_rt = launch_with_picker(cancel_root.path(), FileImagePicker::unset());
    open_doc(&mut cancel_rt, "note.md");
    click_block(&mut cancel_rt, 1, strings::BLOCK_PARAGRAPH);
    tap_button(&mut cancel_rt, strings::PALETTE_OPEN);
    advance(&mut cancel_rt, 0.4);
    cancel_rt.click_by_role("button", strings::PALETTE_IMAGE_NAME);
    advance(&mut cancel_rt, 0.2);
    assert!(
        cancel_rt
            .find_by_role("dialog", strings::PALETTE_TITLE)
            .is_err()
    );
    assert_eq!(block_source(&cancel_rt), "原文");
    assert_eq!(cancel_root.read_text("note.md"), "原文");
    assert!(
        cancel_rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("active editor after cancelled picker")
            .focused
    );
    assert!(has_text(&cancel_rt.elements(), strings::SAVED));
    type_text(&mut cancel_rt, "续");
    assert_eq!(block_source(&cancel_rt), "原文续");
    advance(&mut cancel_rt, 0.8);
    assert_eq!(cancel_root.read_text("note.md"), "原文续");

    // A failing picker shows the non-blocking alert banner and leaves source/disk untouched.
    let fail_root = TempRoot::new("instant-image-fail");
    fail_root.file("note.md", "原文");
    let missing = fail_root.path().join("missing-photo.png");
    let mut fail_rt = launch_with_picker(fail_root.path(), FileImagePicker::new(&missing));
    open_doc(&mut fail_rt, "note.md");
    click_block(&mut fail_rt, 1, strings::BLOCK_PARAGRAPH);
    tap_button(&mut fail_rt, strings::PALETTE_OPEN);
    advance(&mut fail_rt, 0.4);
    fail_rt.click_by_role("button", strings::PALETTE_IMAGE_NAME);
    advance(&mut fail_rt, 0.2);
    assert!(
        fail_rt
            .find_by_role("alert", strings::IMAGE_ERROR_READ)
            .is_ok(),
        "failed picker shows a readable alert in preview"
    );
    assert_eq!(block_source(&fail_rt), "原文");
    assert_eq!(fail_root.read_text("note.md"), "原文");
    assert!(
        fail_rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("active editor after failed picker")
            .focused
    );
    type_text(&mut fail_rt, "续");
    assert_eq!(block_source(&fail_rt), "原文续");
    advance(&mut fail_rt, 0.8);
    assert_eq!(fail_root.read_text("note.md"), "原文续");
}

#[test]
fn slash_palette_keyboard_touch_scroll_geometry_and_a11y_in_instant_preview() {
    for (viewport, keyboard) in [((390.0, 844.0), 260.0), ((360.0, 640.0), 240.0)] {
        let root = TempRoot::new("instant-slash-geom");
        root.file("note.md", "正文内容。\n\n第二段。\n");
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_doc(&mut rt, "note.md");
        assert!(rt.find_by_role("toolbar", strings::FORMAT_BAR).is_err());
        assert!(rt.find_by_role("button", strings::PALETTE_OPEN).is_err());
        click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
        let visible = (viewport.0, viewport.1 - keyboard);

        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("inline format toolbar inside active card");
        assert_rect_inside_viewport(toolbar.rect, (viewport.0, viewport.1), "format toolbar");
        let card = rt
            .find_by_role("group", &active_label(1, strings::BLOCK_PARAGRAPH))
            .expect("active block card");
        assert!(
            card.rect[0] >= -0.5 && card.rect[0] + card.rect[2] <= viewport.0 + 0.5,
            "active card fits width at {viewport:?}: {:?}",
            card.rect
        );
        let editor = rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .unwrap();
        assert!(editor.focused);

        // Soft keyboard: the active editor and slash trigger stay above it and usable.
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.2);
        let editor = rt
            .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .unwrap();
        assert!(editor.focused);
        assert!(
            editor.rect[1] >= -0.5 && editor.rect[1] + editor.rect[3] <= visible.1 + 0.5,
            "inline editor visible above keyboard at {viewport:?}: {:?}",
            editor.rect
        );
        let slash = rt
            .find_by_role("button", strings::PALETTE_OPEN)
            .expect("preview slash button");
        assert_rect_inside_viewport(slash.rect, visible, "preview slash button above keyboard");
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar above keyboard");
        assert_rect_inside_viewport(toolbar.rect, visible, "format toolbar above keyboard");
        let done = rt
            .find_by_role("button", strings::BLOCK_DONE)
            .expect("block done button above keyboard");
        assert_rect_inside_viewport(done.rect, visible, "block done button above keyboard");
        let card = rt
            .find_by_role("group", &active_label(1, strings::BLOCK_PARAGRAPH))
            .expect("active card above keyboard");
        assert_rect_inside_viewport(card.rect, visible, "active card above keyboard");
        let controls = [
            ("toolbar", toolbar.rect),
            ("editor", editor.rect),
            ("done", done.rect),
            ("slash", slash.rect),
        ];
        for (index, (first_name, first)) in controls.iter().enumerate() {
            for (second_name, second) in &controls[index + 1..] {
                assert!(
                    !rects_overlap(*first, *second),
                    "{first_name} overlaps {second_name} at {viewport:?}: {first:?} vs {second:?}"
                );
            }
        }

        // Typing `/` opens the palette without inserting the slash.
        type_text(&mut rt, "/");
        advance(&mut rt, 0.2);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
        assert_eq!(block_source(&rt), "正文内容。", "slash never enters source");
        let dialog = rt.find_by_role("dialog", strings::PALETTE_TITLE).unwrap();
        assert_rect_inside_viewport(dialog.rect, visible, "palette above keyboard");
        assert!(has_role_name(
            &rt,
            "heading",
            strings::PALETTE_GROUP_UPSTREAM
        ));
        assert!(has_role_name(
            &rt,
            "heading",
            strings::PALETTE_GROUP_MARKDOWN
        ));
        for name in [
            strings::PALETTE_TABS_NAME,
            strings::PALETTE_FOLD_NAME,
            strings::PALETTE_CODE_NAME,
            strings::PALETTE_IMAGE_NAME,
            strings::PALETTE_UNORDERED_LIST_NAME,
            strings::PALETTE_ORDERED_LIST_NAME,
            strings::PALETTE_TASK_LIST_NAME,
            strings::PALETTE_QUOTE_NAME,
            strings::PALETTE_TABLE_NAME,
            strings::PALETTE_DIVIDER_NAME,
            strings::PALETTE_MATH_NAME,
            strings::PALETTE_MERMAID_NAME,
        ] {
            let item = rt
                .find_by_role("button", name)
                .unwrap_or_else(|err| panic!("palette command {name:?}: {err}"));
            assert!(item.focusable, "{name} is focusable");
        }
        assert_a11y_clean(
            &rt,
            &format!("instant-palette-{}-{}", viewport.0, viewport.1),
        );

        // Scroll the palette and activate a command with the keyboard Return.
        reveal_palette_command(&mut rt, visible, strings::PALETTE_TABLE_NAME);
        rt.focus_by_role("button", strings::PALETTE_TABLE_NAME);
        advance(&mut rt, 0.1);
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.2);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
        assert_active(
            &rt,
            2,
            strings::BLOCK_TABLE,
            "| 名称 | 说明 |\n| --- | --- |\n| 项目一 | 内容一 |\n| 项目二 | 内容二 |",
        );
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .expect("inline editor after palette command")
                .focused
        );
        advance(&mut rt, 0.8);
        let expected_doc = format!("正文内容。{}{}", strings::SNIPPET_TABLE, "\n\n第二段。\n");
        assert_eq!(root.read_text("note.md"), expected_doc);

        // Esc closes the palette a second time without changing the document.
        tap_button(&mut rt, strings::PALETTE_OPEN);
        advance(&mut rt, 0.4);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
        press_key(&mut rt, Key::Escape);
        advance(&mut rt, 0.2);
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
        assert_eq!(root.read_text("note.md"), expected_doc);
    }
}

#[test]
fn slash_insertion_at_active_selection_and_undo_redo_restore_source() {
    let (root, mut rt) = open_active(
        "instant-slash-selection",
        "abcd",
        1,
        strings::BLOCK_PARAGRAPH,
    );
    // Select "bc" (shift-left from end twice after collapsing at start? simpler: move to start then select two).
    move_caret_start(&mut rt);
    press_key(&mut rt, Key::Right);
    press_repeat(&mut rt, Key::Right, Mods::SHIFT, 2);
    advance(&mut rt, 0.05);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", strings::PALETTE_QUOTE_NAME);
    advance(&mut rt, 0.2);
    // The snippet starts with blank lines and ends with a newline; selection "bc" is replaced.
    let expected = "a\n\n> 引用\nd";
    assert_eq!(root.read_text("note.md"), "abcd");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), expected);
    assert!(rendered_has_containing(&rt, "引用"));
    // Undo in the active block restores the original source and single block.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.2);
    assert_eq!(block_source(&rt), "abcd");
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "abcd");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "abcd");
    // Redo restores the inserted structure again.
    press_key_mods(
        &mut rt,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt, 0.2);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), expected);
    assert!(rendered_has_containing(&rt, "引用"));
}

#[test]
fn instant_writing_failure_keeps_draft_blocks_back_navigation_and_retries() {
    let root = TempRoot::new("instant-writing-failure");
    root.file("note.md", "word\n");
    root.file("other.md", "other\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    select_all(&mut rt);

    // Failed autosave after a toolbar format keeps the draft and blocks back navigation.
    local.set_writable(false);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    advance(&mut rt, 0.8);
    assert_eq!(block_source(&rt), "**word**");
    assert_eq!(root.read_text("note.md"), "word\n");
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "**word**");

    // Restoring write access and retrying writes the formatted draft bytes.
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert_eq!(root.read_text("note.md"), "**word**\n");
    assert!(has_text(&rt.elements(), strings::SAVED));

    // A failed autosave after a slash command keeps the structural draft and still blocks back.
    focus_textbox(&mut rt, strings::BLOCK_EDITOR_LABEL);
    move_caret_end(&mut rt);
    local.set_writable(false);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", strings::PALETTE_QUOTE_NAME);
    advance(&mut rt, 0.2);
    let expected = "**word**\n\n> 引用\n\n";
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "**word**\n");
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert_eq!(root.read_text("note.md"), expected);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rendered_has_text(&rt, "引用"));
}

#[test]
fn structure_edit_failure_keeps_draft_blocks_back_navigation_and_retries() {
    let root = TempRoot::new("instant-structure-failure");
    root.file("note.md", "word\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    move_caret_start(&mut rt);
    local.set_writable(false);
    type_text(&mut rt, "> ");
    advance(&mut rt, 0.8);
    assert_active(&rt, 1, strings::BLOCK_QUOTE, "> word");
    assert_eq!(root.read_text("note.md"), "word\n");
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert_eq!(root.read_text("note.md"), "> word\n");
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rendered_has_text(&rt, "word"));
}

#[test]
fn long_document_structure_edit_keeps_active_editor_visible_and_other_blocks_rendered() {
    let root = TempRoot::new("instant-long-structure");
    let mut source = String::new();
    for index in 1..=20 {
        source.push_str(&format!("## 小节 {index}\n\n第 {index} 段正文内容。\n\n"));
    }
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");
    // Activate an early paragraph and add a block-level prefix; the block and caret stay in view.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    move_caret_start(&mut rt);
    type_text(&mut rt, "> ");
    advance(&mut rt, 0.2);
    assert_active(&rt, 2, strings::BLOCK_QUOTE, "> 第 1 段正文内容。");
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap();
    let main = rt.find_by_role("main", strings::PREVIEW_MAIN).unwrap();
    assert!(
        editor.rect[1] >= main.rect[1] - 0.5
            && editor.rect[1] + editor.rect[3] <= main.rect[1] + main.rect[3] + 0.5
            && editor.rect[0] >= -0.5
            && editor.rect[0] + editor.rect[2] <= WINDOW.0 + 0.5,
        "active editor stays inside the visible viewport: editor={:?} main={:?}",
        editor.rect,
        main.rect
    );
    assert!(has_text(&rt.elements(), "小节 20"));
    assert!(has_text(&rt.elements(), "第 20 段正文内容。"));
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(1, strings::BLOCK_HEADING)
        )
        .is_ok()
    );
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(40, strings::BLOCK_PARAGRAPH)
        )
        .is_ok()
    );
    assert_a11y_clean(&rt, "instant-long-structure");
    // Split the active paragraph at the caret with blank lines; the second paragraph stays active.
    move_caret_end(&mut rt);
    press_key(&mut rt, Key::Enter);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.15);
    type_text(&mut rt, "新增段");
    advance(&mut rt, 0.2);
    assert!(has_text(&rt.elements(), "新增段"));
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap();
    assert!(editor.focused);
    assert!(editor.rect[1] >= -0.5 && editor.rect[1] + editor.rect[3] <= WINDOW.1 + 0.5);
    advance(&mut rt, 0.8);
    let disk = root.read_text("long.md");
    assert!(disk.contains("> 第 1 段正文内容。\n\n新增段"));
}

#[test]
fn smart_structure_keys_stay_literal_inside_fenced_and_indented_code() {
    let (root, mut rt) = open_active(
        "instant-code-body-enter",
        "```text\n- item\n",
        1,
        strings::BLOCK_CODE,
    );
    move_caret_end(&mut rt);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert_eq!(
        block_source(&rt),
        "```text\n- item\n",
        "Enter inside a fenced code body inserts a plain newline, not a list marker"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "```text\n- item\n\n");

    let (root_hash, mut rt_hash) = open_active(
        "instant-code-body-backspace",
        "```\n# ",
        1,
        strings::BLOCK_CODE,
    );
    move_caret_end(&mut rt_hash);
    press_key(&mut rt_hash, Key::Backspace);
    advance(&mut rt_hash, 0.1);
    assert_eq!(
        block_source(&rt_hash),
        "```\n#",
        "Backspace inside a fenced code body deletes one character"
    );
    advance(&mut rt_hash, 0.8);
    assert_eq!(root_hash.read_text("note.md"), "```\n#");

    let (root_indented, mut rt_indented) = open_active(
        "instant-indented-enter",
        "    - item",
        1,
        strings::BLOCK_CODE,
    );
    move_caret_end(&mut rt_indented);
    press_key(&mut rt_indented, Key::Enter);
    advance(&mut rt_indented, 0.1);
    assert_eq!(
        block_source(&rt_indented),
        "    - item\n",
        "Enter inside indented code inserts a plain newline"
    );
    advance(&mut rt_indented, 0.8);
    assert_eq!(root_indented.read_text("note.md"), "    - item\n");

    let (root_indented_hash, mut rt_indented_hash) = open_active(
        "instant-indented-backspace",
        "    # ",
        1,
        strings::BLOCK_CODE,
    );
    move_caret_end(&mut rt_indented_hash);
    press_key(&mut rt_indented_hash, Key::Backspace);
    advance(&mut rt_indented_hash, 0.1);
    assert_eq!(
        block_source(&rt_indented_hash),
        "    #",
        "Backspace inside indented code deletes one character"
    );
    advance(&mut rt_indented_hash, 0.8);
    assert_eq!(root_indented_hash.read_text("note.md"), "    #");
}

#[test]
fn empty_list_item_enter_exits_to_a_new_paragraph_for_unordered_ordered_and_task() {
    for (tag, initial, kind, continued, before_new) in [
        (
            "instant-exit-unordered",
            "- 甲",
            strings::BLOCK_LIST,
            "- 甲\n- ",
            "- 甲\n",
        ),
        (
            "instant-exit-ordered",
            "1. 甲",
            strings::BLOCK_LIST,
            "1. 甲\n2. ",
            "1. 甲\n",
        ),
        (
            "instant-exit-task",
            "- [ ] 待办",
            strings::BLOCK_TASK_LIST,
            "- [ ] 待办\n- [ ] ",
            "- [ ] 待办\n",
        ),
        (
            "instant-exit-star-task",
            "* [x] 待办",
            strings::BLOCK_TASK_LIST,
            "* [x] 待办\n* [ ] ",
            "* [x] 待办\n",
        ),
        (
            "instant-exit-ordered-task",
            "1. [ ] 待办",
            strings::BLOCK_TASK_LIST,
            "1. [ ] 待办\n2. [ ] ",
            "1. [ ] 待办\n",
        ),
    ] {
        let (root, mut rt) = open_active(tag, initial, 1, kind);
        move_caret_end(&mut rt);
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.1);
        assert_eq!(
            block_source(&rt),
            continued,
            "{tag} continues its list marker"
        );
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.1);
        assert_eq!(
            block_source(&rt),
            format!("{before_new}\n"),
            "{tag} exits the empty item into a blank line"
        );
        type_text(&mut rt, "新段");
        advance(&mut rt, 0.15);
        assert_active(&rt, 2, strings::BLOCK_PARAGRAPH, "新段");
        assert!(rendered_has_text(&rt, "新段"));
        assert!(
            rt.find_by_role("article", &strings::edit_block_label(1, kind))
                .is_ok(),
            "{tag} renders the original list as an inactive block"
        );
        advance(&mut rt, 0.8);
        assert_eq!(
            root.read_text("note.md"),
            format!("{before_new}\n新段"),
            "{tag} types a new paragraph outside the list"
        );
    }

    // A task checkbox without its required trailing space is not a removable full prefix.
    let (root_trunc, mut rt_trunc) = open_active(
        "instant-task-partial-backspace",
        "- [ ]",
        1,
        strings::BLOCK_TASK_LIST,
    );
    move_caret_end(&mut rt_trunc);
    press_key(&mut rt_trunc, Key::Backspace);
    advance(&mut rt_trunc, 0.1);
    assert_eq!(
        block_source(&rt_trunc),
        "- [ ",
        "Backspace deletes one character instead of stripping a partial task prefix"
    );
    advance(&mut rt_trunc, 0.8);
    assert_eq!(root_trunc.read_text("note.md"), "- [ ");
}

#[test]
fn crlf_structure_edits_preserve_crlf_line_endings() {
    let root = TempRoot::new("instant-crlf-structure");
    root.file("note.md", "- 甲\r\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_LIST);
    move_caret_end(&mut rt);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert_eq!(block_source(&rt), "- 甲\r\n- ");
    type_text(&mut rt, "乙");
    advance(&mut rt, 0.1);
    assert_eq!(block_source(&rt), "- 甲\r\n- 乙");
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert_eq!(block_source(&rt), "- 甲\r\n- 乙\r\n- ");
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert_eq!(block_source(&rt), "- 甲\r\n- 乙\r\n\r\n");
    type_text(&mut rt, "新段");
    advance(&mut rt, 0.15);
    assert_active(&rt, 2, strings::BLOCK_PARAGRAPH, "新段");
    advance(&mut rt, 0.8);
    let disk = root.read_text("note.md");
    assert_eq!(disk, "- 甲\r\n- 乙\r\n\r\n新段\r\n");
    assert!(
        !disk.replace("\r\n", "").contains('\n'),
        "structure edits never insert a bare LF into a CRLF document"
    );

    // Ordinary paragraph structure Enters also keep CRLF.
    let para_root = TempRoot::new("instant-crlf-paragraph");
    para_root.file("note.md", "甲乙\r\n");
    let mut para_rt = launch_in(para_root.path());
    open_doc(&mut para_rt, "note.md");
    click_block(&mut para_rt, 1, strings::BLOCK_PARAGRAPH);
    move_caret_end(&mut para_rt);
    press_key(&mut para_rt, Key::Enter);
    press_key(&mut para_rt, Key::Enter);
    advance(&mut para_rt, 0.1);
    type_text(&mut para_rt, "新段");
    advance(&mut para_rt, 0.15);
    assert_active(&para_rt, 2, strings::BLOCK_PARAGRAPH, "新段");
    advance(&mut para_rt, 0.8);
    let para_disk = para_root.read_text("note.md");
    assert_eq!(para_disk, "甲乙\r\n\r\n新段\r\n");
    assert!(!para_disk.replace("\r\n", "").contains('\n'));
}

#[test]
fn crlf_bom_multi_line_format_and_slash_undo_redo_preserve_exact_bytes() {
    // Ticket 01 regression (red -> green): before the fix, the leading UTF-8 BOM was included in
    // the editable block source (`block_source` was "\u{feff}第一行\r\n第二行" instead of
    // "第一行\r\n第二行"), so formatting/slash edits moved or replaced the BOM. After excluding the
    // document-leading BOM from editable blocks, BOM stays first, every inserted newline in a
    // CRLF document keeps CRLF, and undo/redo restore exact bytes.
    let original = "\u{feff}第一行\r\n第二行\r\n\r\n尾段\r\n";
    let root = TempRoot::new("instant-crlf-bom-format");
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        block_source(&rt),
        "第一行\r\n第二行",
        "leading BOM stays outside the editable block source"
    );
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_QUOTE);
    advance(&mut rt, 0.1);
    let quoted = "\u{feff}> 第一行\r\n> 第二行\r\n\r\n尾段\r\n";
    assert_active(&rt, 1, strings::BLOCK_QUOTE, "> 第一行\r\n> 第二行");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), quoted);
    assert!(!root.read_text("note.md").replace("\r\n", "").contains('\n'));
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_active(&rt, 1, strings::BLOCK_PARAGRAPH, "第一行\r\n第二行");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), original);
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
    assert_active(&rt, 1, strings::BLOCK_QUOTE, "> 第一行\r\n> 第二行");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), quoted);

    // Multi-line slash snippet at the very start of a CRLF+BOM document: BOM stays first and
    // every inserted line uses CRLF; undo/redo restore exact source bytes.
    let slash_original = "\u{feff}正文\r\n\r\n尾段\r\n";
    let root_slash = TempRoot::new("instant-crlf-bom-slash");
    root_slash.file("note.md", slash_original);
    let mut rt_slash = launch_in(root_slash.path());
    open_doc(&mut rt_slash, "note.md");
    click_block(&mut rt_slash, 1, strings::BLOCK_PARAGRAPH);
    move_caret_start(&mut rt_slash);
    tap_button(&mut rt_slash, strings::PALETTE_OPEN);
    advance(&mut rt_slash, 0.4);
    reveal_palette_command(&mut rt_slash, WINDOW, strings::PALETTE_TABLE_NAME);
    rt_slash.click_by_role("button", strings::PALETTE_TABLE_NAME);
    advance(&mut rt_slash, 0.15);
    let snippet_crlf = strings::SNIPPET_TABLE.replace('\n', "\r\n");
    let expected = format!("\u{feff}{snippet_crlf}正文\r\n\r\n尾段\r\n");
    advance(&mut rt_slash, 0.8);
    assert_eq!(
        root_slash.read_text("note.md"),
        expected,
        "slash snippet keeps BOM first and uses CRLF inside multi-line template"
    );
    assert!(
        !root_slash
            .read_text("note.md")
            .replace("\r\n", "")
            .contains('\n'),
        "no bare LF introduced by slash snippet"
    );
    rt_slash.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt_slash, 0.1);
    press_key_mods(&mut rt_slash, Key::Command('z'), Mods::CMD);
    advance(&mut rt_slash, 0.8);
    assert_eq!(
        root_slash.read_text("note.md"),
        slash_original,
        "undo restores exact BOM/CRLF bytes"
    );
    press_key_mods(
        &mut rt_slash,
        Key::Command('z'),
        Mods {
            cmd: true,
            shift: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt_slash, 0.8);
    assert_eq!(
        root_slash.read_text("note.md"),
        expected,
        "redo restores exact inserted bytes"
    );
}

#[test]
fn preview_format_and_slash_actions_finish_pending_ime_composition_first() {
    let (root_format, mut rt_format) =
        open_active("instant-ime-format", "word", 1, strings::BLOCK_PARAGRAPH);
    move_caret_end(&mut rt_format);
    rt_format.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt_format.frame(0.0);
    advance(&mut rt_format, 0.05);
    assert_eq!(root_format.read_text("note.md"), "word");
    tap_format(&mut rt_format, WINDOW, strings::FORMAT_HEADING);
    advance(&mut rt_format, 0.1);
    assert_active(&rt_format, 1, strings::BLOCK_HEADING, "## word日本語");
    assert!(rendered_has_text(&rt_format, "word日本語"));
    advance(&mut rt_format, 0.8);
    assert_eq!(root_format.read_text("note.md"), "## word日本語");

    let (root_slash, mut rt_slash) =
        open_active("instant-ime-slash", "word", 1, strings::BLOCK_PARAGRAPH);
    move_caret_end(&mut rt_slash);
    rt_slash.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt_slash.frame(0.0);
    advance(&mut rt_slash, 0.05);
    assert_eq!(root_slash.read_text("note.md"), "word");
    tap_button(&mut rt_slash, strings::PALETTE_OPEN);
    advance(&mut rt_slash, 0.4);
    rt_slash.click_by_role("button", strings::PALETTE_QUOTE_NAME);
    advance(&mut rt_slash, 0.2);
    assert_active(&rt_slash, 2, strings::BLOCK_QUOTE, "> 引用");
    assert!(rendered_has_text(&rt_slash, "引用"));
    advance(&mut rt_slash, 0.8);
    assert_eq!(root_slash.read_text("note.md"), "word日本語\n\n> 引用\n");
}

#[test]
fn clipboard_image_paste_embeds_into_active_preview_block_and_autosaves() {
    let root = TempRoot::new("instant-preview-paste");
    root.file("note.md", "甲乙");
    let mut rt = launch_in(root.path());
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    let clip = rune::ClipboardImage::from_png(small_png()).expect("valid PNG clipboard image");
    board.set_content(rune::ClipboardContent::new("").with_image(clip));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    let _ = pump_until_elements(&mut rt, "pasted preview image", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(strings::BLOCK_EDITOR_LABEL)
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("![图片]("))
        })
    });
    let source = block_source(&rt);
    let open = "甲乙![图片](";
    assert!(
        source.starts_with(open) && source.ends_with(')'),
        "clipboard image inserted at the active block caret: {source:?}"
    );
    let data_url = &source[open.len()..source.len() - 1];
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    let encoded =
        amarkdown::images::decode_base64_data_url(data_url).expect("valid embedded JPEG data URL");
    assert_eq!(&encoded[..3], &[0xFF, 0xD8, 0xFF]);
    assert!(rt.find_by_role("image", strings::IMAGE_ALT_DEFAULT).is_ok());
    assert!(has_text(&rt.elements(), strings::SAVING));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), source);
    assert!(has_text(&rt.elements(), strings::SAVED));
}

#[test]
fn corrupt_clipboard_image_paste_in_active_preview_block_shows_error_and_changes_nothing() {
    let root = TempRoot::new("instant-preview-corrupt-paste");
    root.file("note.md", "甲乙");
    let mut rt = launch_in(root.path());
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    // Structurally valid PNG signature + IHDR dimensions (accepted by Rune's clipboard image
    // type) followed by truncated/corrupt body bytes that the image decoder must reject.
    let mut corrupt_png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    corrupt_png.extend_from_slice(&2u32.to_be_bytes());
    corrupt_png.extend_from_slice(&2u32.to_be_bytes());
    corrupt_png.extend_from_slice(&[0, 0, 0, 0]);
    let corrupt =
        rune::ClipboardImage::from_png(corrupt_png).expect("corrupt PNG header reaches decoder");
    board.set_content(rune::ClipboardContent::new("忽略文本").with_image(corrupt));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    let elements = pump_until_elements(&mut rt, "corrupt pasted preview image error", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "alert"
                && element.accessible_name.as_deref() == Some(strings::IMAGE_ERROR_INVALID)
        })
    });
    assert!(
        has_text(&elements, strings::IMAGE_ERROR_INVALID),
        "readable error copy is visible in the preview"
    );
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::IMAGE_ERROR_INVALID),
        "error is exposed to accessibility services"
    );
    assert_eq!(
        block_source(&rt),
        "甲乙",
        "active block source is unchanged"
    );
    assert!(
        rt.find_by_role("image", strings::IMAGE_ALT_DEFAULT)
            .is_err()
    );
    assert_eq!(
        root.read_text("note.md"),
        "甲乙",
        "disk bytes are unchanged"
    );
    assert!(
        rt.find_by_role("group", &active_label(1, strings::BLOCK_PARAGRAPH))
            .is_ok(),
        "active block stays open"
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("active block editor")
            .focused,
        "active editor keeps focus after the failed paste"
    );
    assert!(!has_text(&rt.elements(), strings::SAVING));
    advance(&mut rt, 1.0);
    assert_eq!(root.read_text("note.md"), "甲乙", "no extra autosave write");
    assert_eq!(block_source(&rt), "甲乙");
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(!has_text(&rt.elements(), strings::SAVING));
    // Subsequent editing remains normal.
    type_text(&mut rt, "续");
    advance(&mut rt, 0.1);
    assert_eq!(block_source(&rt), "甲乙续");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "甲乙续");

    // A failed paste also preserves an existing unsaved draft and its pending autosave.
    let root_draft = TempRoot::new("instant-preview-corrupt-paste-draft");
    root_draft.file("note.md", "甲乙");
    let mut rt_draft = launch_in(root_draft.path());
    let board_draft = rune::clipboard::memory();
    rt_draft.use_clipboard(&board_draft);
    open_doc(&mut rt_draft, "note.md");
    click_block(&mut rt_draft, 1, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt_draft, "丙");
    advance(&mut rt_draft, 0.05);
    assert_eq!(block_source(&rt_draft), "甲乙丙");
    assert_eq!(root_draft.read_text("note.md"), "甲乙");
    let mut corrupt_png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    corrupt_png.extend_from_slice(&2u32.to_be_bytes());
    corrupt_png.extend_from_slice(&2u32.to_be_bytes());
    corrupt_png.extend_from_slice(&[0, 0, 0, 0]);
    let corrupt =
        rune::ClipboardImage::from_png(corrupt_png).expect("corrupt PNG header reaches decoder");
    board_draft.set_content(rune::ClipboardContent::new("").with_image(corrupt));
    rt_draft.update(|_, tx| tx.request_paste());
    rt_draft.frame(0.0);
    let _ = pump_until_elements(
        &mut rt_draft,
        "corrupt paste error over draft",
        |elements| {
            elements.iter().any(|element| {
                !element.exiting
                    && element.role == "alert"
                    && element.accessible_name.as_deref() == Some(strings::IMAGE_ERROR_INVALID)
            })
        },
    );
    assert_eq!(
        block_source(&rt_draft),
        "甲乙丙",
        "draft survives failed paste"
    );
    assert_eq!(root_draft.read_text("note.md"), "甲乙");
    advance(&mut rt_draft, 1.0);
    assert_eq!(
        root_draft.read_text("note.md"),
        "甲乙丙",
        "the pre-existing draft still autosaves normally"
    );
}
