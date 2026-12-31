//! Ticket 13 acceptance tests: find & replace in block-level instant preview through the single
//! headless Rune app seam (roles, accessible names, visible text, geometry, focus, keyboard,
//! real disk bytes and PNG-free state only).

mod common;

use common::*;

use amarkdown::State;
use amarkdown::settings::FontSize;
use amarkdown::strings;
use amarkdown::theme::StudyPalette;
use rune::{ElementInfo, Key, Mods};

fn panel(rt: &rune::Runtime<State>) -> ElementInfo {
    rt.find_by_role("search", strings::FIND_TITLE)
        .unwrap_or_else(|err| panic!("preview find panel search landmark: {err}"))
}

fn panel_status(rt: &rune::Runtime<State>) -> Option<String> {
    let panel = rt.find_by_role("search", strings::FIND_TITLE).ok()?;
    let prefix = format!("{}/", panel.path);
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting && element.role == "status" && element.path.starts_with(&prefix)
        })
        .and_then(|element| element.accessible_name)
}

fn panel_button(rt: &rune::Runtime<State>, name: &str) -> ElementInfo {
    let panel = panel(rt);
    rt.find_by_role_in(&panel.path, "button", name)
        .unwrap_or_else(|err| panic!("preview find panel button {name:?}: {err}"))
}

fn click_panel_button(rt: &mut rune::Runtime<State>, name: &str) {
    let button = panel_button(rt, name);
    rt.click(&button.path);
    advance(rt, 0.2);
}

fn case_switch(rt: &rune::Runtime<State>) -> ElementInfo {
    let panel = panel(rt);
    rt.find_by_role_in(&panel.path, "switch", strings::FIND_CASE)
        .expect("find case switch")
}

fn open_find(rt: &mut rune::Runtime<State>) {
    tap_button(rt, strings::FIND);
    panel(rt);
}

fn set_query(rt: &mut rune::Runtime<State>, query: &str) {
    replace_text_input(rt, strings::FIND_QUERY_LABEL, query);
}

fn set_replacement(rt: &mut rune::Runtime<State>, replacement: &str) {
    replace_text_input(rt, strings::FIND_REPLACE_LABEL, replacement);
}

fn block_editor(rt: &rune::Runtime<State>) -> Option<ElementInfo> {
    rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL).ok()
}

fn block_textbox_text(rt: &rune::Runtime<State>) -> String {
    block_editor(rt)
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn active_label(ordinal: usize, kind: &str) -> String {
    strings::editing_block_label(ordinal, kind)
}

fn assert_active_block(rt: &rune::Runtime<State>, ordinal: usize, kind: &str) -> String {
    let label = active_label(ordinal, kind);
    assert!(
        rt.find_by_role("group", &label).is_ok(),
        "active block card {label:?} is exposed"
    );
    let editor = block_editor(rt).unwrap_or_else(|| panic!("inline block editor for {label:?}"));
    assert_eq!(
        editor.accessible_name.as_deref(),
        Some(strings::BLOCK_EDITOR_LABEL)
    );
    editor.text.unwrap_or_default()
}

fn selection_range(editor: &ElementInfo) -> std::ops::Range<usize> {
    let pair = editor
        .edit_range
        .expect("inline block editor exposes its selection range");
    pair[0].min(pair[1])..pair[0].max(pair[1])
}

fn preview_textbox_range(bytes: &str, needle: &str) -> std::ops::Range<usize> {
    let start = bytes
        .find(needle)
        .unwrap_or_else(|| panic!("missing snippet {needle:?} in {bytes:?}"));
    start..start + needle.len()
}

fn save_status(rt: &rune::Runtime<State>) -> String {
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.role == "status"
                && matches!(
                    element.accessible_name.as_deref(),
                    Some(strings::SAVED | strings::SAVING | strings::SAVE_FAILED)
                )
        })
        .and_then(|element| element.accessible_name)
        .expect("document save status is exposed by role=status")
}

fn rect_bottom(rect: [f32; 4]) -> f32 {
    rect[1] + rect[3]
}

