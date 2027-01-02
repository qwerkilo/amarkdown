//! Ticket 10 acceptance tests: the default block-level instant preview editor through the single
//! headless Rune app seam. Assertions use only observable roles, accessible names, visible text,
//! geometry, focus, keyboard/IME, clipboard and real disk bytes.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::settings::{FontSize, KEY_WRAP_CODE, MemorySettings, SettingsStore};
use amarkdown::strings;
use amarkdown::theme::{STUDY_LIGHT_ID, StudyTheme, ThemeCategory, builtin_presets};
use rune::{ElementInfo, Key, Mods};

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

fn text_color_of(rt: &rune::Runtime<amarkdown::State>, text: &str) -> rune::Color {
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.text.as_deref() == Some(text)
                && element.text_color.is_some()
        })
        .and_then(|element| element.text_color)
        .unwrap_or_else(|| panic!("text {text:?} with a resolved text color"))
}

fn click_block(rt: &mut rune::Runtime<amarkdown::State>, ordinal: usize, kind: &str) {
    let label = article_label(ordinal, kind);
    rt.click_by_role("article", &label);
    advance(rt, 0.15);
}

#[derive(Debug, PartialEq, Eq)]
struct ElementSig {
    path: String,
    role: &'static str,
    name: Option<String>,
    text: Option<String>,
    relative_rect: [u32; 4],
    clips: bool,
    scroll_axes: [bool; 2],
}

fn belongs_to(elements: &[ElementInfo], mut index: usize, root: usize) -> bool {
    loop {
        if index == root {
            return true;
        }
        match elements[index].parent {
            Some(parent) => index = parent,
            None => return false,
        }
    }
}

fn element_subtree_signature(elements: &[ElementInfo], root_idx: usize) -> Vec<ElementSig> {
    let root_y = elements[root_idx].rect[1];
    let mut out = Vec::new();
    for (index, element) in elements.iter().enumerate() {
        if element.exiting || !belongs_to(elements, index, root_idx) {
            continue;
        }
        let rect = element.rect;
        out.push(ElementSig {
            path: element.path.clone(),
            role: element.role,
            name: element.accessible_name.clone(),
            text: element.text.clone(),
            relative_rect: [
                rect[0].to_bits(),
                (rect[1] - root_y).to_bits(),
                rect[2].to_bits(),
                rect[3].to_bits(),
            ],
            clips: element.clips,
            scroll_axes: element.scroll_axes,
        });
    }
    out
}

fn inactive_article_snapshots(
    rt: &rune::Runtime<amarkdown::State>,
) -> Vec<(String, [f32; 4], Vec<ElementSig>)> {
    let elements = rt.elements();
    elements
        .iter()
        .enumerate()
        .filter(|(_, element)| !element.exiting && element.role == "article")
        .map(|(index, element)| {
            (
                element.accessible_name.clone().unwrap_or_default(),
                element.rect,
                element_subtree_signature(&elements, index),
            )
        })
        .collect()
}

