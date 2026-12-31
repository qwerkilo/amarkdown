//! Ticket 02 long-document incremental refresh regression through the single headless app seam:
//! preview, stats, custom block source range, autosave bytes and failed-draft protection stay
//! identical to the full oracle after edits in the middle of a virtualized document.

mod common;

use amarkdown::State;
use amarkdown::stats::DocumentStats;
use amarkdown::strings;
use common::*;
use rune::{Key, Mods, Runtime};

fn long_document() -> String {
    let mut source =
        String::from("# Long Document\n\n```rust title=\"demo.rs\"\nfn demo() {}\n```\n\n");
    for index in 0..160 {
        let marker = match index {
            80 => " needle ",
            120 => " secondtoken ",
            _ => " filler ",
        };
        source.push_str(&format!(
            "## Section {index}\n\nParagraph {index}{marker}text for the long document regression.\n\n"
        ));
    }
    source
}

fn long_document_with_toc() -> String {
    let mut source = String::from(
        "# Long Document\n\n[TOC]\n\n```rust title=\"demo.rs\"\nfn demo() {}\n```\n\n",
    );
    for index in 0..160 {
        let marker = match index {
            80 => " needle ",
            120 => " secondtoken ",
            _ => " filler ",
        };
        source.push_str(&format!(
            "## Section {index}\n\nParagraph {index}{marker}text for the long document regression.\n\n"
        ));
    }
    source
}

fn mounted_articles(rt: &Runtime<State>) -> usize {
    rt.elements()
        .iter()
        .filter(|element| !element.exiting && element.role == "article")
        .count()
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

fn assert_stat(rt: &Runtime<State>, label: &str, value: &str) {
    let expected_name = strings::stat_entry(label, value);
    assert!(
        rt.elements().iter().any(|element| {
            !element.exiting
                && element.role == "group"
                && element.accessible_name.as_deref() == Some(expected_name.as_str())
        }),
        "stats group named {expected_name:?}"
    );
}

fn assert_stats(rt: &Runtime<State>, source: &str) {
    let stats = DocumentStats::from_source(source);
    assert_stat(rt, strings::STATS_WORDS, &stats.words.to_string());
    assert_stat(
        rt,
        strings::STATS_CHARS,
        &stats.chars_with_spaces.to_string(),
    );
    assert_stat(
        rt,
        strings::STATS_CHARS_NO_SPACES,
        &stats.chars_no_spaces.to_string(),
    );
    assert_stat(rt, strings::STATS_PARAGRAPHS, &stats.paragraphs.to_string());
}

fn source_textbox_text(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", strings::EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn scroll_preview_to_top(rt: &mut Runtime<State>, button_name: &str) {
    let main = rt
        .find_by_role("main", strings::PREVIEW_MAIN)
        .expect("preview main scroll region");
    let x = main.rect[0] + main.rect[2] / 2.0;
    for _ in 0..80 {
        if let Ok(button) = rt.find_by_role("button", button_name)
            && button.rect[1] >= main.rect[1] - 0.5
            && button.rect[1] + button.rect[3] <= main.rect[1] + main.rect[3] + 0.5
        {
            return;
        }
        swipe(
            rt,
            (x, main.rect[1] + 50.0),
            (x, main.rect[1] + main.rect[3] - 50.0),
        );
    }
    panic!("could not scroll {button_name:?} into view");
}

fn find_panel_status(rt: &Runtime<State>) -> Option<String> {
    let panel = rt.find_by_role("search", strings::FIND_TITLE).ok()?;
    let prefix = format!("{}/", panel.path);
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting && element.role == "status" && element.path.starts_with(&prefix)
        })
        .and_then(|element| element.accessible_name)
}

fn replace_all(rt: &mut Runtime<State>, query: &str, replacement: &str) {
    if rt
        .find_by_role("textbox", strings::FIND_QUERY_LABEL)
        .is_err()
    {
        tap_button(rt, strings::FIND);
    }
    replace_text_input(rt, strings::FIND_QUERY_LABEL, query);
    replace_text_input(rt, strings::FIND_REPLACE_LABEL, replacement);
    tap_button(rt, strings::FIND_REPLACE_ALL);
    advance(rt, 0.15);
}