#[test]
fn preview_find_opens_navigates_wraps_case_and_esc_selects_match() {
    let root = TempRoot::new("instant-find-nav");
    let source = "Alpha beta alpha ALPHA\n\n第二段 alpha\n\n第三段结束\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    let find_button = rt
        .find_by_role("button", strings::FIND)
        .expect("preview top bar 查找 button");
    assert!(find_button.focusable);
    assert_eq!(find_button.role, "button");
    assert_eq!(find_button.accessible_name.as_deref(), Some(strings::FIND));

    open_find(&mut rt);
    let panel_el = panel(&rt);
    assert_eq!(panel_el.role, "search");
    assert_eq!(
        panel_el.accessible_name.as_deref(),
        Some(strings::FIND_TITLE)
    );
    let topbar = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("preview top bar");
    let main = rt
        .find_by_role("main", strings::PREVIEW_MAIN)
        .expect("preview main scroll region");
    assert!(
        panel_el.rect[1] >= rect_bottom(topbar.rect) - 0.5,
        "find panel sits below the preview top bar: panel={:?} topbar={:?}",
        panel_el.rect,
        topbar.rect
    );
    assert!(
        rect_bottom(panel_el.rect) <= main.rect[1] + 0.5,
        "find panel sits above the preview document scroll region: panel={:?} main={:?}",
        panel_el.rect,
        main.rect
    );
    let query = rt
        .find_by_role("textbox", strings::FIND_QUERY_LABEL)
        .expect("labelled query input");
    assert!(
        query.focused,
        "query field autofocuses when the panel opens"
    );

    // Empty query hides status, disables stepping/replacement and leaves no block active.
    assert!(panel_status(&rt).is_none());
    for name in [
        strings::FIND_PREV,
        strings::FIND_NEXT,
        strings::FIND_REPLACE,
        strings::FIND_REPLACE_ALL,
    ] {
        let button = panel_button(&rt, name);
        assert_eq!(button.role, "button", "{name} role");
        assert!(button.disabled, "{name} disabled while query is empty");
        assert!(!button.focusable, "{name} disabled buttons skip focus");
    }
    assert!(block_editor(&rt).is_none(), "empty query activates nothing");

    // Typing a query locates the first match block, activates it and selects the match.
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    assert_eq!(block_textbox_text(&rt), "Alpha beta alpha ALPHA");
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("inline block editor after Esc");
    assert!(
        editor.focused,
        "Esc returns focus to the active block editor"
    );
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range("Alpha beta alpha ALPHA", "Alpha")
    );

    // Reopen prefills the retained query from the non-empty single-line block selection (exactly
    // like the Source editor) and re-selects the first folded match; Enter/Shift+Enter cycle
    // within the block and across blocks, wrapping at both ends.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "Alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/4"));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("3/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("4/4"));
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第二段 alpha",
        "next crosses into the following block"
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("4/4"));
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("3/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);

    // Previous/next buttons follow the same wrap-around and select the match in the block.
    click_panel_button(&mut rt, strings::FIND_NEXT);
    assert_eq!(panel_status(&rt).as_deref(), Some("4/4"));
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    click_panel_button(&mut rt, strings::FIND_PREV);
    assert_eq!(panel_status(&rt).as_deref(), Some("3/4"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);

    // Aa toggles exact case-sensitive matching and immediately re-reveals the match.
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));

    // Esc closes, focuses the inline editor with the active match selected and typing replaces it.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("inline editor focused by Esc");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range("Alpha beta alpha ALPHA", "Alpha")
    );
    type_text(&mut rt, "X");
    advance(&mut rt, 0.1);
    let edited_block = "X beta alpha ALPHA";
    assert_eq!(block_textbox_text(&rt), edited_block);
    assert!(has_text_containing(&rt.elements(), edited_block));
    assert_eq!(root.read_text("note.md"), source, "write stays debounced");
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        source.replacen("Alpha", "X", 1),
        "typing over the find selection autosaves through the shared session"
    );
}

#[test]
fn preview_find_unicode_folding_and_case_sensitive_exact() {
    let root = TempRoot::new("instant-find-unicode");
    let doc = "Straße\n\nİstanbul\n\nΟΔΟΣ\n\n中文 查找 中文\n\nCafé Łódź\n\nＡＢＣ\n";
    root.file("note.md", doc);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);

    for (query, status, ordinal) in [
        ("STRASSE", "1/1", 1usize),
        ("strasse", "1/1", 1),
        ("istanbul", "1/1", 2),
        ("i", "1/1", 2),
        ("οδος", "1/1", 3),
        ("οδοσ", "1/1", 3),
        ("中文", "1/2", 4),
        ("查找", "1/1", 4),
        ("cafe", "1/1", 5),
        ("ŁÓDŹ", "1/1", 5),
        ("lodz", "1/1", 5),
        ("abc", "1/1", 6),
    ] {
        set_query(&mut rt, query);
        assert_eq!(
            panel_status(&rt).as_deref(),
            Some(status),
            "default Unicode folded query {query:?}"
        );
        assert_active_block(&rt, ordinal, strings::BLOCK_PARAGRAPH);
    }

    // STRASSE selects the whole folded Straße source in its active inline editor.
    set_query(&mut rt, "STRASSE");
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("inline editor for folded match");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range("Straße", "Straße")
    );

    // Reopening prefills the single-line block selection into the query; Aa switches to strictly
    // literal case-sensitive matching and zero matches leave the active block/document untouched.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "Straße");
    set_query(&mut rt, "STRASSE");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(
        rt.find_by_role("group", &active_label(1, strings::BLOCK_PARAGRAPH))
            .is_ok(),
        "zero-match toggle keeps the current active block"
    );
    assert_eq!(block_textbox_text(&rt), "Straße");
    for name in [
        strings::FIND_PREV,
        strings::FIND_NEXT,
        strings::FIND_REPLACE,
        strings::FIND_REPLACE_ALL,
    ] {
        assert!(
            panel_button(&rt, name).disabled,
            "{name} disabled with 0 matches"
        );
    }
    let before = root.read_text("note.md");
    focus_textbox(&mut rt, strings::FIND_QUERY_LABEL);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert_eq!(root.read_text("note.md"), before);

    for (query, status) in [
        ("STRASSE", strings::FIND_NO_MATCHES),
        ("Straße", "1/1"),
        ("straße", strings::FIND_NO_MATCHES),
        ("CAFÉ", strings::FIND_NO_MATCHES),
        ("Café", "1/1"),
        ("中文", "1/2"),
        ("中文 查找", "1/1"),
        ("中 文", strings::FIND_NO_MATCHES),
    ] {
        set_query(&mut rt, query);
        assert_eq!(
            panel_status(&rt).as_deref(),
            Some(status),
            "case-sensitive query {query:?}"
        );
    }
    assert_eq!(root.read_text("note.md"), before);
}