fn article_layout_ids(
    rt: &rune::Runtime<amarkdown::State>,
    snapshots: &[(String, [f32; 4], Vec<ElementSig>)],
) -> Vec<(u64, Option<u64>)> {
    let mut nodes = Vec::new();
    rt.visit_layout(|node| {
        if node.role == "article" {
            nodes.push((node.id, node.parent_id, node.rect));
        }
    });
    snapshots
        .iter()
        .map(|(label, rect, _)| {
            let matches: Vec<_> = nodes
                .iter()
                .filter(|(_, _, node_rect)| node_rect == rect)
                .collect();
            assert_eq!(
                matches.len(),
                1,
                "unique retained layout node for article {label:?} at {rect:?}"
            );
            (matches[0].0, matches[0].1)
        })
        .collect()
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
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .unwrap_or_else(|err| panic!("inline block source editor: {err}"));
    assert!(editor.focused, "inline block source editor holds focus");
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
        strings::THEME,
        strings::SHARE,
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
    }

    // Keyboard Tab visits the pinned top bar, the preview meta save action, then every block.
    for expected in [
        strings::BACK,
        strings::SOURCE,
        strings::READING,
        strings::FIND,
        strings::OUTLINE,
        strings::THEME,
        strings::SHARE,
        strings::SAVE,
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
    for (ordinal, kind) in expected {
        press_key(&mut rt, Key::Tab);
        advance(&mut rt, 0.05);
        let focused = rt
            .elements()
            .into_iter()
            .find(|element| element.focused)
            .expect("focused element after Tab");
        assert_eq!(
            focused.accessible_name.as_deref(),
            Some(article_label(ordinal, kind).as_str()),
            "block Tab order reaches block {ordinal}"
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

    // 完成 closes the inline editor, restores the rendered paragraph and returns focus to it.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    let restored = rt
        .find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
        .expect("restored rendered paragraph");
    assert!(
        restored.focused,
        "完成 returns keyboard focus to the restored article"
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
fn active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing() {
    // Ticket 01 regression: active-block inline text + IME preedit must be committed into the
    // clipboard/share snapshot without closing the active block or losing the draft/focus.
    let root = TempRoot::new("instant-pending-copy");
    root.file("note.md", "# 标题\n\n原段落。\n\n尾段\n");
    let state = amarkdown::State::new(root.path()).with_sharer(FakeSharer::ok());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.05);
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    advance(&mut rt, 0.05);
    assert_eq!(root.read_text("note.md"), "# 标题\n\n原段落。\n\n尾段\n");

    rt.click_by_role("button", strings::SHARE);
    advance(&mut rt, 0.2);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok(),
        "share sheet opens over the active block"
    );
    rt.click_by_role("button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.1);
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some("# 标题\n\n原段落。甲日本語\n\n尾段\n"),
        "copy includes typed text and pending IME composition"
    );
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert_active_block_present(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "原段落。甲日本語");
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("share trigger")
            .focused,
        "closing the sheet keeps a valid focus target"
    );
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n原段落。\n\n尾段\n",
        "copy does not force an immediate disk write"
    );
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n原段落。甲日本語\n\n尾段\n",
        "the committed draft still autosaves"
    );
    // Place the caret mid-block before a second copy; insertion must still land at that caret.
    rt.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt, 0.1);
    for _ in 0..3 {
        press_key(&mut rt, Key::Left);
    }
    rt.click_by_role("button", strings::SHARE);
    advance(&mut rt, 0.2);
    rt.click_by_role("button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.1);
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some("# 标题\n\n原段落。甲日本語\n\n尾段\n")
    );
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert_active_block_present(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "原段落。甲日本語");
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("share trigger")
            .focused,
        "closing the sheet keeps a valid focus target"
    );
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n原段落。甲日本語\n\n尾段\n",
        "copy does not write disk"
    );
    rt.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt, 0.1);
    type_text(&mut rt, "续");
    advance(&mut rt, 0.1);
    assert_eq!(
        block_textbox_text(&rt),
        "原段落。甲续日本語",
        "copy preserves the active block caret insertion position"
    );
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n原段落。甲续日本語\n\n尾段\n"
    );

    // Same guarantee for Share Markdown through the injected platform share seam.
    let root_share = TempRoot::new("instant-pending-share");
    root_share.file("分享.md", "原段落。");
    let sharer = FakeSharer::ok();
    let state = amarkdown::State::new(root_share.path()).with_sharer(sharer.clone());
    let mut rt_share = launch_state(state, false);
    open_doc(&mut rt_share, "分享.md");
    click_block(&mut rt_share, 1, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt_share, "乙");
    advance(&mut rt_share, 0.05);
    rt_share.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt_share.frame(0.0);
    advance(&mut rt_share, 0.05);
    rt_share.click_by_role("button", strings::SHARE);
    advance(&mut rt_share, 0.2);
    rt_share.click_by_role("button", strings::SHARE_MARKDOWN);
    advance(&mut rt_share, 0.1);
    let calls = sharer.calls();
    assert_eq!(calls.len(), 1, "one share hand-off");
    assert_eq!(calls[0].0, "分享.md");
    assert_eq!(
        calls[0].1, "原段落。乙日本語",
        "share receives typed text and pending IME composition"
    );
    assert!(
        rt_share
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert_active_block_present(&rt_share, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt_share), "原段落。乙日本語");
    assert!(
        rt_share
            .find_by_role("button", strings::SHARE)
            .expect("share trigger")
            .focused,
        "closing the share sheet keeps a valid focus target"
    );
    assert_eq!(root_share.read_text("分享.md"), "原段落。");
    advance(&mut rt_share, 0.8);
    assert_eq!(root_share.read_text("分享.md"), "原段落。乙日本語");
    // Select the trailing character before a second share; selection boundaries must survive.
    rt_share.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt_share, 0.1);
    press_key_mods(
        &mut rt_share,
        Key::Left,
        Mods {
            shift: true,
            ..Mods::NONE
        },
    );
    rt_share.click_by_role("button", strings::SHARE);
    advance(&mut rt_share, 0.2);
    rt_share.click_by_role("button", strings::SHARE_MARKDOWN);
    advance(&mut rt_share, 0.1);
    let calls = sharer.calls();
    assert_eq!(calls.len(), 2, "second share hand-off");
    assert_eq!(calls[1].0, "分享.md");
    assert_eq!(
        calls[1].1, "原段落。乙日本語",
        "share receives the full source including the selected character"
    );
    assert!(
        rt_share
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert_active_block_present(&rt_share, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt_share), "原段落。乙日本語");
    assert!(
        rt_share
            .find_by_role("button", strings::SHARE)
            .expect("share trigger")
            .focused,
        "closing the share sheet keeps a valid focus target"
    );
    assert_eq!(
        root_share.read_text("分享.md"),
        "原段落。乙日本語",
        "share does not write disk"
    );
    rt_share.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt_share, 0.1);
    type_text(&mut rt_share, "续");
    advance(&mut rt_share, 0.1);
    assert_eq!(
        block_textbox_text(&rt_share),
        "原段落。乙日本续",
        "share preserves the active block selection boundaries"
    );
    advance(&mut rt_share, 0.8);
    assert_eq!(root_share.read_text("分享.md"), "原段落。乙日本续");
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
    // Ctrl+Y also redoes through the shared history.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "段落。");
    press_key_mods(
        &mut rt,
        Key::Command('y'),
        Mods {
            cmd: true,
            ctrl: true,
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
fn inline_undo_after_earlier_block_edit_keeps_later_active_block() {
    let root = TempRoot::new("instant-undo-offset");
    root.file("note.md", "# 标题\n\nA\n\n尾段。\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "A甲");

    // Edit an earlier block in Source: insert six ASCII bytes inside the heading.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    press_key(&mut rt, Key::Left);
    press_key(&mut rt, Key::Right);
    press_key(&mut rt, Key::Right);
    type_text(&mut rt, "ABCDEF");
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), "# ABCDEF标题\n\nA甲\n\n尾段。\n");

    // Return to preview and re-open the later block as active.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "A甲");

    // Undo removes the earlier heading edit (latest shared step), shrinking bytes before block 2;
    // the active editor must stay on block 2 rather than jumping to the following block.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "A甲");
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "# 标题\n\nA甲\n\n尾段。\n");

    // Ctrl+Y redoes the earlier heading edit and still keeps block 2 active.
    press_key_mods(
        &mut rt,
        Key::Command('y'),
        Mods {
            cmd: true,
            ctrl: true,
            ..Mods::NONE
        },
    );
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "A甲");
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "# ABCDEF标题\n\nA甲\n\n尾段。\n");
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

    // Switching to another note is likewise blocked and keeps the in-memory draft.
    rt.update(|s, _| assert!(!s.open_note("other.md")));
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_eq!(block_textbox_text(&rt), "不可丢失。一二");
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    assert_eq!(root.bytes("note.md"), first_edit.as_bytes());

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
fn permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers() {
    let root = TempRoot::new("instant-revoked-pending-autosave");
    let original = "# 原文\n\n草稿不能丢。\n";
    root.file("note.md", original);
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);

    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "未保存");
    let edited = "# 原文\n\n草稿不能丢。未保存\n";
    assert_eq!(block_textbox_text(&rt), "草稿不能丢。未保存");
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    // Revoke authorization after typing but before the 600 ms autosave debounce fires.
    control.set_state(FolderState::Revoked);
    advance(&mut rt, 0.8);
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::REVOKED_TITLE),
        "revoked folder gate takes over after the failed instant autosave"
    );
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "failed PermissionLost save from the active block must not touch disk"
    );
    assert!(
        rt.find_by_role("navigation", strings::DOC_NAV).is_err(),
        "the revoked gate replaces the instant preview screen"
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "the active inline block editor is not shown over the revoked gate"
    );

    // Restoring authorization re-enters the library with the dirty draft preserved, 保存失败
    // visible and retry available; losing focus while still revoked cannot flush and clear it.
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
        "failed inline draft retry stays available after reauthorization"
    );
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    tap_button(&mut rt, strings::RETRY_SAVE);
    pump(&mut rt);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    let elements = rt.elements();
    assert!(
        !has_text(&elements, strings::SAVED),
        "library homepage does not show normal autosave status"
    );
    assert!(!has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());

    // The saved draft is the document content when the note is opened again.
    open_doc(&mut rt, "note.md");
    assert!(has_text_containing(&rt.elements(), "草稿不能丢。未保存"));
}

fn delete_library_note(rt: &mut rune::Runtime<State>, name: &str) {
    tap_button(rt, &strings::action_label(name));
    tap_button(rt, strings::MENU_DELETE);
    tap_button(rt, strings::DELETE);
    pump(rt);
}

fn assert_clean_instant_preview_after_delete(
    rt: &mut rune::Runtime<State>,
    old_text: &str,
    new_text: &str,
    source: &str,
) {
    let elements = rt.elements();
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "another note must not inherit an old active inline block editor"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "another note opens in instant preview, not the old Source editor"
    );
    assert!(
        rt.find_by_role("group", &active_label(2, strings::BLOCK_PARAGRAPH))
            .is_err(),
        "another note exposes no inherited active block card"
    );
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok()
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
    );
    assert!(has_text_containing(&elements, new_text));
    assert!(!has_text_containing(&elements, old_text));
    let custom_button = rt
        .find_by_role("button", &strings::custom_source_label(1, strings::TABLIST))
        .expect("custom block source button on the new note");
    assert!(
        !custom_button.focused,
        "another note does not inherit old custom-source focus or return state"
    );

    // Entering Source from the clean preview starts with no inherited selection.
    tap_button(rt, strings::SOURCE);
    advance(rt, 0.2);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor for the new note");
    assert_eq!(editor.text.as_deref(), Some(source));
    let selection = editor_selection_range(&editor);
    assert!(
        selection.is_empty(),
        "another note starts Source with a collapsed caret, not the old selection: {selection:?}"
    );
}