#[test]
fn long_document_edit_matches_full_preview_blocks_autosave_and_draft_failure() {
    let root = TempRoot::new("long-document-edit");
    let original = long_document();
    root.file("long.md", &original);
    root.file("other.md", "# Other\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "long.md");

    let original_stats = DocumentStats::from_source(&original);
    assert_preview_meta(&rt, "long.md", original.len(), original_stats.words);
    tap_button(&mut rt, strings::OUTLINE);
    assert_stats(&rt, &original);
    tap_button(&mut rt, strings::CLOSE);

    // Ordinary middle-document edit: only the affected block and neighbours are rescanned.
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    rt.update(|state, _| state.reset_counters());
    replace_all(&mut rt, "needle", "found");
    rt.update(|state, _| {
        let counters = state.counters();
        assert!(
            counters.incremental_hits >= 1,
            "ordinary edit hits incremental path"
        );
        assert_eq!(
            counters.full_fallbacks, 0,
            "ordinary edit avoids full fallback"
        );
        assert!((1..=3).contains(&counters.block_rescans));
        assert_eq!(counters.definition_rebuilds, 0);
    });
    let edited = original.replace("needle", "found");
    assert_eq!(source_textbox_text(&rt), edited);
    tap_button(&mut rt, strings::OUTLINE);
    assert_stats(&rt, &edited);
    tap_button(&mut rt, strings::CLOSE);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Preview and the custom block source entry agree with the edited source.
    tap_button(&mut rt, strings::PREVIEW);
    let edited_stats = DocumentStats::from_source(&edited);
    assert_preview_meta(&rt, "long.md", edited.len(), edited_stats.words);
    let source_label = strings::custom_source_label(1, strings::BLOCK_CODE);
    scroll_preview_to_top(&mut rt, &source_label);
    rt.click_by_role("button", &source_label);
    advance(&mut rt, 0.15);
    assert_eq!(source_textbox_text(&rt), edited);
    let code_block = "```rust title=\"demo.rs\"\nfn demo() {}\n```";
    let start = edited.find(code_block).expect("custom code block");
    let expected_range = start..start + code_block.len();
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("custom source editor");
    let pair = editor.edit_range.expect("source selection range");
    assert_eq!(pair[0].min(pair[1])..pair[0].max(pair[1]), expected_range);

    // Draft failure protection still keeps memory, disk and retry semantics on a long document.
    ensure_editor_focused(&mut rt);
    local.set_writable(false);
    replace_all(&mut rt, "secondtoken", "draftvalue");
    let draft = edited.replace("secondtoken", "draftvalue");
    advance(&mut rt, 0.8);
    assert_eq!(source_textbox_text(&rt), draft);
    assert_eq!(
        root.bytes("long.md"),
        edited.as_bytes(),
        "failed write must leave the last saved bytes intact"
    );
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert!(
        rt.find_by_role("button", strings::RETRY_SAVE).is_ok(),
        "failed draft retry remains available"
    );
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    rt.update(|s, _| assert!(!s.open_note("other.md")));
    advance(&mut rt, 0.2);
    assert_eq!(source_textbox_text(&rt), draft);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert_eq!(root.bytes("long.md"), draft.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(!has_text(&rt.elements(), strings::SAVE_FAILED));
}

#[test]
fn long_document_preview_slots_toc_active_block_and_draft_navigation() {
    let root = TempRoot::new("long-preview-slots");
    let original = long_document_with_toc();
    root.file("long.md", &original);
    root.file("other.md", "# Other\n");
    let (mut rt, _local) = launch_with_local(root.path());
    open_doc(&mut rt, "long.md");

    assert!(
        mounted_articles(&rt) < 200,
        "long virtualized preview mounts a bounded article window"
    );
    assert!(
        rt.find_by_role("list", strings::TOC_LIST).is_ok(),
        "inactive [TOC] is mounted near the document start"
    );

    // Jump through the outline to a section after the TOC row, then edit that paragraph inline.
    tap_button(&mut rt, strings::OUTLINE);
    advance(&mut rt, 0.2);
    rt.click_by_role("button", "Section 0");
    pump(&mut rt);
    advance(&mut rt, 0.5);
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 400.0, -200.0);
    pump(&mut rt);
    let paragraph_label = strings::edit_block_label(4, strings::BLOCK_PARAGRAPH);
    rt.click_by_role("article", &paragraph_label);
    advance(&mut rt, 0.15);
    let active_label = strings::editing_block_label(4, strings::BLOCK_PARAGRAPH);
    assert!(
        rt.find_by_role("group", &active_label).is_ok(),
        "inline paragraph editor opens after the TOC jump"
    );

    // An inline body edit autosaves the long virtualized document while keeping the active block
    // and its inline selection mounted, with later preview slots shifted without full rebuild.
    type_text(&mut rt, "X");
    let edited = original.replace(
        "Paragraph 0 filler text for the long document regression.",
        "Paragraph 0 filler text for the long document regression.X",
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rt.find_by_role("group", &active_label).is_ok());
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("active inline editor stays mounted after commit");
    assert!(editor.focused);
    assert!(
        editor
            .text
            .as_deref()
            .is_some_and(|text| text.ends_with('X'))
    );
    assert!(
        mounted_articles(&rt) < 200,
        "active virtualized document keeps a bounded article window"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(mounted_articles(&rt) < 200);

    // A length-changing heading edit updates the shared incremental outline/TOC and shifts later
    // preview slots without breaking the bounded virtualized window.
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    replace_all(&mut rt, "Section 80", "Section 80 Renamed");
    let edited = edited.replace("Section 80", "Section 80 Renamed");
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), edited.as_bytes());
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.3);
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);
    let toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("TOC stays mounted after heading edit");
    assert!(
        rt.find_by_role_in(&toc.path, "button", "Section 80 Renamed")
            .is_ok(),
        "inactive TOC consumes the incremental outline entry"
    );
    assert!(
        mounted_articles(&rt) < 200,
        "preview slots stay virtualized after the length-changing edit"
    );
}