#[test]
fn preview_find_covers_core_and_custom_blocks_without_stalling() {
    let root = TempRoot::new("instant-find-core");
    let table = "| 名称 | 说明 |\n| --- | --- |\n| 项目一 | 内容一 |";
    let math = "$$\na^2 + b^2 = c^2\n$$";
    let toc = "[TOC]";
    let image = "![核心示意](missing-photo.png)";
    let source = format!(
        "# 标题\n\n{toc}\n\n{table}\n\n行内公式 $a^2 + b^2 = c^2$。\n\n{math}\n\n{image}\n\n<!-- tabs -->\n# | 甲\n标签内容\n<!-- /tabs -->\n\n<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->\n\n```rust title=\"demo.rs\"\nfn main() {{}}\n```\n\n尾段结束。\n"
    );
    root.file("note.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);

    // Table source match activates the table block and selects the match text.
    set_query(&mut rt, "项目一");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(assert_active_block(&rt, 3, strings::BLOCK_TABLE), table);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("table block editor after Esc");
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range(table, "项目一")
    );
    open_find(&mut rt);

    // A formula present in a paragraph and a display-math block cycles across both blocks.
    set_query(&mut rt, "a^2 + b^2 = c^2");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_PARAGRAPH),
        "行内公式 $a^2 + b^2 = c^2$。"
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/2"));
    assert_eq!(assert_active_block(&rt, 5, strings::BLOCK_MATH), math);

    // Image alt and [TOC] source matches activate their standard blocks.
    set_query(&mut rt, "核心示意");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(assert_active_block(&rt, 6, strings::BLOCK_IMAGE), image);
    set_query(&mut rt, "[TOC]");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), toc);

    // Matches inside custom blocks close the standard inline editor, scroll/mount the custom
    // block, keep the panel alive and allow replacement through the shared source.
    let main = rt
        .find_by_role("main", strings::PREVIEW_MAIN)
        .expect("preview main scroll region");
    set_query(&mut rt, "折叠正文");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(
        block_editor(&rt).is_none(),
        "custom match opens no inline block"
    );
    let fold_source_button = rt
        .find_by_role("button", &strings::custom_source_label(2, strings::FOLD))
        .expect("fold custom block source button");
    assert!(fold_source_button.focusable);
    assert!(
        fold_source_button.rect[1] >= main.rect[1] - 0.5
            && rect_bottom(fold_source_button.rect) <= rect_bottom(main.rect) + 0.5,
        "custom block match scrolls the fold block into the preview viewport: button={:?} main={:?}",
        fold_source_button.rect,
        main.rect
    );
    assert!(has_text_containing(&rt.elements(), "折叠正文"));
    set_replacement(&mut rt, "折叠更新");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(
        has_text_containing(&rt.elements(), "折叠更新"),
        "fold custom block live re-renders the replacement"
    );
    assert_eq!(
        root.read_text("note.md"),
        source,
        "custom replace stays debounced"
    );
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        source.replace("折叠正文", "折叠更新"),
        "fold custom block replaced and re-rendered"
    );

    set_query(&mut rt, "fn main");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(block_editor(&rt).is_none());
    let code_source_button = rt
        .find_by_role(
            "button",
            &strings::custom_source_label(3, strings::BLOCK_CODE),
        )
        .expect("code custom block source button");
    assert!(code_source_button.focusable);
    assert!(
        code_source_button.rect[1] >= main.rect[1] - 0.5
            && rect_bottom(code_source_button.rect) <= rect_bottom(main.rect) + 0.5,
        "custom block match scrolls the enhanced code block into the preview viewport: button={:?} main={:?}",
        code_source_button.rect,
        main.rect
    );
    set_replacement(&mut rt, "fn run");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert!(has_text_containing(&rt.elements(), "fn run() {}"));
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        source
            .replace("折叠正文", "折叠更新")
            .replace("fn main", "fn run")
    );

    // A tabs source match also locates and replaces without opening inline editing.
    set_query(&mut rt, "标签内容");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(block_editor(&rt).is_none());
    let tabs_source_button = rt
        .find_by_role("button", &strings::custom_source_label(1, strings::TABLIST))
        .expect("tabs custom block source button");
    assert!(tabs_source_button.focusable);
    assert!(
        tabs_source_button.rect[1] >= main.rect[1] - 0.5
            && rect_bottom(tabs_source_button.rect) <= rect_bottom(main.rect) + 0.5,
        "custom block match scrolls the tabs block into the preview viewport: button={:?} main={:?}",
        tabs_source_button.rect,
        main.rect
    );
    assert!(has_text_containing(&rt.elements(), "标签内容"));
    set_replacement(&mut rt, "标签新内容");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert!(
        has_text_containing(&rt.elements(), "标签新内容"),
        "tabs custom block live re-renders the replacement"
    );
    advance(&mut rt, 0.8);
    assert!(
        root.read_text("note.md").contains("标签新内容"),
        "tabs source match replacement writes back"
    );
}

#[test]
fn preview_find_replaces_current_and_all_live_with_disk_writeback_and_undo() {
    let root = TempRoot::new("instant-find-replace");
    let source = "# 标题\n\n第一段 alpha beta\n\n第二段 alpha\n\n- alpha 项\n- 另一项\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第一段 alpha beta"
    );
    set_replacement(&mut rt, "omega");

    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(block_textbox_text(&rt), "第一段 omega beta");
    assert!(has_text_containing(&rt.elements(), "第一段 omega beta"));
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(save_status(&rt), strings::SAVING);
    assert_eq!(root.read_text("note.md"), source, "write is debounced");
    advance(&mut rt, 0.8);
    let after_current = source.replacen("alpha", "omega", 1);
    assert_eq!(root.read_text("note.md"), after_current);
    assert_eq!(save_status(&rt), strings::SAVED);

    // Esc focuses the active block editor with the caret collapsed at the end of the replacement.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("active block editor after replace");
    assert!(editor.focused);
    let caret = preview_textbox_range("第一段 omega beta", "第一段 omega").end;
    assert_eq!(selection_range(&editor), caret..caret);

    // Reopen retains query/replacement; the first remaining match activates its block, and
    // replace-all updates every block live and writes the full source to disk.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "omega");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_PARAGRAPH),
        "第二段 alpha"
    );
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert_eq!(block_textbox_text(&rt), "第二段 omega");
    assert!(has_text_containing(&rt.elements(), "omega 项"));
    assert_eq!(
        root.read_text("note.md"),
        after_current,
        "replace-all is debounced"
    );
    advance(&mut rt, 0.8);
    let after_all = source.replace("alpha", "omega");
    assert_eq!(root.read_text("note.md"), after_all);
    assert_eq!(save_status(&rt), strings::SAVED);

    // Shared undo reverts the replace-all batch as one discrete step, then restores it.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("active block editor before undo");
    assert!(editor.focused);
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "第二段 alpha");
    assert_eq!(
        root.read_text("note.md"),
        source.replacen("alpha", "omega", 1),
        "undo restores the source before replace-all"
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
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "第二段 omega");
    assert_eq!(
        root.read_text("note.md"),
        after_all,
        "redo restores replace-all"
    );

    // A second replace-all with a shorter multi-byte replacement and an active block after
    // earlier edits maps the active list block/selection through length-changing deltas.
    open_find(&mut rt);
    set_query(&mut rt, "omega");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    click_panel_button(&mut rt, strings::FIND_PREV);
    assert_eq!(panel_status(&rt).as_deref(), Some("3/3"));
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_LIST),
        "- omega 项\n- 另一项"
    );
    set_replacement(&mut rt, "新");
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert_eq!(block_textbox_text(&rt), "- 新 项\n- 另一项");
    assert!(has_text_containing(&rt.elements(), "新 项"));
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        after_all.replace("omega", "新"),
        "length-changing cross-block replace-all maps active block and writes back"
    );

    // Esc closes the panel and returns focus to the remapped active block editor with the
    // active selection mapped onto the shorter multi-byte replacement.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("remapped list block editor after replace-all");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range("- 新 项\n- 另一项", "新"),
        "replace-all maps the old match selection onto the replacement bytes"
    );
}