#[test]
fn deleting_current_note_after_inline_edit_opens_clean_instant_preview() {
    let root = TempRoot::new("instant-delete-after-inline");
    root.file(
        "甲.md",
        "# 甲标题\n\n甲旧段落。\n\n<!-- tabs -->\n# | 甲标签\n甲标签内容\n<!-- /tabs -->\n\n甲尾段。\n",
    );
    root.file(
        "乙.md",
        "# 乙标题\n\n乙新段落。\n\n<!-- tabs -->\n# | 乙标签\n乙标签内容\n<!-- /tabs -->\n",
    );
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "甲.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    advance(&mut rt, 0.05);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "甲旧段落。草稿");

    // Back to library commits and saves the inline draft before deleting the current note.
    tap_button(&mut rt, strings::BACK);
    assert_eq!(
        root.read_text("甲.md"),
        "# 甲标题\n\n甲旧段落。草稿\n\n<!-- tabs -->\n# | 甲标签\n甲标签内容\n<!-- /tabs -->\n\n甲尾段。\n"
    );
    delete_library_note(&mut rt, "甲.md");
    assert!(!root.path().join("甲.md").exists());

    open_doc(&mut rt, "乙.md");
    assert_eq!(
        root.read_text("乙.md"),
        "# 乙标题\n\n乙新段落。\n\n<!-- tabs -->\n# | 乙标签\n乙标签内容\n<!-- /tabs -->\n"
    );
    assert_clean_instant_preview_after_delete(
        &mut rt,
        "甲旧段落。",
        "乙新段落。",
        "# 乙标题\n\n乙新段落。\n\n<!-- tabs -->\n# | 乙标签\n乙标签内容\n<!-- /tabs -->\n",
    );
}

#[test]
fn deleting_current_note_after_custom_source_entry_clears_return_and_selection() {
    let root = TempRoot::new("instant-delete-after-custom-source");
    let old_source =
        "# 甲标题\n\n甲旧段落。\n\n<!-- tabs -->\n# | 甲标签\n甲标签内容\n<!-- /tabs -->\n";
    root.file("甲.md", old_source);
    root.file(
        "乙.md",
        "# 乙标题\n\n乙新段落。\n\n<!-- tabs -->\n# | 乙标签\n乙标签内容\n<!-- /tabs -->\n",
    );
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "甲.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    advance(&mut rt, 0.05);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor from custom block");
    let committed = old_source.replace("甲旧段落。", "甲旧段落。草稿");
    let old_tabs = "<!-- tabs -->\n# | 甲标签\n甲标签内容\n<!-- /tabs -->";
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&committed, old_tabs)
    );

    // Edit the custom block's source, then return through the observable 预览 path so the
    // custom-source return state is consumed and the active inline block is restored.
    let new_tabs = "<!-- tabs -->\n# | 甲标签\n甲标签内容已修改\n<!-- /tabs -->";
    let edited_source = committed.replace(old_tabs, new_tabs);
    clipboard.set_content(rune::ClipboardContent::new(new_tabs));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), edited_source);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "甲旧段落。草稿");
    rt.click_by_role("tab", "甲标签");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "甲标签内容已修改"));

    // Leaving the custom-source round trip, deleting the current note, then opening another
    // note must not restore the old active block/selection/source-return target.
    tap_button(&mut rt, strings::BACK);
    assert_eq!(root.read_text("甲.md"), edited_source);
    delete_library_note(&mut rt, "甲.md");
    assert!(!root.path().join("甲.md").exists());

    open_doc(&mut rt, "乙.md");
    assert_clean_instant_preview_after_delete(
        &mut rt,
        "甲旧段落。",
        "乙新段落。",
        "# 乙标题\n\n乙新段落。\n\n<!-- tabs -->\n# | 乙标签\n乙标签内容\n<!-- /tabs -->\n",
    );
}

#[test]
fn appearance_and_theme_switch_keep_active_block_editor_focus_and_unsaved_draft() {
    let root = TempRoot::new("instant-theme");
    let original = "# 标题\n\n段落。\n\n另一个段落。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    assert_eq!(block_textbox_text(&rt), "段落。草稿");

    let study_light = StudyTheme::for_theme(false);
    let study_dark = StudyTheme::for_theme(true);
    assert_eq!(text_color_of(&rt, "段落。草稿"), study_light.palette.ink);
    assert_eq!(
        root.read_text("note.md"),
        original,
        "draft is still unsaved before the debounce deadline"
    );

    // Runtime appearance switch (light -> dark) keeps the active block, focus, text and draft.
    rt.set_system_dark(true);
    rt.frame(0.0);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。草稿");
    assert!(has_text_containing(&rt.elements(), "段落。草稿"));
    assert_eq!(text_color_of(&rt, "段落。草稿"), study_dark.palette.ink);
    assert_eq!(root.read_text("note.md"), original);
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok()
    );
    // Typing continues at the preserved caret inside the active block.
    type_text(&mut rt, "续");
    assert_eq!(block_textbox_text(&rt), "段落。草稿续");

    // Return to light, then switch the active light slot to a distinct upstream light preset:
    // the resolved palette changes observably while active block/focus/text/draft survive.
    rt.set_system_dark(false);
    rt.frame(0.0);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(text_color_of(&rt, "段落。草稿续"), study_light.palette.ink);
    let light_preset = builtin_presets()
        .into_iter()
        .find(|preset| {
            preset.category == ThemeCategory::Light
                && preset.id != STUDY_LIGHT_ID
                && preset.palette.ink != study_light.palette.ink
        })
        .expect("an upstream light preset with a distinct body ink color");
    let expected_light = StudyTheme::for_preset(&light_preset, FontSize::Standard);
    let preset_id = light_preset.id.clone();
    rt.update(move |s, _| s.set_theme_slot(ThemeCategory::Light, &preset_id));
    rt.frame(0.0);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。草稿续");
    assert_eq!(
        text_color_of(&rt, "段落。草稿续"),
        expected_light.palette.ink,
        "light theme slot switch resolves the selected preset palette"
    );
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok()
    );
    assert_eq!(
        root.read_text("note.md"),
        original,
        "theme switches preserve the still-unsaved draft"
    );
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

    // Activate an early paragraph and make an initial edit, then capture every inactive article's
    // rendered element subtree and retained layout-node identity as the baseline.
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "新");
    advance(&mut rt, 0.1);
    let before = inactive_article_snapshots(&rt);
    assert_eq!(
        before.len(),
        47,
        "24*2 - 1 active block is rendered as editor; articles={:?}",
        before.iter().map(|(label, ..)| label).collect::<Vec<_>>()
    );
    let layout_before = article_layout_ids(&rt, &before);
    assert_eq!(layout_before.len(), 47);

    // Typing another character rebuilds only the active block/chrome: every inactive article's
    // element subtree, geometry (normalized for vertical push below the growing active card) and
    // retained node id stay identical, no inactive path is reported rebuilt, and nothing exits,
    // duplicates or clips.
    type_text(&mut rt, "增");
    let damage = rt.frame_damage();
    let inactive_paths: std::collections::HashSet<String> = before
        .iter()
        .flat_map(|(_, _, subtree)| subtree.iter().map(|sig| sig.path.clone()))
        .collect();
    assert!(
        !damage.rebuilt.is_empty(),
        "the edit commit rebuilds the active card/chrome"
    );
    for path in &damage.rebuilt {
        assert!(
            !inactive_paths.contains(path),
            "inactive element {path:?} must be reused from its memo, not rebuilt"
        );
    }
    advance(&mut rt, 0.1);
    let elements = rt.elements();
    let after = inactive_article_snapshots(&rt);
    assert_eq!(after.len(), before.len());
    let first_label = article_label(1, strings::BLOCK_HEADING);
    for ((label_before, rect_before, sig_before), (label_after, rect_after, sig_after)) in
        before.iter().zip(after.iter())
    {
        assert_eq!(
            label_before, label_after,
            "inactive article order/labels stay stable"
        );
        assert_eq!(
            sig_before, sig_after,
            "inactive article {label_before} keeps its element subtree and relative geometry"
        );
        if label_before == &first_label {
            assert!(
                (rect_after[1] - rect_before[1]).abs() < 0.05,
                "inactive block above the active card keeps its absolute geometry"
            );
        } else {
            assert!(
                rect_after[1] >= rect_before[1] - 0.05,
                "inactive block {label_before} moves only down with active card growth"
            );
        }
    }
    let layout_after = article_layout_ids(&rt, &after);
    assert_eq!(layout_after.len(), layout_before.len());
    for (old, new) in layout_before.iter().zip(layout_after.iter()) {
        assert_eq!(old.0, new.0, "inactive article keeps its retained node id");
        assert_eq!(old.1, new.1, "inactive article keeps its parent node id");
    }
    let article_count = elements
        .iter()
        .filter(|e| !e.exiting && e.role == "article")
        .count();
    assert_eq!(
        article_count, 47,
        "no inactive article duplicates or disappears"
    );
    assert!(
        !elements.iter().any(|e| e.exiting && e.role == "article"),
        "no inactive article exits during typing"
    );
    assert!(
        after
            .iter()
            .all(|(_, rect, _)| rect[0] >= -0.5 && rect[0] + rect[2] <= WINDOW.0 + 0.5),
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
fn inactive_block_text_selection_and_inner_taps_preserve_editing_choice() {
    let root = TempRoot::new("instant-select");
    let source = "段落文本可选取。\n\n[链接文字](https://example.test)\n\n- [ ] 待办事项\n";
    root.file("note.md", source);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");

    // Dragging across rendered inactive text selects/copies it without opening the inline editor.
    let paragraph = text_containing(&rt.elements(), "段落文本可选取。").clone();
    let x0 = paragraph.rect[0] + 2.0;
    let y0 = paragraph.rect[1] + 8.0;
    let x1 = paragraph.rect[0] + paragraph.rect[2].min(120.0);
    let y1 = paragraph.rect[1] + paragraph.rect[3] - 4.0;
    rt.pointer_move(x0, y0);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.cursor(),
        rune::Cursor::Text,
        "selectable inactive block text shows the I-beam"
    );
    rt.pointer_down(x0, y0);
    rt.frame(1.0 / 60.0);
    for step in 1..=6 {
        let f = step as f32 / 6.0;
        rt.pointer_move(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x1, y1);
    rt.frame(1.0 / 60.0);
    let selected = rt
        .selected_text()
        .expect("dragging selects inactive preview text");
    assert!(
        selected.contains("段落"),
        "selected inactive preview text: {selected:?}"
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "drag-selecting text must not open the block editor"
    );
    press_key_mods(&mut rt, Key::Command('c'), Mods::CMD);
    rt.frame(0.0);
    assert!(
        clipboard
            .text()
            .as_deref()
            .is_some_and(|text| text.contains("段落")),
        "copying a drag selection writes it to the real clipboard"
    );

    // A tap on a rendered link opens that block's source (whole-block click target), not a
    // dangling link action; the same holds for a task item's tap target.
    let link = text_containing(&rt.elements(), "链接文字").clone();
    let (lx, ly) = (
        link.rect[0] + link.rect[2] / 2.0,
        link.rect[1] + link.rect[3] / 2.0,
    );
    rt.pointer_move(lx, ly);
    rt.pointer_down(lx, ly);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(lx, ly);
    advance(&mut rt, 0.15);
    assert_eq!(block_textbox_text(&rt), "[链接文字](https://example.test)");
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);

    let task = text_containing(&rt.elements(), "待办事项").clone();
    let (tx, ty) = (
        task.rect[0] + task.rect[2] / 2.0,
        task.rect[1] + task.rect[3] / 2.0,
    );
    rt.pointer_move(tx, ty);
    rt.pointer_down(tx, ty);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(tx, ty);
    advance(&mut rt, 0.15);
    assert_eq!(block_textbox_text(&rt), "- [ ] 待办事项");
    assert_active_block(&rt, 3, strings::BLOCK_TASK_LIST);
    assert_eq!(root.read_text("note.md"), source);
}

