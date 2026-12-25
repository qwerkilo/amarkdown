//! P1 阅读与导航: document statistics (字数 / 字符数 / 段落数) through the single headless Rune
//! app seam: outline sheet summary, preview meta row, and live updates after edits.

mod common;

use common::*;

use amarkdown::strings;

fn open_outline(rt: &mut rune::Runtime<amarkdown::State>) {
    let key = if rt.state.screen == amarkdown::app::Screen::Edit {
        "edit-outline"
    } else {
        "nav-outline"
    };
    rt.click(key);
    advance(rt, 0.35);
    rt.find_by_role("dialog", strings::OUTLINE)
        .expect("outline sheet open");
}

fn stat_value(rt: &rune::Runtime<amarkdown::State>, key: &str) -> String {
    let full = format!("outline-stat-{key}-value");
    let elements = rt.elements();
    let element = elements
        .into_iter()
        .find(|element| !element.exiting && element.key.as_deref() == Some(full.as_str()))
        .unwrap_or_else(|| panic!("no stat value with key {full}"));
    element.text.unwrap_or_default()
}

fn assert_stats(
    rt: &rune::Runtime<amarkdown::State>,
    words: &str,
    chars: &str,
    chars_no_spaces: &str,
    paragraphs: &str,
) {
    for (key, label, expected) in [
        ("words", strings::STATS_WORDS, words),
        ("chars", strings::STATS_CHARS, chars),
        (
            "chars-no-spaces",
            strings::STATS_CHARS_NO_SPACES,
            chars_no_spaces,
        ),
        ("paragraphs", strings::STATS_PARAGRAPHS, paragraphs),
    ] {
        assert_eq!(stat_value(rt, key), expected, "stat {key} value");
        let label_key = format!("outline-stat-{key}-label");
        let elements = rt.elements();
        let label_el = elements
            .into_iter()
            .find(|element| !element.exiting && element.key.as_deref() == Some(label_key.as_str()))
            .unwrap_or_else(|| panic!("no stat label for {key}"));
        assert_eq!(label_el.text.as_deref(), Some(label), "stat {key} label");
        let group_key = format!("outline-stat-{key}");
        let elements = rt.elements();
        let group = elements
            .into_iter()
            .find(|element| !element.exiting && element.key.as_deref() == Some(group_key.as_str()))
            .unwrap_or_else(|| panic!("no stat group for {key}"));
        assert_eq!(
            group.accessible_name.as_deref(),
            Some(strings::stat_entry(label, expected).as_str()),
            "stat {key} accessible name combines label and value"
        );
    }
}

#[test]
fn stats_summary_and_preview_meta_update_after_typing_and_replace_all() {
    let root = TempRoot::new("stats");
    let source = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Preview meta row appends the compact word count.
    let expected_meta = format!(
        "note.md · {} · 12 字",
        strings::size_label(source.len() as u64)
    );
    let elements = rt.elements();
    let meta = by_key(&elements, "preview-meta-info");
    assert_eq!(
        meta.text.as_deref(),
        Some(expected_meta.as_str()),
        "preview meta shows path, size and 字 count"
    );

    // Outline sheet top summary shows all four statistics above the heading list.
    open_outline(&mut rt);
    let elements = rt.elements();
    let stats_box = by_key(&elements, "outline-stats").clone();
    let list = by_key(&elements, "outline-list").clone();
    assert!(
        stats_box.rect[1] + stats_box.rect[3] <= list.rect[1] + 0.5,
        "stats summary sits above the heading list: stats={:?} list={:?}",
        stats_box.rect,
        list.rect
    );
    assert_stats(&rt, "12", "30", "21", "3");
    press_key(&mut rt, rune::Key::Escape);
    advance(&mut rt, 0.35);

    // Edit: typing appends a line in the same paragraph block; stats update live.
    tap(&mut rt, "edit-fab");
    rt.state.session.set_caret(rt.state.session.source().len());
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, " 新增");
    advance(&mut rt, 0.1);
    let after_type = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n 新增";
    assert_eq!(rt.state.session.source(), after_type);
    open_outline(&mut rt);
    assert_stats(&rt, "14", "33", "23", "3");
    rt.click_by_role("button", strings::CLOSE);
    advance(&mut rt, 0.35);

    // Replace all "新增" -> "甲乙丙" updates source, stats and preview meta.
    tap(&mut rt, "edit-find");
    type_text(&mut rt, "新增");
    advance(&mut rt, 0.1);
    rt.focus_by_role("textbox", strings::FIND_REPLACE_LABEL);
    advance(&mut rt, 0.05);
    type_text(&mut rt, "甲乙丙");
    advance(&mut rt, 0.1);
    rt.click("find-replace-all");
    advance(&mut rt, 0.15);
    let after_replace = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n 甲乙丙";
    assert_eq!(rt.state.session.source(), after_replace);

    open_outline(&mut rt);
    assert_stats(&rt, "15", "34", "24", "3");
    press_key(&mut rt, rune::Key::Escape);
    advance(&mut rt, 0.35);

    // Autosave persisted the replacement and preview meta reflects the new counts (15 字).
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), after_replace);
    tap(&mut rt, "preview-fab");
    assert_eq!(rt.state.screen, amarkdown::app::Screen::Preview);
    let expected_meta = format!(
        "note.md · {} · 15 字",
        strings::size_label(after_replace.len() as u64)
    );
    let elements = rt.elements();
    let meta = by_key(&elements, "preview-meta-info");
    assert_eq!(meta.text.as_deref(), Some(expected_meta.as_str()));
}

#[test]
fn stats_handle_empty_documents_symbols_whitespace_only_lines_and_cjk_runs() {
    // Empty document: all zero.
    let empty = TempRoot::new("stats-empty");
    empty.file("empty.md", "");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "empty.md");
    let elements = rt.elements();
    let meta = by_key(&elements, "preview-meta-info");
    assert_eq!(meta.text.as_deref(), Some("empty.md · 0 B · 0 字"));
    open_outline(&mut rt);
    assert_stats(&rt, "0", "0", "0", "0");
    assert!(has_text(&rt.elements(), strings::OUTLINE_EMPTY));

    // CJK chars count individually; runs of alphabetic/numeric chars count once; symbols and
    // underscores split runs and count 0.
    let token = TempRoot::new("stats-tokens");
    token.file("token.md", "abc中文123 def_456\n");
    let mut rt = launch_in(token.path());
    open_doc(&mut rt, "token.md");
    let elements = rt.elements();
    let meta = by_key(&elements, "preview-meta-info");
    assert!(
        meta.text
            .as_deref()
            .is_some_and(|text| text.ends_with(" · 6 字")),
        "token doc words: {:?}",
        meta.text
    );
    open_outline(&mut rt);
    assert_stats(&rt, "6", "17", "15", "1");

    // Whitespace-only lines are blank separators; adjacent non-blank lines form one paragraph.
    let blocks = TempRoot::new("stats-paragraphs");
    blocks.file("blocks.md", "alpha\n   \n\nbeta\ngamma\n");
    let mut rt = launch_in(blocks.path());
    open_doc(&mut rt, "blocks.md");
    open_outline(&mut rt);
    assert_stats(&rt, "3", "22", "14", "2");
}