#[test]
fn preview_find_replace_updates_block_structure_without_jumping_to_source() {
    let root = TempRoot::new("instant-find-structure");
    let source = "# 标题\n\n第一段 alpha\n\n第二段 alpha\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "第二段");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_PARAGRAPH),
        "第二段 alpha"
    );
    set_replacement(&mut rt, "# 改标题");

    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "structural replacement stays in instant preview, not full-page source"
    );
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_HEADING),
        "# 改标题 alpha",
        "block kind updates immediately after re-parsing"
    );
    assert!(has_text_containing(&rt.elements(), "改标题 alpha"));
    advance(&mut rt, 0.8);
    let expected = source.replace("第二段", "# 改标题");
    assert_eq!(root.read_text("note.md"), expected);

    // The shared undo restores the paragraph structure and source bytes.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("active heading editor")
            .focused
    );
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(block_textbox_text(&rt), "第二段 alpha");
    assert_eq!(root.read_text("note.md"), source);
}

#[test]
fn preview_find_replace_failure_keeps_draft_retries_and_blocks_navigation() {
    let root = TempRoot::new("instant-find-failure");
    let source = "alpha beta alpha\n\n第二段 alpha\n";
    root.file("note.md", source);
    let (mut rt, writable) = launch_with_local(root.path());
    writable.set_writable(true);
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    set_replacement(&mut rt, "omega");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));

    writable.set_writable(false);
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    let draft = "omega beta omega\n\n第二段 omega\n";
    assert_eq!(block_textbox_text(&rt), "omega beta omega");
    assert!(has_text_containing(&rt.elements(), "omega beta omega"));
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(
        root.read_text("note.md"),
        source,
        "failed write keeps disk bytes"
    );
    assert_eq!(
        block_textbox_text(&rt),
        "omega beta omega",
        "draft stays in memory"
    );
    let retry = rt
        .find_by_role("button", strings::RETRY_SAVE)
        .expect("retry save affordance");
    assert!(retry.focusable);

    // Back is refused while the flush keeps failing; the preview draft and retry stay put.
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(block_textbox_text(&rt), "omega beta omega");
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert_eq!(root.read_text("note.md"), source);

    // Restoring writability and retrying saves the draft and unblocks navigation.
    writable.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.3);
    assert_eq!(save_status(&rt), strings::SAVED);
    assert_eq!(root.read_text("note.md"), draft);
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
}

#[test]
fn preview_find_mode_switch_reading_and_reset_rules() {
    let root = TempRoot::new("instant-find-reset");
    root.file("one.md", "Alpha alpha ALPHA\n\n第二段 alpha\n");
    root.file("two.md", "另一个 alpha 笔记\n");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "one.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    set_replacement(&mut rt, "字");
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));

    // Entering reading mode closes/hides the panel and all editing entry points; it is read-only.
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
    assert!(rt.find_by_role("button", strings::FIND).is_err());
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(block_editor(&rt).is_none());
    let before = root.read_text("one.md");
    type_text(&mut rt, "X");
    advance(&mut rt, 0.3);
    assert_eq!(root.read_text("one.md"), before);
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("button", strings::FIND).is_ok());
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());

    // Reading exit retains query/replacement/case; reopening find reveals with case still active.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "字");
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/2"),
        "case-sensitive mode retained across reading mode"
    );

    // Switching to Source closes the panel but retains query/replacement/case for the document.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("Source editor")
            .focused
    );
    tap_button(&mut rt, strings::FIND);
    panel(&rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "字");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));

    // Returning to preview closes the panel and retains state across the source/preview switch.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(rt.find_by_role("button", strings::FIND).is_ok());
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "字");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));

    // Back to the library resets query/replacement/case; opening another note starts fresh.
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    open_doc(&mut rt, "two.md");
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "");
    assert!(panel_status(&rt).is_none());
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/1"),
        "case-insensitive default restored on a freshly opened note"
    );
    assert_eq!(
        assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH),
        "另一个 alpha 笔记"
    );
    tap_button(&mut rt, strings::BACK);
    open_doc(&mut rt, "one.md");
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "");
    assert!(panel_status(&rt).is_none());
}