#[test]
fn cross_block_reference_definitions_resolve_in_rendered_and_live_preview() {
    let root = TempRoot::new("instant-refdefs");
    let source = "[参考文字][ref]\n\n[ref]: https://example.com/ref\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    let elements = rt.elements();
    assert!(
        has_text_containing(&elements, "参考文字"),
        "reference-style link renders its label"
    );
    assert!(
        !elements.iter().any(|element| {
            !element.exiting
                && element.text.as_deref().is_some_and(|text| {
                    text.contains("[参考文字]")
                        || text.contains("][ref]")
                        || text.contains("https://example.com/ref")
                })
        }),
        "raw reference markup and definition destination stay out of rendered text"
    );
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "[参考文字][ref]");
    assert!(has_text_containing(&rt.elements(), "参考文字"));
    assert!(
        !rt.elements().iter().any(|element| {
            !element.exiting
                && element.role != "textbox"
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("][ref]"))
        }),
        "live re-render also resolves the cross-block definition"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "[ref]: https://example.com/ref");
    assert_eq!(root.read_text("note.md"), source);
}

#[test]
fn active_block_becoming_custom_block_closes_single_editor_without_corruption() {
    let root = TempRoot::new("instant-custom-boundary");
    let original = "# 标题\n\n段落。\n\n尾段。\n";
    root.file("note.md", original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    select_all(&mut rt);
    let fold = "<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->";
    clipboard.set_content(rune::ClipboardContent::new(fold));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);

    let elements = rt.elements();
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "reclassifying the active block into a custom block closes the inline editor"
    );
    assert_eq!(
        elements
            .iter()
            .filter(|e| {
                !e.exiting
                    && e.role == "group"
                    && e.accessible_name.as_deref() == Some(strings::BLOCK_LIVE_PREVIEW)
            })
            .count(),
        0,
        "no duplicate/stale active live-preview slot remains"
    );
    assert!(
        rt.find_by_role("button", "摘要").is_ok(),
        "the fold custom block renders with its summary"
    );
    assert!(has_text_containing(&rt.elements(), "标题"));
    assert!(has_text_containing(&rt.elements(), "尾段。"));
    advance(&mut rt, 0.8);
    let expected = format!("# 标题\n\n{fold}\n\n尾段。\n");
    assert_eq!(root.read_text("note.md"), expected);

    // Returning the block to standard Markdown through Source restores inline editing cleanly.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    clipboard.set_content(rune::ClipboardContent::new(original));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), original);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。");
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), original);
}