#[test]
fn long_document_outline_jump_scroll_and_autosave_after_edit() {
    let root = TempRoot::new("long-outline-edit");
    let original = long_document();
    root.file("long.md", &original);
    let (mut rt, _local) = launch_with_local(root.path());
    open_doc(&mut rt, "long.md");

    // Edit a heading in the middle with a length change, shifting every later heading offset.
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    replace_all(&mut rt, "Section 80", "Section 80 Renamed");
    let edited = original.replace("Section 80", "Section 80 Renamed");
    assert_eq!(source_textbox_text(&rt), edited);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));

    // The preview outline consumes the same incremental heading index: the renamed heading is
    // listed and jumping to a far heading scrolls to its translated offset.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.2);
    tap_button(&mut rt, strings::OUTLINE);
    advance(&mut rt, 0.2);
    assert!(
        rt.find_by_role("button", "Section 80 Renamed").is_ok(),
        "outline lists the edited heading"
    );
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 480.0, -100_000.0);
    pump(&mut rt);
    rt.click_by_role("button", "Section 159");
    pump(&mut rt);
    advance(&mut rt, 1.0);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let target = rt
        .find_by_role("heading", "Section 159")
        .expect("far heading mounts after outline jump")
        .rect;
    assert!(
        target[1] >= 0.0 && target[1] + target[3] <= WINDOW.1 + 1.0,
        "far heading is inside the viewport after the jump: {target:?}"
    );
}