#[test]
fn preview_find_locates_virtualized_long_document_blocks_and_wraps() {
    let root = TempRoot::new("instant-find-virtual");
    let mut source = String::new();
    for index in 0..140usize {
        source.push_str(&format!(
            "## 第 {index:03} 节\n\n这是第 {index:03} 段普通正文内容。\n\n"
        ));
        if index == 5 {
            source.push_str("近端目标 远端标记XYZ 段落。\n\n");
        }
        if index == 130 {
            source.push_str("远端目标 远端标记XYZ 段落。\n\n");
        }
    }
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");
    // 140*2 standard blocks plus two inserted paragraphs exceed the 256-slot virtualization
    // threshold, so initially only a bounded window of articles is mounted.
    let initial_articles = rt
        .elements()
        .into_iter()
        .filter(|element| !element.exiting && element.role == "article")
        .count();
    assert!(
        initial_articles > 0 && initial_articles < 120,
        "long preview starts virtualized with a bounded mount window: {initial_articles}"
    );
    assert!(!has_text_containing(&rt.elements(), "远端目标"));

    open_find(&mut rt);
    set_query(&mut rt, "远端标记XYZ");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 13, strings::BLOCK_PARAGRAPH),
        "近端目标 远端标记XYZ 段落。"
    );
    let main = rt
        .find_by_role("main", strings::PREVIEW_MAIN)
        .expect("preview main scroll region");
    let near_editor = block_editor(&rt).expect("near active editor");
    assert!(
        near_editor.rect[1] >= main.rect[1] - 0.5
            && rect_bottom(near_editor.rect) <= rect_bottom(main.rect) + 0.5,
        "the first match block is scrolled into the visible main region: editor={:?} main={:?}",
        near_editor.rect,
        main.rect
    );

    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/2"));
    assert_eq!(
        assert_active_block(&rt, 264, strings::BLOCK_PARAGRAPH),
        "远端目标 远端标记XYZ 段落。"
    );
    let far_editor = block_editor(&rt).expect("far active editor mounted");
    assert!(
        far_editor.rect[1] >= main.rect[1] - 0.5
            && rect_bottom(far_editor.rect) <= rect_bottom(main.rect) + 0.5,
        "the far match block is scrolled into the visible main region: editor={:?} main={:?}",
        far_editor.rect,
        main.rect
    );
    let mounted_articles = rt
        .elements()
        .into_iter()
        .filter(|element| !element.exiting && element.role == "article")
        .count();
    assert!(
        mounted_articles < 120,
        "jumping across the long document keeps the mount window bounded: {mounted_articles}"
    );

    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 13, strings::BLOCK_PARAGRAPH),
        "近端目标 远端标记XYZ 段落。",
        "next wraps from the far match back to the first"
    );
}