#[test]
fn transitions_commit_pending_inline_composition_and_preserve_draft() {
    let root = TempRoot::new("instant-composition-transition");
    let original = "# 标题\n\n段落。\n\n尾段。\n";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.1);
    assert_eq!(block_textbox_text(&rt), "段落。甲");
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    assert_eq!(
        root.read_text("note.md"),
        original,
        "preedit is not saved before composition finishes"
    );

    // Tapping 源码 finishes composition, commits the edit and carries it into Source.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.25);
    assert_eq!(
        source_textbox_text(&rt),
        "# 标题\n\n段落。甲日本語\n\n尾段。\n",
        "pending inline composition is committed before entering Source"
    );
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "段落。甲日本語");

    // Tapping 阅读 with a fresh pending composition commits it before closing the active card.
    rt.ime(rune::Ime::Preedit("仮".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("button", strings::SOURCE).is_err());
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_ok(),
        "reading mode is active"
    );
    assert!(
        has_text_containing(&rt.elements(), "段落。甲日本語仮"),
        "pending composition is committed into the reading document"
    );
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n段落。甲日本語仮\n\n尾段。\n"
    );
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);
    assert!(has_text_containing(&rt.elements(), "段落。甲日本語仮"));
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
    let source = "<!-- unknown\n普通注释文字\n-->\n\n尾段。\n\n```\n未闭合代码块\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text_containing(&rt.elements(), "尾段。"));
    // The unknown multi-line HTML comment is its own editable HTML block and does not swallow
    // the following Markdown paragraph or unclosed code fence.
    let html_label = article_label(1, strings::BLOCK_HTML);
    assert!(rt.find_by_role("article", &html_label).is_ok());
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
    );
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_CODE))
            .is_ok()
    );
    click_block(&mut rt, 1, strings::BLOCK_HTML);
    assert_eq!(block_textbox_text(&rt), "<!-- unknown\n普通注释文字\n-->");
    type_text(&mut rt, "!");
    advance(&mut rt, 0.8);
    let expected = source.replacen(
        "<!-- unknown\n普通注释文字\n-->",
        "<!-- unknown\n普通注释文字\n-->!",
        1,
    );
    assert_eq!(
        root.read_text("note.md"),
        expected,
        "editing the unknown HTML block changes only its own bytes"
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_PARAGRAPH))
            .is_ok()
            && rt
                .find_by_role("article", &article_label(3, strings::BLOCK_CODE))
                .is_ok(),
        "following Markdown blocks stay independent after the HTML block edit"
    );
    assert!(has_text_containing(&rt.elements(), "尾段。"));
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "尾段。");
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);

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
    let text_before = text.rect;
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
    let elements_after = rt.elements();
    let text_after = elements_after
        .iter()
        .find(|e| {
            !e.exiting
                && e.text
                    .as_deref()
                    .is_some_and(|text| text.contains("let built_in_long_line"))
        })
        .expect("built-in long line after swipe");
    assert!(
        text_after.rect[0] < text_before[0] - 1.0 || text_after.scrolled[0] < -1.0,
        "swipe scrolls the code frame horizontally: before={:?} after rect={:?} scrolled={:?}",
        text_before,
        text_after.rect,
        text_after.scrolled
    );
}

fn custom_range(source: &str, snippet: &str) -> std::ops::Range<usize> {
    let start = source
        .find(snippet)
        .unwrap_or_else(|| panic!("missing custom block snippet {snippet:?}"));
    start..start + snippet.len()
}

fn editor_selection_range(editor: &ElementInfo) -> std::ops::Range<usize> {
    let pair = editor
        .edit_range
        .expect("focused text editor exposes its selection range");
    pair[0].min(pair[1])..pair[0].max(pair[1])
}

fn focused_name(rt: &rune::Runtime<State>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|element| element.focused)
        .and_then(|element| element.accessible_name)
}

fn scroll_preview_until_visible(rt: &mut rune::Runtime<State>, name: &str) {
    let main = rt
        .find_by_role("main", strings::PREVIEW_MAIN)
        .expect("preview main scroll region");
    for _ in 0..60 {
        let elements = rt.elements();
        if let Some(button) = elements.iter().find(|element| {
            !element.exiting
                && element.role == "button"
                && element.accessible_name.as_deref() == Some(name)
        }) && button.rect[1] >= main.rect[1] - 0.5
            && button.rect[1] + button.rect[3] <= main.rect[1] + main.rect[3] + 0.5
        {
            return;
        }
        let x = main.rect[0] + main.rect[2] / 2.0;
        swipe(
            rt,
            (x, main.rect[1] + main.rect[3] - 50.0),
            (x, main.rect[1] + 50.0),
        );
    }
    panic!("could not scroll {name:?} into the preview viewport");
}

#[test]
fn custom_blocks_keep_interactions_and_open_exact_source_range_without_inline_editing() {
    let root = TempRoot::new("instant-custom-interactions");
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n\n# | 乙\n乙内容\n<!-- /tabs -->";
    let fold_src = "<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->";
    let code_src = "```rust title=\"demo.rs\" {2} max-lines=2\nfn one() {}\nfn two() {}\nfn three() {}\nfn four() {}\n```";
    let source =
        format!("# 标题\n\n前言段落。\n\n{tabs_src}\n\n{fold_src}\n\n{code_src}\n\n收尾段落。\n");
    root.file("note.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Tabs, fold and max-lines code keep their rendered interactions without opening an inline
    // editor for the custom block.
    assert!(has_text(&rt.elements(), "甲内容"));
    assert!(!has_text(&rt.elements(), "乙内容"));
    rt.click_by_role("tab", "乙");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "乙内容"));
    assert!(!has_text(&rt.elements(), "甲内容"));
    assert_eq!(
        rt.find_by_role("button", "摘要").unwrap().expanded,
        Some(false)
    );
    assert!(!has_text(&rt.elements(), "折叠正文"));
    rt.click_by_role("button", "摘要");
    advance(&mut rt, 0.1);
    assert_eq!(
        rt.find_by_role("button", "摘要").unwrap().expanded,
        Some(true)
    );
    assert!(has_text(&rt.elements(), "折叠正文"));
    assert!(has_text(&rt.elements(), "fn one() {}"));
    assert!(has_text(&rt.elements(), "fn two() {}"));
    assert!(!has_text(&rt.elements(), "fn three() {}"));
    rt.click_by_role("button", strings::CODE_EXPAND);
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "fn three() {}"));
    assert!(has_text(&rt.elements(), "fn four() {}"));
    rt.click_by_role("button", strings::CODE_COLLAPSE);
    advance(&mut rt, 0.1);
    assert!(!has_text(&rt.elements(), "fn three() {}"));
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "custom block interactions must never open an inline block editor"
    );
    assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err());
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        source,
        "view-only custom block interactions never rewrite source bytes"
    );

    // Each custom block exposes a focusable visible 源码 button with a distinct accessible name.
    let names = [
        strings::custom_source_label(1, strings::TABLIST),
        strings::custom_source_label(2, strings::FOLD),
        strings::custom_source_label(3, strings::BLOCK_CODE),
    ];
    for (index, name) in names.iter().enumerate() {
        let button = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("custom source button {name:?}: {err}"));
        assert!(button.focusable, "{name:?} is keyboard focusable");
        assert!(button.rect[2] > 0.0 && button.rect[3] > 0.0);
        assert!(
            button.rect[0] >= -0.5 && button.rect[0] + button.rect[2] <= WINDOW.0 + 0.5,
            "{name:?} fits horizontally: {:?}",
            button.rect
        );
        for other in &names[index + 1..] {
            assert_ne!(name, other, "custom source accessible names are distinct");
        }
    }
    assert_eq!(text_count(&rt.elements(), strings::SOURCE), names.len());

    let targets = [
        (names[0].clone(), custom_range(&source, tabs_src)),
        (names[1].clone(), custom_range(&source, fold_src)),
        (names[2].clone(), custom_range(&source, code_src)),
    ];
    for (name, range) in targets {
        rt.click_by_role("button", &name);
        advance(&mut rt, 0.15);
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err(),
            "源码 entry for {name:?} never opens the standard inline block editor"
        );
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("full-page Source editor");
        assert!(editor.focused);
        assert_eq!(editor.text.as_deref(), Some(source.as_str()));
        assert_eq!(
            editor_selection_range(&editor),
            range,
            "Source selection covers the exact custom block range for {name:?}"
        );
        assert!(
            editor.caret.is_some(),
            "focused Source editor exposes its caret rectangle"
        );

        tap_button(&mut rt, strings::PREVIEW);
        advance(&mut rt, 0.15);
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
        assert!(rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err());
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err()
        );
        let returned = rt
            .find_by_role("button", &name)
            .unwrap_or_else(|err| panic!("returned custom source button {name:?}: {err}"));
        assert!(
            returned.focused,
            "returning from Source focuses the same custom 源码 button {name:?}"
        );
        assert_eq!(root.read_text("note.md"), source);
    }
    // View state and document survive the Source round trips.
    assert!(has_text(&rt.elements(), "乙内容"));
    assert!(has_text(&rt.elements(), "折叠正文"));
    assert!(!has_text(&rt.elements(), "fn three() {}"));

    // Reading mode keeps custom blocks rendered/interactive but hides every source-entry button.
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.15);
    assert!(has_text(&rt.elements(), "乙内容"));
    for name in &names {
        assert!(
            rt.find_by_role("button", name).is_err(),
            "reading mode hides custom source button {name:?}"
        );
    }
    assert!(rt.find_by_role("tab", "甲").is_ok());
    rt.click_by_role("tab", "甲");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "甲内容"));
    assert_eq!(root.read_text("note.md"), source);
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.15);
    for name in &names {
        assert!(rt.find_by_role("button", name).is_ok());
    }
}