#[test]
fn long_document_find_panel_edit_custom_blocks_and_cross_block_replace_sync() {
    let root = TempRoot::new("long-find-sync");
    let mut original = String::from(
        "# Long Document\n\n[TOC]\n\n<!-- tabs -->\n# | Tab A\nneedle in tabs\n<!-- /tabs -->\n\n```rust title=\"demo.rs\"\nfn demo() { let needle = 1; }\n```\n\n",
    );
    for index in 0..160 {
        let marker = if index == 80 { " needle " } else { " filler " };
        original.push_str(&format!(
            "## Section {index}\n\nParagraph {index}{marker}text for the long document regression.\n\n"
        ));
    }
    root.file("long.md", &original);
    let (mut rt, _local) = launch_with_local(root.path());
    open_doc(&mut rt, "long.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Open find on the long document: matches span custom tabs/code blocks and a far paragraph.
    tap_button(&mut rt, strings::FIND);
    let panel = rt
        .find_by_role("search", strings::FIND_TITLE)
        .expect("find panel landmark");
    assert_eq!(panel.accessible_name.as_deref(), Some(strings::FIND_TITLE));
    for label in [strings::FIND_QUERY_LABEL, strings::FIND_REPLACE_LABEL] {
        let input = rt
            .find_by_role("textbox", label)
            .unwrap_or_else(|err| panic!("find textbox {label}: {err}"));
        assert!(input.focusable);
        assert_eq!(input.accessible_name.as_deref(), Some(label));
    }
    replace_text_input(&mut rt, strings::FIND_QUERY_LABEL, "needle");
    assert_eq!(find_panel_status(&rt).as_deref(), Some("1/3"));
    press_key(&mut rt, Key::Enter);
    assert_eq!(find_panel_status(&rt).as_deref(), Some("2/3"));
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    assert_eq!(find_panel_status(&rt).as_deref(), Some("1/3"));

    // Replace all across the tabs block, code block and far paragraph, then autosave bytes.
    replace_text_input(&mut rt, strings::FIND_REPLACE_LABEL, "found");
    tap_button(&mut rt, strings::FIND_REPLACE_ALL);
    let replaced = original.replace("needle", "found");
    assert_eq!(source_textbox_text(&rt), replaced);
    assert_eq!(
        find_panel_status(&rt).as_deref(),
        Some(strings::FIND_NO_MATCHES)
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), replaced.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Editing the long document while the panel is open incrementally refreshes matches
    // without stale offsets; the two inserted needles are both found at their new positions.
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, " needle");
    advance(&mut rt, 0.05);
    assert_eq!(find_panel_status(&rt).as_deref(), Some("1/1"));
    type_text(&mut rt, " needle");
    advance(&mut rt, 0.05);
    assert_eq!(find_panel_status(&rt).as_deref(), Some("1/2"));
    let edited = replaced.replace("found text", "found needle needle text");
    assert_eq!(source_textbox_text(&rt), edited);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), edited.as_bytes());

    // A structural find replacement updates outline, TOC, stats, preview and disk bytes.
    replace_text_input(&mut rt, strings::FIND_QUERY_LABEL, "Section 80");
    replace_text_input(&mut rt, strings::FIND_REPLACE_LABEL, "Section 80 Renamed");
    tap_button(&mut rt, strings::FIND_REPLACE_ALL);
    let renamed = edited.replace("Section 80", "Section 80 Renamed");
    assert_eq!(source_textbox_text(&rt), renamed);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("long.md"), renamed.as_bytes());
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.3);
    let mounted = mounted_articles(&rt);
    assert!(
        mounted < 200,
        "find edits keep the long preview virtualized: mounted={mounted}"
    );
    tap_button(&mut rt, strings::OUTLINE);
    assert_stats(&rt, &renamed);
    assert!(
        rt.find_by_role("button", "Section 80 Renamed").is_ok(),
        "outline consumes the find replacement structure change"
    );
    tap_button(&mut rt, strings::CLOSE);
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);
    let toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("TOC stays mounted after find replacement");
    assert!(
        rt.find_by_role_in(&toc.path, "button", "Section 80 Renamed")
            .is_ok(),
        "inactive TOC reflects the renamed heading"
    );
}