#[test]
fn preview_find_panel_fits_small_viewports_keyboard_safe_areas_and_a11y() {
    for (viewport, keyboard) in [((390.0, 844.0), 260.0), ((360.0, 640.0), 240.0)] {
        for font_size in [FontSize::Standard, FontSize::ExtraLarge] {
            let safe_area = [24.0_f32, 12.0, 16.0, 12.0];
            let root = TempRoot::new(&format!(
                "instant-find-geom-{}-{}-{}",
                viewport.0,
                viewport.1,
                font_size.as_str()
            ));
            root.file(
                "note.md",
                "# 标题\n\n小屏正文 alpha 段落。\n\n- 列表 alpha 项\n\n尾段结束。\n",
            );
            let mut rt = launch_in_viewport(root.path(), viewport);
            open_doc(&mut rt, "note.md");
            rt.update(move |s, _| s.set_font_size(font_size));
            rt.set_safe_area(safe_area);
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.2);
            let visible_bottom = viewport.1 - safe_area[2].max(keyboard);
            let left = safe_area[3];
            let right = viewport.0 - safe_area[1];

            open_find(&mut rt);
            set_query(&mut rt, "alpha");
            assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
            assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);

            let topbar = rt
                .find_by_role("navigation", strings::DOC_NAV)
                .expect("preview top bar");
            assert!(
                topbar.rect[0] >= left - 0.5 && topbar.rect[0] + topbar.rect[2] <= right + 0.5,
                "top bar with 查找 fits horizontal safe area at {viewport:?}: {:?}",
                topbar.rect
            );
            let panel_el = panel(&rt);
            assert!(
                panel_el.rect[0] >= left - 0.5
                    && panel_el.rect[0] + panel_el.rect[2] <= right + 0.5,
                "find panel fits horizontal safe area at {viewport:?}: {:?}",
                panel_el.rect
            );
            assert!(
                panel_el.rect[1] >= rect_bottom(topbar.rect) - 0.5,
                "find panel stays below top bar at {viewport:?}: panel={:?} topbar={:?}",
                panel_el.rect,
                topbar.rect
            );
            assert!(
                rect_bottom(panel_el.rect) <= visible_bottom + 0.5,
                "find panel stays above keyboard at {viewport:?}: {:?} visible_bottom={visible_bottom}",
                panel_el.rect
            );
            let main = rt
                .find_by_role("main", strings::PREVIEW_MAIN)
                .expect("preview main scroll region");
            assert!(
                main.rect[1] >= rect_bottom(panel_el.rect) - 0.5,
                "preview document region starts below the find panel at {viewport:?}"
            );
            assert!(
                rect_bottom(main.rect) <= visible_bottom + 0.5,
                "preview document region ends above the keyboard at {viewport:?}: {:?}",
                main.rect
            );
            let card = rt
                .find_by_role("group", &active_label(2, strings::BLOCK_PARAGRAPH))
                .expect("active block card");
            assert!(
                card.rect[0] >= left - 0.5 && card.rect[0] + card.rect[2] <= right + 0.5,
                "active block card fits horizontal safe area at {viewport:?}: {:?}",
                card.rect
            );
            let editor = block_editor(&rt).expect("active inline block editor");
            assert!(
                editor.rect[0] >= left - 0.5 && editor.rect[0] + editor.rect[2] <= right + 0.5,
                "inline editor fits horizontal safe area at {viewport:?}: {:?}",
                editor.rect
            );
            assert!(
                editor.rect[1] >= main.rect[1] - 0.5
                    && rect_bottom(editor.rect) <= visible_bottom + 0.5,
                "inline editor is not clipped above the keyboard at {viewport:?}: editor={:?} main={:?} visible_bottom={visible_bottom}",
                editor.rect,
                main.rect
            );
            assert!(
                rt.find_by_role("button", strings::BLOCK_DONE).is_ok(),
                "active block controls stay reachable at {viewport:?}"
            );
            assert_a11y_clean(
                &rt,
                &format!(
                    "instant-find-geom-{}-{}-{}",
                    viewport.0,
                    viewport.1,
                    font_size.as_str()
                ),
            );

            // Closing the panel restores the document region to the full visible height and returns
            // focus to the active inline editor.
            press_key(&mut rt, Key::Escape);
            advance(&mut rt, 0.3);
            assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
            let editor = rt
                .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .expect("active editor focused after close");
            assert!(editor.focused);
            let main = rt
                .find_by_role("main", strings::PREVIEW_MAIN)
                .expect("preview main after close");
            assert!(
                rect_bottom(main.rect) <= visible_bottom + 0.5,
                "preview main stays inside keyboard budget after closing find"
            );
        }
    }

    // Both light and dark themes keep panel/button palette tokens and pass the accessibility
    // audit while the preview find panel is open with matches and with zero matches.
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new(&format!("instant-find-a11y-{theme}"));
        root.file("note.md", "# 标题\n\nAlpha alpha ALPHA\n\n尾段。\n");
        let mut rt = launch_local(root.path(), dark);
        open_card(&mut rt, "note.md");
        assert_a11y_clean(&rt, &format!("instant-find-preview-{theme}"));
        let find_button = rt
            .find_by_role("button", strings::FIND)
            .expect("preview 查找 button");
        assert!(find_button.focusable);
        open_find(&mut rt);
        let search = panel(&rt);
        let palette = StudyPalette::for_theme(dark);
        assert_eq!(
            search.fill, palette.paper,
            "{theme}: find panel uses the theme paper token"
        );
        assert_eq!(
            search.border_color,
            Some(palette.border),
            "{theme}: find panel uses the theme border token"
        );
        assert_eq!(
            find_button.fill, palette.paper,
            "{theme}: 查找 button uses the theme paper token"
        );
        assert_eq!(
            find_button.border_color,
            Some(palette.border),
            "{theme}: 查找 button uses the theme border token"
        );
        assert_a11y_clean(&rt, &format!("instant-find-open-{theme}"));
        set_query(&mut rt, "alpha");
        assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
        assert_a11y_clean(&rt, &format!("instant-find-matches-{theme}"));
        for label in [strings::FIND_QUERY_LABEL, strings::FIND_REPLACE_LABEL] {
            let input = rt
                .find_by_role("textbox", label)
                .unwrap_or_else(|err| panic!("{theme}: find input {label}: {err}"));
            assert!(input.focusable);
            assert_eq!(input.accessible_name.as_deref(), Some(label));
        }
        for name in [
            strings::FIND_PREV,
            strings::FIND_NEXT,
            strings::FIND_CLOSE,
            strings::FIND_REPLACE,
            strings::FIND_REPLACE_ALL,
        ] {
            let button = rt
                .find_by_role_in(&search.path, "button", name)
                .unwrap_or_else(|err| panic!("{theme}: find button {name}: {err}"));
            assert_eq!(button.role, "button");
            assert_eq!(button.accessible_name.as_deref(), Some(name));
        }
        let case = case_switch(&rt);
        assert!(case.focusable);
        assert_eq!(case.accessible_name.as_deref(), Some(strings::FIND_CASE));
        assert!(has_text(&rt.elements(), strings::FIND_CASE_GLYPH));
        set_query(&mut rt, "zzz");
        assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
        assert_a11y_clean(&rt, &format!("instant-find-no-match-{theme}"));
        assert!(panel_button(&rt, strings::FIND_REPLACE).disabled);
        assert!(panel_button(&rt, strings::FIND_REPLACE_ALL).disabled);
    }
}

fn focused_name(rt: &rune::Runtime<State>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|element| element.focused)
        .and_then(|element| element.accessible_name)
}

#[test]
fn preview_find_replace_current_remaps_only_the_replaced_match() {
    let root = TempRoot::new("instant-find-replace-current-map");
    let source = "# 标题\n\n第一段 alpha\n\n第二段 alpha\n\n尾段无匹配\n\n第三段 alpha\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第一段 alpha"
    );

    // Wrap backwards to the last match, then click an unrelated middle block as the active block
    // while the panel stays open. Replace-current edits only the match in block 5; the unreplaced
    // matches in blocks 2/3 must not shift the active block/selection.
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("3/3"));
    assert_eq!(
        assert_active_block(&rt, 5, strings::BLOCK_PARAGRAPH),
        "第三段 alpha"
    );
    rt.click_by_role(
        "article",
        &strings::edit_block_label(4, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.2);
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_PARAGRAPH),
        "尾段无匹配"
    );
    set_replacement(&mut rt, "X");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_PARAGRAPH),
        "尾段无匹配"
    );
    advance(&mut rt, 0.8);
    let after_short = {
        let mut expected = source.to_owned();
        let start = expected.rfind("alpha").unwrap();
        expected.replace_range(start..start + "alpha".len(), "X");
        expected
    };
    assert_eq!(root.read_text("note.md"), after_short);
    assert!(has_text_containing(&rt.elements(), "第三段 X"));
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("active middle block after replace-current");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        "尾段无匹配".len().."尾段无匹配".len(),
        "active block caret is preserved after an unrelated replace-current"
    );

    // Reopen find (retained query reveals the first remaining match in block 2), click the
    // middle block again, and replace-current with a longer replacement. The active block is
    // after the current match and after the other unreplaced match in block 3; only the replaced
    // match's delta may shift it.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    rt.click_by_role(
        "article",
        &strings::edit_block_label(4, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.2);
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_PARAGRAPH),
        "尾段无匹配"
    );
    set_replacement(&mut rt, "LONGER_ALPHA");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_PARAGRAPH),
        "尾段无匹配"
    );
    assert!(has_text_containing(&rt.elements(), "第一段 LONGER_ALPHA"));
    advance(&mut rt, 0.8);
    let after_long = after_short.replacen("alpha", "LONGER_ALPHA", 1);
    assert_eq!(root.read_text("note.md"), after_long);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("active middle block after longer replace-current");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        "尾段无匹配".len().."尾段无匹配".len()
    );
}