#[test]
fn custom_source_entry_scrolls_source_and_returns_to_same_custom_block_in_long_document() {
    let root = TempRoot::new("instant-custom-long-scroll");
    let mut source = String::new();
    for index in 1..=45 {
        source.push_str(&format!("## 小节 {index}\n\n第 {index} 段长文档正文。\n\n"));
    }
    let tabs_src =
        "<!-- tabs -->\n# | 远处\n远方标签内容\n\n# | 另一处\n另一处内容\n<!-- /tabs -->";
    source.push_str(tabs_src);
    source.push_str("\n\n结尾段落。\n");
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    scroll_preview_until_visible(&mut rt, &tabs_name);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.25);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor from far custom block");
    assert!(editor.focused);
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&source, tabs_src)
    );
    let wrapper = textbox_wrapper_rect(&rt, strings::EDITOR_LABEL);
    let caret = editor.caret.expect("caret rect for revealed selection");
    assert!(
        caret[1] >= wrapper[1] - 1.0
            && caret[1] <= wrapper[1] + wrapper[3] + 1.0
            && caret[0] >= -0.5
            && caret[0] <= WINDOW.0 + 0.5
            && caret[1] >= -0.5
            && caret[1] <= WINDOW.1 + 0.5,
        "Source editor scrolls the far custom block caret into view: caret={caret:?} wrapper={wrapper:?}"
    );

    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    let returned = rt
        .find_by_role("button", &tabs_name)
        .expect("returned far tabs source button");
    assert!(
        returned.focused,
        "focus returns to the far custom source button"
    );
    let main = rt.find_by_role("main", strings::PREVIEW_MAIN).unwrap();
    assert!(
        returned.rect[1] + returned.rect[3] > main.rect[1]
            && returned.rect[1] < main.rect[1] + main.rect[3]
            && returned.rect[1] >= -0.5
            && returned.rect[1] + returned.rect[3] <= WINDOW.1 + 0.5,
        "returning scrolls the far custom block back into view: button={:?} main={:?}",
        returned.rect,
        main.rect
    );
    rt.click_by_role("tab", "另一处");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "另一处内容"));
    assert_eq!(root.read_text("long.md"), source);
}

#[test]
fn custom_source_entry_preserves_active_inline_block_draft_across_source_edit() {
    let root = TempRoot::new("instant-custom-active");
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->";
    let original = format!("{tabs_src}\n\n第一段。\n\n尾段。\n");
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "第一段。");
    type_text(&mut rt, "草稿");
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "第一段。草稿");
    assert_eq!(root.read_text("note.md"), original);

    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.05);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor from custom block with active inline block");
    assert!(editor.focused);
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&original, tabs_src)
    );
    let new_tabs = "<!-- tabs -->\n# | 甲\n甲内容\n补充一行\n\n# | 乙\n乙新增\n<!-- /tabs -->";
    let updated = format!("{new_tabs}\n\n第一段。草稿\n\n尾段。\n");
    clipboard.set_content(rune::ClipboardContent::new(new_tabs));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), updated);
    assert_eq!(
        root.read_text("note.md"),
        original,
        "unsaved draft stays in memory inside the debounce window"
    );

    rt.click_by_role("button", strings::PREVIEW);
    advance(&mut rt, 0.05);
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "第一段。草稿");
    type_text(&mut rt, "续");
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "第一段。草稿续");
    assert!(rt.find_by_role("tab", "乙").is_ok());
    rt.click_by_role("tab", "乙");
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), "乙新增"));
    assert_eq!(
        block_textbox_text(&rt),
        "第一段。草稿续",
        "editing a custom block in Source keeps the active standard block editor"
    );
    advance(&mut rt, 0.8);
    let expected = format!("{new_tabs}\n\n第一段。草稿续\n\n尾段。\n");
    assert_eq!(root.read_text("note.md"), expected);
}

#[test]
fn custom_source_entry_with_pending_ime_maps_range_after_committing_before_block() {
    let root = TempRoot::new("instant-custom-ime-click");
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->";
    let original = format!("# 标题\n\n段落。\n\n{tabs_src}\n\n尾段。\n");
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    advance(&mut rt, 0.05);
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    assert_eq!(
        root.read_text("note.md"),
        original,
        "pending preedit stays out of disk source until the custom source click commits it"
    );

    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    let committed = format!("# 标题\n\n段落。草稿日本語\n\n{tabs_src}\n\n尾段。\n");
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor after pending IME + custom source click");
    assert!(editor.focused);
    assert_eq!(
        editor.text.as_deref(),
        Some(committed.as_str()),
        "pending IME composition is committed into the preceding block before Source opens"
    );
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&committed, tabs_src),
        "Source selection maps the clicked custom block past the committed preedit instead of stale offsets"
    );

    // Replacing the selected custom block shows the selection covers only the tabs block and the
    // committed draft before it stays intact.
    let new_tabs = "<!-- tabs -->\n# | 甲\n新内容\n<!-- /tabs -->";
    let updated = format!("# 标题\n\n段落。草稿日本語\n\n{new_tabs}\n\n尾段。\n");
    clipboard.set_content(rune::ClipboardContent::new(new_tabs));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), updated);
    assert_eq!(root.read_text("note.md"), original);

    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.2);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        block_textbox_text(&rt),
        "段落。草稿日本語",
        "active inline draft including the committed preedit survives the round trip"
    );
    assert!(has_text(&rt.elements(), "新内容"));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), updated);
}

