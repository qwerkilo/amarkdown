//! P1 阅读与导航: document statistics (字数 / 字符数 / 段落数) through observable labels,
//! accessible names, visible text and geometry at the single headless Rune app seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::strings;
use rune::{Key, Runtime};

fn open_outline(rt: &mut Runtime<State>) {
    tap_button(rt, strings::OUTLINE);
    rt.find_by_role("dialog", strings::OUTLINE)
        .expect("outline sheet dialog");
}

fn assert_stat(rt: &Runtime<State>, label: &str, value: &str) {
    let expected_name = strings::stat_entry(label, value);
    let elements = rt.elements();
    let group = elements
        .iter()
        .find(|element| {
            !element.exiting
                && element.role == "group"
                && element.accessible_name.as_deref() == Some(expected_name.as_str())
        })
        .unwrap_or_else(|| panic!("no stats group named {expected_name:?}"));
    let prefix = format!("{}/", group.path);
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element.path.starts_with(&prefix)
                && element.text.as_deref() == Some(label)
        }),
        "stats group exposes visible label {label:?}"
    );
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element.path.starts_with(&prefix)
                && element.text.as_deref() == Some(value)
        }),
        "stats group exposes visible value {value:?}"
    );
}

fn assert_stats(
    rt: &Runtime<State>,
    words: &str,
    chars: &str,
    chars_no_spaces: &str,
    paragraphs: &str,
) {
    for (label, value) in [
        (strings::STATS_WORDS, words),
        (strings::STATS_CHARS, chars),
        (strings::STATS_CHARS_NO_SPACES, chars_no_spaces),
        (strings::STATS_PARAGRAPHS, paragraphs),
    ] {
        assert_stat(rt, label, value);
    }
}

fn assert_preview_meta(rt: &Runtime<State>, rel_path: &str, bytes: usize, words: usize) {
    let expected = format!(
        "{rel_path} · {} · {}",
        strings::size_label(bytes as u64),
        strings::word_count(words)
    );
    assert!(
        has_text(&rt.elements(), &expected),
        "preview meta row shows {expected:?}"
    );
}

#[test]
fn stats_summary_and_preview_meta_update_after_typing_and_replace_all() {
    let root = TempRoot::new("stats");
    let source = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Preview meta row appends the compact word count.
    assert_preview_meta(&rt, "note.md", source.len(), 12);

    // Outline sheet top summary shows all four statistics above the heading list.
    open_outline(&mut rt);
    let elements = rt.elements();
    let list = elements
        .iter()
        .find(|element| {
            !element.exiting
                && element.role == "list"
                && element.accessible_name.as_deref() == Some(strings::OUTLINE_LIST)
        })
        .expect("outline heading list");
    let summary_groups: Vec<_> = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "group"
                && element.accessible_name.as_deref().is_some_and(|name| {
                    [
                        strings::STATS_WORDS,
                        strings::STATS_CHARS,
                        strings::STATS_CHARS_NO_SPACES,
                        strings::STATS_PARAGRAPHS,
                    ]
                    .iter()
                    .any(|label| name.starts_with(&format!("{label}：")))
                })
        })
        .collect();
    assert_eq!(summary_groups.len(), 4, "four statistics in the summary");
    for group in &summary_groups {
        assert!(
            group.rect[1] + group.rect[3] <= list.rect[1] + 0.5,
            "stats summary sits above the heading list: group={:?} list={:?}",
            group.rect,
            list.rect
        );
    }
    assert_stats(&rt, "12", "30", "21", "3");
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.35);

    // Edit: typing appends a line in the same paragraph block; stats update live.
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, " 新增");
    advance(&mut rt, 0.1);
    let after_type = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n 新增";
    assert_eq!(textbox_text(&rt), after_type);
    open_outline(&mut rt);
    assert_stats(&rt, "14", "33", "23", "3");
    tap_button(&mut rt, strings::CLOSE);

    // Replace all "新增" -> "甲乙丙" updates the source, stats and preview meta.
    tap_button(&mut rt, strings::FIND);
    replace_text_input(&mut rt, strings::FIND_QUERY_LABEL, "新增");
    replace_text_input(&mut rt, strings::FIND_REPLACE_LABEL, "甲乙丙");
    tap_button(&mut rt, strings::FIND_REPLACE_ALL);
    advance(&mut rt, 0.15);
    let after_replace = "# 标题\n\nHello, 世界 123!\n\n第一段\n第二行\n 甲乙丙";
    assert_eq!(textbox_text(&rt), after_replace);

    open_outline(&mut rt);
    assert_stats(&rt, "15", "34", "24", "3");
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.35);

    // Autosave persisted the replacement and the preview meta reflects the new counts.
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), after_replace);
    tap_button(&mut rt, strings::PREVIEW);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    assert_preview_meta(&rt, "note.md", after_replace.len(), 15);
}

#[test]
fn stats_handle_empty_documents_symbols_whitespace_lines_and_cjk_runs() {
    // Empty document: all zero.
    let empty = TempRoot::new("stats-empty");
    empty.file("empty.md", "");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "empty.md");
    assert_preview_meta(&rt, "empty.md", 0, 0);
    open_outline(&mut rt);
    assert_stats(&rt, "0", "0", "0", "0");
    assert!(has_text(&rt.elements(), strings::OUTLINE_EMPTY));
    assert!(
        rt.find_by_role("status", strings::OUTLINE_EMPTY).is_ok(),
        "empty outline status is announced"
    );

    // CJK chars count individually; runs of alphabetic/numeric chars count once; symbols and
    // underscores split runs and count 0.
    let token = TempRoot::new("stats-tokens");
    let token_source = "abc中文123 def_456\n";
    token.file("token.md", token_source);
    let mut rt = launch_in(token.path());
    open_doc(&mut rt, "token.md");
    assert_preview_meta(&rt, "token.md", token_source.len(), 6);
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