#[test]
fn preview_find_cross_block_replace_all_reparses_block_kinds_live() {
    let root = TempRoot::new("instant-find-cross-structure");
    let source = "# 标题\n\n第一段 一\n\n第一段 二\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "第一段");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第一段 一"
    );
    set_replacement(&mut rt, "## 二级");
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "cross-block replace-all stays in instant preview"
    );
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_HEADING),
        "## 二级 一",
        "the active matched block re-parses into a heading"
    );
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(3, strings::BLOCK_HEADING),
        )
        .is_ok(),
        "the second matched block re-renders as a heading too"
    );
    assert!(
        rt.find_by_role(
            "article",
            &strings::edit_block_label(4, strings::BLOCK_PARAGRAPH),
        )
        .is_ok(),
        "the unmatched trailing block keeps its paragraph kind"
    );
    assert!(has_text_containing(&rt.elements(), "二级 二"));
    advance(&mut rt, 0.8);
    let expected = source.replace("第一段", "## 二级");
    assert_eq!(root.read_text("note.md"), expected);

    // Esc focuses the active heading editor; its selection maps onto the replacement text.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    let editor = block_editor(&rt).expect("remapped active heading editor");
    assert!(editor.focused);
    assert_eq!(
        selection_range(&editor),
        preview_textbox_range("## 二级 一", "## 二级"),
        "the active match selection maps onto its replacement"
    );

    // Shared undo restores both matched paragraph blocks and the exact bytes.
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), source);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第一段 一"
    );
}

#[test]
fn preview_find_custom_block_replace_all_remaps_source_anchor() {
    let root = TempRoot::new("instant-find-custom-anchor");
    let source =
        "前缀 alpha 段\n\n<!-- tabs -->\n# | 甲\n标签 alpha 内容\n<!-- /tabs -->\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/2"));
    assert!(
        block_editor(&rt).is_none(),
        "custom tabs match closes the standard inline editor"
    );
    let tabs_button = rt
        .find_by_role("button", &strings::custom_source_label(1, strings::TABLIST))
        .expect("tabs custom block source button");
    assert!(tabs_button.focusable);
    set_replacement(&mut rt, "A");
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    let new_source = source.replace("alpha", "A");
    assert!(has_text_containing(&rt.elements(), "标签 A 内容"));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), new_source);

    // With no active standard block, Source positioning uses the custom-block match anchor; it
    // must be remapped through the replacements instead of keeping the stale pre-replace offset.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("Source editor");
    assert!(editor.focused);
    assert_eq!(editor.text.as_deref(), Some(new_source.as_str()));
    let expected = new_source.rfind('A').expect("custom replacement start");
    assert_eq!(
        selection_range(&editor),
        expected..expected,
        "Source caret lands on the remapped custom-block replacement start"
    );
}

#[test]
fn preview_find_open_settles_pending_inline_edit_and_ime_without_losing_bytes() {
    let root = TempRoot::new("instant-find-settle");
    let source = "# 标题\n\n原段落。\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    rt.click_by_role(
        "article",
        &strings::edit_block_label(2, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.15);
    assert_eq!(block_textbox_text(&rt), "原段落。");
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.05);
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "原段落。甲日本語");
    assert_eq!(
        root.read_text("note.md"),
        source,
        "pending inline edit is not on disk yet"
    );

    open_find(&mut rt);
    assert!(
        rt.find_by_role("textbox", strings::FIND_QUERY_LABEL)
            .expect("labelled find query")
            .focused
    );
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        block_textbox_text(&rt),
        "原段落。甲日本語",
        "opening find commits pending local text/IME without losing bytes"
    );
    set_query(&mut rt, "日本語");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH);
    assert!(has_text_containing(&rt.elements(), "原段落。甲日本語"));
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n原段落。甲日本語\n\n尾段\n"
    );
}