#[test]
fn custom_source_return_falls_back_when_custom_target_is_deleted_or_moved() {
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->";
    let fold_src = "<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->";
    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    // Deleting the first custom block renumbers the remaining fold block as custom block 1.
    let remaining_fold_name = strings::custom_source_label(1, strings::FOLD);

    // Deleting the clicked custom block while another custom block remains focuses the nearest
    // remaining custom block's 源码 button and consumes the stale return state.
    let root = TempRoot::new("instant-custom-deleted-other");
    let original = format!("# 标题\n\n{tabs_src}\n\n{fold_src}\n\n尾段。\n");
    let edited = format!("# 标题\n\n{fold_src}\n\n尾段。\n");
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    select_all(&mut rt);
    clipboard.set_content(rune::ClipboardContent::new(edited.as_str()));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("button", &tabs_name).is_err());
    let returned_fold = rt
        .find_by_role("button", &remaining_fold_name)
        .expect("remaining fold source button");
    assert!(
        returned_fold.focused,
        "deleted custom target falls back to nearest remaining custom source button"
    );
    assert!(has_text(&rt.elements(), "折叠正文") || rt.find_by_role("button", "摘要").is_ok());
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), edited);

    // Deleting every custom block falls back to ordinary source-position restore: the preview
    // renders standard blocks, exposes no stale source button, and opens no inline editor.
    let root = TempRoot::new("instant-custom-deleted-all");
    let original = format!("# 标题\n\n{tabs_src}\n\n尾段。\n");
    let edited = "# 标题\n\n尾段。\n";
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    select_all(&mut rt);
    clipboard.set_content(rune::ClipboardContent::new(edited));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text(&rt.elements(), "标题"));
    assert!(has_text(&rt.elements(), "尾段。"));
    assert!(rt.find_by_role("button", &tabs_name).is_err());
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "ordinary fallback after deleting all custom blocks does not open an inline editor"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "ordinary fallback returns to instant preview"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), edited);

    // Moving the clicked custom block (reordering it after the fold) keeps the preview and focus
    // on a valid remaining source button without panic or stale-byte selection.
    let root = TempRoot::new("instant-custom-moved");
    let original = format!("# 标题\n\n{tabs_src}\n\n{fold_src}\n\n尾段。\n");
    let edited = format!("# 标题\n\n{fold_src}\n\n{tabs_src}\n\n尾段。\n");
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    select_all(&mut rt);
    clipboard.set_content(rune::ClipboardContent::new(edited.as_str()));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    let moved_tabs_name = strings::custom_source_label(2, strings::TABLIST);
    let focused = focused_name(&rt).expect("focused custom source button after moved-block return");
    assert_eq!(
        focused, remaining_fold_name,
        "moved custom block deterministically falls back to the overlapping first custom block"
    );
    assert!(has_text(&rt.elements(), "折叠正文") || rt.find_by_role("button", "摘要").is_ok());
    assert!(rt.find_by_role("button", &moved_tabs_name).is_ok());
    assert!(rt.find_by_role("button", &remaining_fold_name).is_ok());
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), edited);
}

#[test]
fn custom_source_return_reopens_nearest_editable_block_when_active_block_deleted() {
    let root = TempRoot::new("instant-custom-active-deleted");
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->";
    let original = format!("# 标题\n\n第二段。\n\n{tabs_src}\n\n尾段。\n");
    let edited = format!("# 标题\n\n{tabs_src}\n\n尾段。\n");
    root.file("note.md", &original);
    let state = State::new(root.path());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    type_text(&mut rt, "草稿");
    advance(&mut rt, 0.05);
    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    select_all(&mut rt);
    clipboard.set_content(rune::ClipboardContent::new(edited.as_str()));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        block_textbox_text(&rt),
        "尾段。",
        "deleted active block falls back to the nearest remaining editable standard block"
    );
    assert!(rt.find_by_role("button", &tabs_name).is_ok());
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), edited);
}

#[test]
fn custom_source_failed_save_retains_draft_and_blocks_navigation() {
    let root = TempRoot::new("instant-custom-failure");
    let tabs_src = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->";
    let original = format!("# 标题\n\n{tabs_src}\n\n尾段。\n");
    root.file("note.md", &original);
    root.file("other.md", "# 另一篇\n");
    let (mut rt, local) = launch_with_local(root.path());
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    open_doc(&mut rt, "note.md");

    let tabs_name = strings::custom_source_label(1, strings::TABLIST);
    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.15);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor for failed-save custom edit");
    assert!(editor.focused);
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&original, tabs_src)
    );
    local.set_writable(false);
    let new_tabs = "<!-- tabs -->\n# | 甲\n甲内容修改\n\n# | 新\n新增内容\n<!-- /tabs -->";
    let edited = format!("# 标题\n\n{new_tabs}\n\n尾段。\n");
    clipboard.set_content(rune::ClipboardContent::new(new_tabs));
    press_key_mods(&mut rt, Key::Command('v'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(source_textbox_text(&rt), edited);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));

    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text(&rt.elements(), "甲内容修改"));
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    let returned_tabs = rt
        .find_by_role("button", &tabs_name)
        .expect("returned custom source button after Source edit");
    assert!(
        returned_tabs.focused,
        "returning from Source after editing the custom block focuses its 源码 button"
    );
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    assert!(has_text(&rt.elements(), "甲内容修改"));
    rt.update(|s, _| assert!(!s.open_note("other.md")));
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(has_text(&rt.elements(), "甲内容修改"));
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert_eq!(root.read_text("note.md"), edited);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    assert!(has_text(&rt.elements(), "甲内容修改"));

    rt.click_by_role("button", &tabs_name);
    advance(&mut rt, 0.2);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor after retry");
    assert_eq!(
        editor_selection_range(&editor),
        custom_range(&edited, new_tabs)
    );
}

#[test]
fn custom_source_buttons_support_keyboard_focus_return_and_both_theme_a11y() {
    let doc = "# 标题\n\n<!-- tabs -->\n# | 甲\n甲内容\n\n# | 乙\n乙内容\n<!-- /tabs -->\n\n<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->\n\n```rust title=\"demo.rs\" max-lines=1\nfn one() {}\nfn two() {}\n```\n";
    let code_src = "```rust title=\"demo.rs\" max-lines=1\nfn one() {}\nfn two() {}\n```";
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new(&format!("instant-custom-a11y-{theme}"));
        root.file("note.md", doc);
        let mut rt = launch_local(root.path(), dark);
        open_doc(&mut rt, "note.md");
        assert_a11y_clean(&rt, &format!("instant-custom-preview-{theme}"));

        let names = [
            strings::custom_source_label(1, strings::TABLIST),
            strings::custom_source_label(2, strings::FOLD),
            strings::custom_source_label(3, strings::BLOCK_CODE),
        ];
        let mut seen = Vec::new();
        for _ in 0..40 {
            press_key(&mut rt, Key::Tab);
            advance(&mut rt, 0.02);
            if let Some(name) = focused_name(&rt) {
                if names.iter().any(|expected| expected == &name) && !seen.contains(&name) {
                    seen.push(name);
                }
                if seen.len() == names.len() {
                    break;
                }
            }
        }
        assert_eq!(
            seen, names,
            "Tab reaches all custom source buttons in document order ({theme})"
        );
        assert_eq!(focused_name(&rt).as_deref(), Some(names[2].as_str()));
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.15);
        assert!(
            rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .is_err(),
            "keyboard 源码 activation never opens inline editing"
        );
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("Source editor opened by keyboard");
        assert!(editor.focused);
        assert_eq!(editor_selection_range(&editor), custom_range(doc, code_src));
        assert_a11y_clean(&rt, &format!("instant-custom-source-{theme}"));

        tap_button(&mut rt, strings::PREVIEW);
        advance(&mut rt, 0.2);
        assert_eq!(
            focused_name(&rt).as_deref(),
            Some(names[2].as_str()),
            "focus returns to the custom source button ({theme})"
        );
        press_key(&mut rt, Key::Text(" ".to_owned()));
        advance(&mut rt, 0.15);
        assert!(
            rt.find_by_role("textbox", strings::EDITOR_LABEL).is_ok(),
            "Space activates the focused custom source button ({theme})"
        );
        tap_button(&mut rt, strings::PREVIEW);
        advance(&mut rt, 0.2);

        tap_button(&mut rt, strings::READING);
        advance(&mut rt, 0.2);
        for name in &names {
            assert!(
                rt.find_by_role("button", name).is_err(),
                "reading mode hides custom source entry {name:?}"
            );
        }
        assert!(rt.find_by_role("tab", "甲").is_ok());
        assert!(has_text(&rt.elements(), "甲内容"));
        assert_a11y_clean(&rt, &format!("instant-custom-reading-{theme}"));
        tap_button(&mut rt, strings::READING_EXIT);
        advance(&mut rt, 0.2);
        for name in &names {
            assert!(rt.find_by_role("button", name).is_ok());
        }
    }
}