#[test]
fn preview_find_panel_keyboard_tab_order_activation_and_focus_return() {
    let root = TempRoot::new("instant-find-keyboard");
    let source = "Alpha alpha\n\n尾段\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Tab from idle preview to 「查找」, open with Enter; with no active block Esc returns focus to
    // the 「查找」 button.
    let mut reached = false;
    for _ in 0..12 {
        press_key(&mut rt, Key::Tab);
        advance(&mut rt, 0.05);
        if focused_name(&rt).as_deref() == Some(strings::FIND) {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the preview 查找 button");
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    panel(&rt);
    assert_eq!(
        focused_name(&rt).as_deref(),
        Some(strings::FIND_QUERY_LABEL)
    );
    assert!(block_editor(&rt).is_none());
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert_eq!(
        focused_name(&rt).as_deref(),
        Some(strings::FIND),
        "Esc with no active block returns focus to 查找"
    );

    // Keyboard-open again, type a query, then Tab through the panel controls in visual order.
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    panel(&rt);
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert_active_block(&rt, 1, strings::BLOCK_PARAGRAPH);
    for expected in [
        strings::FIND_PREV,
        strings::FIND_NEXT,
        strings::FIND_CASE,
        strings::FIND_CLOSE,
        strings::FIND_REPLACE_LABEL,
        strings::FIND_REPLACE,
        strings::FIND_REPLACE_ALL,
    ] {
        press_key(&mut rt, Key::Tab);
        advance(&mut rt, 0.05);
        assert_eq!(
            focused_name(&rt).as_deref(),
            Some(expected),
            "find panel Tab order"
        );
    }

    // Reopen with keyboard focus on 查找 so the tab-order checks below start from the query field.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(block_editor(&rt).expect("active editor after Esc").focused);
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));

    // Previous / next / Aa switch activate with Enter and expose checked state.
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(focused_name(&rt).as_deref(), Some(strings::FIND_PREV));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/2"));
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(focused_name(&rt).as_deref(), Some(strings::FIND_NEXT));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(focused_name(&rt).as_deref(), Some(strings::FIND_CASE));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(
        a11y_states_for(&rt, "switch", strings::FIND_CASE)
            .expect("case switch states")
            .iter()
            .any(|state| state == "checked"),
        "Aa switch exposes checked state after keyboard toggle"
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    assert!(
        !a11y_states_for(&rt, "switch", strings::FIND_CASE)
            .expect("case switch states")
            .iter()
            .any(|state| state == "checked"),
        "Aa switch exposes unchecked state after second keyboard toggle"
    );

    // Close button activates with Enter and returns focus to the active block editor.
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(focused_name(&rt).as_deref(), Some(strings::FIND_CLOSE));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        block_editor(&rt)
            .expect("active editor focused after close button")
            .focused
    );

    // Reopen, Tab to the replacement field, then activate 替换 current and 全部替换 via Enter.
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    for expected in [
        strings::FIND_PREV,
        strings::FIND_NEXT,
        strings::FIND_CASE,
        strings::FIND_CLOSE,
        strings::FIND_REPLACE_LABEL,
    ] {
        press_key(&mut rt, Key::Tab);
        advance(&mut rt, 0.05);
        assert_eq!(focused_name(&rt).as_deref(), Some(expected));
    }
    type_text(&mut rt, "omega");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "omega");
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(focused_name(&rt).as_deref(), Some(strings::FIND_REPLACE));
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert_eq!(block_textbox_text(&rt), "omega alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(has_text_containing(&rt.elements(), "omega alpha"));
    press_key(&mut rt, Key::Tab);
    advance(&mut rt, 0.05);
    assert_eq!(
        focused_name(&rt).as_deref(),
        Some(strings::FIND_REPLACE_ALL)
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert_eq!(block_textbox_text(&rt), "omega omega");
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "omega omega\n\n尾段\n");

    // Esc closes from the panel and returns focus to the active block editor.
    focus_textbox(&mut rt, strings::FIND_QUERY_LABEL);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        block_editor(&rt)
            .expect("active editor focused after final Esc")
            .focused
    );
}

#[test]
fn preview_find_replace_current_and_custom_failures_keep_draft_retry_and_block_navigation() {
    let root = TempRoot::new("instant-find-current-failure");
    let source = "alpha beta\n\n尾段\n";
    let custom_source = "# 标题\n\n<!-- fold -->\n**摘要**\n\n折叠正文\n<!-- /fold -->\n\n尾段\n";
    root.file("one.md", source);
    root.file("two.md", custom_source);
    let (mut rt, writable) = launch_with_local(root.path());
    writable.set_writable(true);
    open_doc(&mut rt, "one.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    set_replacement(&mut rt, "omega");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    writable.set_writable(false);
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(block_textbox_text(&rt), "omega beta");
    assert!(has_text_containing(&rt.elements(), "omega beta"));
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(root.read_text("one.md"), source);
    assert_eq!(block_textbox_text(&rt), "omega beta");
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE)
            .expect("retry save affordance")
            .focusable
    );
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(block_textbox_text(&rt), "omega beta");
    assert_eq!(root.read_text("one.md"), source);
    writable.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.3);
    assert_eq!(save_status(&rt), strings::SAVED);
    assert_eq!(root.read_text("one.md"), "omega beta\n\n尾段\n");
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());

    // Custom-block replace failure also keeps the live-rendered draft, retry path and Back block.
    open_doc(&mut rt, "two.md");
    open_find(&mut rt);
    set_query(&mut rt, "折叠正文");
    set_replacement(&mut rt, "折叠更新");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    writable.set_writable(false);
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(block_editor(&rt).is_none());
    assert!(has_text_containing(&rt.elements(), "折叠更新"));
    advance(&mut rt, 0.8);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(root.read_text("two.md"), custom_source);
    assert!(has_text_containing(&rt.elements(), "折叠更新"));
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE)
            .expect("custom retry save affordance")
            .focusable
    );
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(root.read_text("two.md"), custom_source);
    assert!(has_text_containing(&rt.elements(), "折叠更新"));
    writable.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.3);
    assert_eq!(save_status(&rt), strings::SAVED);
    assert_eq!(
        root.read_text("two.md"),
        custom_source.replace("折叠正文", "折叠更新")
    );
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
}

#[test]
fn preview_find_crlf_bom_matches_and_replace_preserve_exact_bytes() {
    let root = TempRoot::new("instant-find-crlf-bom");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    let source = "# 标题\r\n\r\n第一段 alpha\r\n\r\n第二段 beta\r\n\r\n尾段\r\n";
    bytes.extend_from_slice(source.as_bytes());
    root.write_bytes("crlf.md", &bytes);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "crlf.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "第一段 alpha"
    );
    set_replacement(&mut rt, "甲乙");
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert!(has_text_containing(&rt.elements(), "第一段 甲乙"));
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    let mut expected = vec![0xEF, 0xBB, 0xBF];
    expected.extend_from_slice(
        "# 标题\r\n\r\n第一段 甲乙\r\n\r\n第二段 beta\r\n\r\n尾段\r\n".as_bytes(),
    );
    assert_eq!(
        root.bytes("crlf.md"),
        expected,
        "BOM and CRLF line endings stay exact across preview replace"
    );

    // A whitespace-only query matches literal spaces across blocks without changing bytes.
    set_query(&mut rt, " ");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    assert_eq!(
        assert_active_block(&rt, 1, strings::BLOCK_HEADING),
        "# 标题"
    );
    assert_eq!(root.bytes("crlf.md"), expected);
}