#[test]
fn custom_block_source_buttons_fit_small_viewports_and_large_font_sizes() {
    let doc = "<!-- tabs -->\n# | 很长的第一个标签名\n甲内容\n\n# | 很长很长的第二个标签名\n乙内容\n<!-- /tabs -->\n\n<!-- fold -->\n**很长的折叠摘要文字用于检查小屏宽度与换行**\n\n折叠正文内容\n<!-- /fold -->\n\n```rust title=\"very-long-file-name-for-small-viewport-check.rs\" max-lines=1\nfn one() {}\nfn two() {}\n```\n";
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        for font_size in [FontSize::Standard, FontSize::ExtraLarge] {
            let root = TempRoot::new(&format!(
                "instant-custom-geom-{}-{}-{}",
                viewport.0,
                viewport.1,
                match font_size {
                    FontSize::Standard => "standard",
                    FontSize::Large => "large",
                    FontSize::ExtraLarge => "extra-large",
                }
            ));
            root.file("note.md", doc);
            let mut rt = launch_in_viewport(root.path(), viewport);
            open_doc(&mut rt, "note.md");
            rt.update(move |s, _| s.set_font_size(font_size));
            advance(&mut rt, 0.1);
            let names = [
                strings::custom_source_label(1, strings::TABLIST),
                strings::custom_source_label(2, strings::FOLD),
                strings::custom_source_label(3, strings::BLOCK_CODE),
            ];
            rt.click_by_role("tab", "很长很长的第二个标签名");
            advance(&mut rt, 0.1);
            assert!(has_text(&rt.elements(), "乙内容"));
            assert!(
                rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                    .is_err()
            );
            for name in &names {
                scroll_preview_until_visible(&mut rt, name);
                let button = rt
                    .find_by_role("button", name)
                    .unwrap_or_else(|err| panic!("source button {name:?}: {err}"));
                assert!(button.focusable);
                assert!(button.rect[2] > 0.0 && button.rect[3] > 0.0);
                assert!(
                    button.rect[0] >= -0.5 && button.rect[0] + button.rect[2] <= viewport.0 + 0.5,
                    "{name:?} fits width at {viewport:?} {font_size:?}: {:?}",
                    button.rect
                );
                assert!(
                    button.rect[1] >= -0.5 && button.rect[1] + button.rect[3] <= viewport.1 + 0.5,
                    "{name:?} is reachable in viewport at {viewport:?} {font_size:?}: {:?}",
                    button.rect
                );
            }
            scroll_preview_until_visible(&mut rt, strings::CODE_EXPAND);
            rt.click_by_role("button", strings::CODE_EXPAND);
            advance(&mut rt, 0.1);
            assert!(has_text(&rt.elements(), "fn two() {}"));
        }
    }
}

#[test]
fn custom_source_buttons_and_caret_respect_keyboard_insets_and_safe_areas() {
    let doc = "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->\n\n<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->\n\n```rust title=\"demo.rs\"\nfn one() {}\n```\n";
    let targets = [
        (
            strings::custom_source_label(1, strings::TABLIST),
            "<!-- tabs -->\n# | 甲\n甲内容\n<!-- /tabs -->",
        ),
        (
            strings::custom_source_label(2, strings::FOLD),
            "<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->",
        ),
        (
            strings::custom_source_label(3, strings::BLOCK_CODE),
            "```rust title=\"demo.rs\"\nfn one() {}\n```",
        ),
    ];
    let safe_area = [24.0_f32, 12.0, 16.0, 12.0];
    for (viewport, keyboard) in [((390.0, 844.0), 260.0), ((360.0, 640.0), 240.0)] {
        for font_size in [FontSize::Standard, FontSize::ExtraLarge] {
            let root = TempRoot::new(&format!(
                "instant-custom-inset-{}-{}-{}",
                viewport.0,
                viewport.1,
                match font_size {
                    FontSize::Standard => "standard",
                    FontSize::Large => "large",
                    FontSize::ExtraLarge => "extra-large",
                }
            ));
            root.file("note.md", doc);
            let mut rt = launch_in_viewport(root.path(), viewport);
            open_doc(&mut rt, "note.md");
            rt.update(move |s, _| s.set_font_size(font_size));
            rt.set_safe_area(safe_area);
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.2);
            let visible_bottom = viewport.1 - safe_area[2].max(keyboard);
            let left = safe_area[3];
            let right = viewport.0 - safe_area[1];
            for (name, snippet) in &targets {
                let name = name.as_str();
                let snippet = *snippet;
                scroll_preview_until_visible(&mut rt, name);
                let button = rt
                    .find_by_role("button", name)
                    .unwrap_or_else(|err| panic!("source button {name:?} with insets: {err}"));
                assert!(
                    button.rect[0] >= left - 0.5 && button.rect[0] + button.rect[2] <= right + 0.5,
                    "{name:?} fits horizontal safe area at {viewport:?} {font_size:?}: rect={:?} safe={safe_area:?}",
                    button.rect
                );
                assert!(
                    button.rect[1] >= -0.5
                        && button.rect[1] + button.rect[3] <= visible_bottom + 0.5,
                    "{name:?} stays above keyboard/safe bottom inset at {viewport:?} {font_size:?}: rect={:?} visible_bottom={visible_bottom}",
                    button.rect
                );
                rt.click_by_role("button", name);
                advance(&mut rt, 0.2);
                let editor = rt
                    .find_by_role("textbox", strings::EDITOR_LABEL)
                    .expect("Source editor with keyboard/safe-area insets");
                assert!(editor.focused);
                assert_eq!(editor_selection_range(&editor), custom_range(doc, snippet));
                let caret = editor
                    .caret
                    .expect("Source caret with keyboard/safe-area insets");
                let wrapper = textbox_wrapper_rect(&rt, strings::EDITOR_LABEL);
                assert!(
                    caret[0] >= left - 1.0 && caret[0] <= right + 1.0,
                    "Source caret stays inside horizontal safe area at {viewport:?} {font_size:?}: caret={caret:?} wrapper={wrapper:?}"
                );
                assert!(
                    caret[1] >= wrapper[1] - 1.0 && caret[1] <= wrapper[1] + wrapper[3] + 1.0,
                    "Source caret is revealed inside the editor wrapper at {viewport:?} {font_size:?}: caret={caret:?} wrapper={wrapper:?}"
                );
                assert!(
                    caret[1] >= safe_area[0] - 1.0 && caret[1] <= visible_bottom + 1.0,
                    "Source caret stays visible above keyboard/safe bottom inset at {viewport:?} {font_size:?}: caret={caret:?} visible_bottom={visible_bottom}"
                );
                tap_button(&mut rt, strings::PREVIEW);
                advance(&mut rt, 0.2);
                let returned = rt
                    .find_by_role("button", name)
                    .expect("returned custom source button with insets");
                assert!(
                    returned.focused,
                    "focus returns to the custom source button with insets at {viewport:?} {font_size:?}"
                );
                assert!(
                    returned.rect[0] >= left - 0.5
                        && returned.rect[0] + returned.rect[2] <= right + 0.5,
                    "returned button fits horizontal safe area at {viewport:?} {font_size:?}: rect={:?}",
                    returned.rect
                );
                assert!(
                    returned.rect[1] >= -0.5
                        && returned.rect[1] + returned.rect[3] <= visible_bottom + 0.5,
                    "returned focused button stays above keyboard/safe bottom inset at {viewport:?} {font_size:?}: rect={:?} visible_bottom={visible_bottom}",
                    returned.rect
                );
            }
        }
    }
}
