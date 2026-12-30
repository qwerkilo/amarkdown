//! Ticket 07 acceptance tests, driven through the project's single test seam: the real Rune app
//! running headlessly (element tree, state, accessibility tree, PNG + tree JSON via the binary).

mod common;

use common::*;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use amarkdown::{State, strings, theme};
use rune::{ElementInfo, Runtime};
use rune_json::Value as Json;
use rune_kit::syntax::{Syntax, SyntaxTheme};

/// Launches the real app on the repository's fixtures directory and opens one fixture card.
fn open_fixture(name: &str) -> Runtime<State> {
    let mut rt = launch_default();
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

fn rect_contains(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5
        && inner[1] >= outer[1] - 0.5
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}

/// Launches the real app on a temp notes root and opens one note.
fn open_in(root: &Path, name: &str) -> Runtime<State> {
    let mut rt = launch_in(root);
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

fn code_card<'a>(elements: &'a [ElementInfo], contains_text: &str) -> &'a ElementInfo {
    let text = text_exact(elements, contains_text);
    elements
        .iter()
        .find(|element| {
            element.role == "code"
                && element.fill == color("#10231c")
                && rect_contains(element.rect, text.rect)
        })
        .unwrap_or_else(|| panic!("no dark code card containing {contains_text:?}"))
}

/// Line background row of a visible enhanced-code line, found through the text element's parent.
fn code_line_row<'a>(elements: &'a [ElementInfo], line: &str) -> &'a ElementInfo {
    let text = text_exact(elements, line);
    let parent = text
        .parent
        .unwrap_or_else(|| panic!("code line text {line:?} has no parent row"));
    &elements[parent]
}

fn assert_line_highlighted(elements: &[ElementInfo], line: &str, highlighted: bool) {
    let row = code_line_row(elements, line);
    if highlighted {
        assert_eq!(
            row.fill,
            color("#1c3d30"),
            "line {line:?} has the highlighted row background"
        );
    } else {
        assert_ne!(
            row.fill,
            color("#1c3d30"),
            "line {line:?} has no highlighted row background"
        );
    }
}

fn named_button<'a>(elements: &'a [ElementInfo], label: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| {
            !element.exiting && element.role == "button" && element.label.as_deref() == Some(label)
        })
        .unwrap_or_else(|| panic!("no live button labelled {label:?}"))
}

#[test]
fn max_lines_clips_code_with_expand_collapse_toggle_and_none_stays_full() {
    let root = TempRoot::new("max-lines");
    let source = "# 长代码\n\n\
```rust title=\"long.rs\" {1-2} max-lines=2\n\
fn one() {}\n\
fn two() {}\n\
fn three() {}\n\
fn four() {}\n\
```\n\n\
```rust max-lines=none\n\
fn alpha() {}\n\
fn beta() {}\n\
fn gamma() {}\n\
```\n";
    root.file("long.md", source);
    let mut rt = open_in(root.path(), "long.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let card = code_card(&elements, "long.rs");
    assert!(has_text(&elements, "fn one() {}"));
    assert!(has_text(&elements, "fn two() {}"));
    assert!(!has_text(&elements, "fn three() {}"));
    assert!(!has_text(&elements, "fn four() {}"));
    for line in ["fn one() {}", "fn two() {}"] {
        let text = text_exact(&elements, line);
        assert!(rect_contains(card.rect, text.rect));
        assert_line_highlighted(&elements, line, true);
    }
    let toggle = named_button(&elements, strings::CODE_EXPAND);
    assert_eq!(toggle.role, "button");
    assert_eq!(toggle.label.as_deref(), Some(strings::CODE_EXPAND));
    assert_eq!(toggle.expanded, Some(false));
    assert!(toggle.focusable);
    assert!(rect_contains(card.rect, toggle.rect));
    assert!(
        rt.find_by_role("button", strings::CODE_EXPAND).is_ok(),
        "expand toggle is exposed as a named button"
    );
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::CODE_EXPAND)
    );

    // max-lines=none is an enhanced card with all lines visible and no toggle.
    assert!(has_text(&elements, "fn alpha() {}"));
    assert!(has_text(&elements, "fn beta() {}"));
    assert!(has_text(&elements, "fn gamma() {}"));
    let full_card = code_card(&elements, "fn alpha() {}");
    assert!(
        elements.iter().all(|element| {
            !(element.role == "button"
                && rect_contains(full_card.rect, element.rect)
                && element.accessible_name.as_deref().is_some_and(|name| {
                    name == strings::CODE_EXPAND || name == strings::CODE_COLLAPSE
                }))
        }),
        "max-lines=none never clips or shows a toggle"
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| {
                element.role == "code"
                    && element.fill == color("#10231c")
                    && element.radius >= 16.0 - 0.05
            })
            .count(),
        2,
        "both metadata fences render as enhanced cards"
    );

    // Expanding shows every line; the toggle flips its accessible name and expanded state.
    rt.click_by_role("button", strings::CODE_EXPAND);
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "fn three() {}"));
    assert!(has_text(&elements, "fn four() {}"));
    let toggle = named_button(&elements, strings::CODE_COLLAPSE);
    assert_eq!(toggle.label.as_deref(), Some(strings::CODE_COLLAPSE));
    assert_eq!(toggle.expanded, Some(true));
    let expanded_card = code_card(&elements, "long.rs");
    assert!(rect_contains(expanded_card.rect, toggle.rect));
    assert!(rt.find_by_role("button", strings::CODE_COLLAPSE).is_ok());
    assert_eq!(rt.state.session.source(), source);

    // Collapsing again hides the remainder once more.
    rt.click_by_role("button", strings::CODE_COLLAPSE);
    pump(&mut rt);
    let elements = rt.elements();
    assert!(!has_text(&elements, "fn three() {}"));
    assert!(!has_text(&elements, "fn four() {}"));
    let toggle = named_button(&elements, strings::CODE_EXPAND);
    assert_eq!(toggle.label.as_deref(), Some(strings::CODE_EXPAND));
    assert_eq!(toggle.expanded, Some(false));
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn code_expand_state_clears_when_custom_block_shape_changes() {
    let root = TempRoot::new("max-lines-reset");
    let source = "# 长代码\n\n```rust title=\"long.rs\" max-lines=2\nfn one() {}\nfn two() {}\nfn three() {}\n```\n";
    root.file("long.md", source);
    root.file("plain.md", "# 普通笔记\n\n没有增强代码块。\n");
    let mut rt = open_in(root.path(), "long.md");
    assert!(!has_text(&rt.elements(), "fn three() {}"));
    rt.click_by_role("button", strings::CODE_EXPAND);
    pump(&mut rt);
    assert!(has_text(&rt.elements(), "fn three() {}"));
    assert_eq!(
        named_button(&rt.elements(), strings::CODE_COLLAPSE).expanded,
        Some(true)
    );

    // Opening a note with a different custom-block shape clears per-block code view state.
    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    open_card(&mut rt, "plain.md");
    assert!(rt.find_by_role("button", strings::CODE_EXPAND).is_err());
    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    open_card(&mut rt, "long.md");
    let elements = rt.elements();
    assert!(!has_text(&elements, "fn three() {}"));
    let toggle = named_button(&elements, strings::CODE_EXPAND);
    assert_eq!(toggle.expanded, Some(false));
    assert_eq!(rt.state.session.source(), source);
}

// ---------------------------------------------------------------------------------------------
// Titled enhanced code block: filename header, language tag, highlighted line, syntax colors.
// ---------------------------------------------------------------------------------------------

#[test]
fn titled_code_block_renders_filename_language_tag_and_highlighted_line() {
    let rt = open_fixture("code-block-titled.md");
    let on_disk = fixture_text("code-block-titled.md");
    assert_eq!(
        rt.state.session.source(),
        on_disk,
        "source is never rewritten"
    );

    let elements = rt.elements();
    let card = code_card(&elements, "safety.rs");
    assert!(
        card.radius >= 16.0 - 0.05,
        "书房 code card radius is 16, got {}",
        card.radius
    );
    assert_eq!(card.border_color, Some(color("#1c3d30")));
    assert!(card.rect[2] > 250.0, "card spans the reading column");

    // Header: filename title plus language tag, both inside the card and above the code body.
    let title = text_exact(&elements, "safety.rs");
    assert_eq!(title.text_color, Some(color("#e6f1ea")));
    let title_style = title.text_style.as_ref().expect("title text style");
    assert!(
        near(title_style.size, 12.5),
        "title size {}",
        title_style.size
    );
    assert!(near(title_style.weight, 600.0));

    let tag = text_exact(&elements, "rust");
    assert!(
        rect_contains(card.rect, tag.rect),
        "language tag inside the card"
    );
    assert_eq!(tag.text_color, Some(color("#8fae9f")));
    assert!(
        rect_contains(card.rect, title.rect),
        "filename inside the card"
    );
    assert!(
        title.rect[0] < tag.rect[0],
        "filename leads, language tag follows on the right"
    );
    assert!(
        title.rect[1] < tag.rect[1] + tag.rect[3] && tag.rect[1] < title.rect[1] + title.rect[3],
        "filename and language tag share the header band"
    );

    // Code body: monospace, #e6f1ea ink, whitespace preserved.
    let code_line = text_exact(&elements, "    let ready = seatbelt && true;");
    assert_eq!(code_line.text_color, Some(color("#e6f1ea")));
    let code_style = code_line.text_style.as_ref().expect("code text style");
    assert!(near(code_style.size, 13.0), "code size {}", code_style.size);
    assert!(
        near(code_style.line_height, 20.0),
        "code line height {}",
        code_style.line_height
    );
    assert!(
        code_style
            .family
            .as_deref()
            .is_some_and(|family| family.to_ascii_lowercase().contains("mono")),
        "code body uses a monospace face: {:?}",
        code_style.family
    );
    for line in [
        "fn check(seatbelt: bool) {",
        "    let ready = seatbelt && true;",
        "    println!(\"ready = {ready}\");",
        "    verify(ready);",
        "    log(ready);",
        "    finish();",
        "}",
    ] {
        assert!(
            rect_contains(card.rect, text_exact(&elements, line).rect),
            "code line {line:?} inside the card"
        );
    }
    assert!(
        title.rect[1] + title.rect[3] <= code_line.rect[1] + 0.5,
        "header sits above the code body"
    );

    // Full-row highlight on lines 2–4 and 6 from `{2-4,6}`: row fill #1c3d30 spans the card.
    let highlight_rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.fill == color("#1c3d30") && rect_contains(card.rect, element.rect)
        })
        .collect();
    assert_eq!(
        highlight_rows.len(),
        4,
        "lines 2, 3, 4 and 6 highlight in the card: {highlight_rows:?}"
    );
    for highlighted in [
        "    let ready = seatbelt && true;",
        "    println!(\"ready = {ready}\");",
        "    verify(ready);",
        "    finish();",
    ] {
        let line = text_exact(&elements, highlighted);
        assert!(
            highlight_rows
                .iter()
                .any(|row| rect_contains(row.rect, line.rect)),
            "highlighted row contains {highlighted:?}"
        );
    }
    for plain in ["fn check(seatbelt: bool) {", "    log(ready);", "}"] {
        let line = text_exact(&elements, plain);
        assert!(
            highlight_rows
                .iter()
                .all(|row| !rect_contains(row.rect, line.rect)),
            "unselected line {plain:?} has no highlight row"
        );
    }
    let row = highlight_rows[0];
    assert!(
        rect_contains(row.rect, code_line.rect),
        "first highlighted row contains line 2"
    );
    assert!(
        near(row.rect[2], card.rect[2]) || row.rect[2] >= card.rect[2] - 2.5,
        "highlighted row spans the card width: row {:?}, card {:?}",
        row.rect,
        card.rect
    );

    assert_eq!(
        rt.state.session.source(),
        on_disk,
        "rendering enhanced code never mutates source"
    );
}

// ---------------------------------------------------------------------------------------------
// Multiple highlighted lines, both metadata orders, title without braces, no title.
// ---------------------------------------------------------------------------------------------

#[test]
fn multiple_highlighted_lines_and_both_metadata_orders() {
    let rt = open_fixture("code-block-titled.md");
    let on_disk = fixture_text("code-block-titled.md");
    let elements = rt.elements();

    // Second fence writes `{1,3}` before `title="route.rs"`: both orders are accepted.
    let route_card = code_card(&elements, "route.rs");
    assert!(route_card.radius >= 16.0 - 0.05);
    let route_title = text_exact(&elements, "route.rs");
    let route_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(route_card.rect, element.rect))
        .expect("route.rs language tag");
    assert_eq!(route_title.text_color, Some(color("#e6f1ea")));
    assert_eq!(route_tag.text_color, Some(color("#8fae9f")));

    let rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.fill == color("#1c3d30") && rect_contains(route_card.rect, element.rect)
        })
        .collect();
    assert_eq!(rows.len(), 2, "lines 1 and 3 highlight in route.rs");
    for (line, expected_highlight) in [
        ("let start = 0;", true),
        ("let middle = 1;", false),
        ("let end = 2;", true),
    ] {
        let line_text = text_exact(&elements, line);
        assert!(
            rect_contains(route_card.rect, line_text.rect),
            "{line:?} in route.rs card"
        );
        let highlighted = rows
            .iter()
            .any(|row| rect_contains(row.rect, line_text.rect));
        assert_eq!(
            highlighted, expected_highlight,
            "line {line:?} highlight state"
        );
        assert_eq!(line_text.text_color, Some(color("#e6f1ea")));
    }

    // Third fence has a title but no braces: no highlighted rows, still an enhanced card.
    let notes_card = code_card(&elements, "notes.rs");
    assert!(notes_card.radius >= 16.0 - 0.05);
    let notes_title = text_exact(&elements, "notes.rs");
    assert!(rect_contains(notes_card.rect, notes_title.rect));
    let notes_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(notes_card.rect, element.rect))
        .expect("notes.rs language tag");
    assert!(rect_contains(notes_card.rect, notes_tag.rect));
    assert!(
        elements.iter().all(|element| {
            !(element.fill == color("#1c3d30") && rect_contains(notes_card.rect, element.rect))
        }),
        "omitted braces means no highlighted rows"
    );
    let notes_code = text_exact(&elements, "fn main() {}");
    assert!(rect_contains(notes_card.rect, notes_code.rect));
    assert_eq!(notes_code.text_color, Some(color("#e6f1ea")));

    assert_eq!(rt.state.session.source(), on_disk);
}

#[test]
fn titled_and_untitled_code_headers_align_with_and_without_source_entry() {
    let root = TempRoot::new("code-header-alignment");
    let doc = "# 代码\n\n```rust title=\"demo.rs\"\nfn titled() {}\n```\n\n```rust {1}\nfn untitled() {}\n```\n";
    root.file("note.md", doc);
    let mut rt = open_in(root.path(), "note.md");
    let elements = rt.elements();
    let titled_card = code_card(&elements, "fn titled() {}").rect;
    let untitled_card = code_card(&elements, "fn untitled() {}").rect;
    let titled_title = text_exact(&elements, "demo.rs").rect;
    let titled_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(titled_card, element.rect))
        .expect("titled language tag");
    let untitled_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(untitled_card, element.rect))
        .expect("untitled language tag");
    let titled_source = rt
        .find_by_role(
            "button",
            &strings::custom_source_label(1, strings::BLOCK_CODE),
        )
        .expect("titled source button");
    let untitled_source = rt
        .find_by_role(
            "button",
            &strings::custom_source_label(2, strings::BLOCK_CODE),
        )
        .expect("untitled source button");
    assert!(rect_contains(titled_card, titled_source.rect));
    assert!(rect_contains(untitled_card, untitled_source.rect));
    assert!(titled_title[0] < titled_tag.rect[0]);
    assert!(titled_tag.rect[0] < titled_source.rect[0]);
    assert!(
        titled_source.rect[0] + titled_source.rect[2] >= titled_card[0] + titled_card[2] - 24.0,
        "titled source button stays right-aligned in preview: button={:?} card={titled_card:?}",
        titled_source.rect
    );
    assert!(
        untitled_tag.rect[0] < untitled_source.rect[0],
        "untitled preview keeps language tag left of the right-aligned source button"
    );
    assert!(
        untitled_source.rect[0] + untitled_source.rect[2]
            >= untitled_card[0] + untitled_card[2] - 24.0,
        "untitled source button stays right-aligned in preview: button={:?} card={untitled_card:?}",
        untitled_source.rect
    );
    let preview_untitled_tag_x = untitled_tag.rect[0];

    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role(
            "button",
            &strings::custom_source_label(1, strings::BLOCK_CODE)
        )
        .is_err()
    );
    assert!(
        rt.find_by_role(
            "button",
            &strings::custom_source_label(2, strings::BLOCK_CODE)
        )
        .is_err()
    );
    let elements = rt.elements();
    let titled_card = code_card(&elements, "fn titled() {}").rect;
    let untitled_card = code_card(&elements, "fn untitled() {}").rect;
    let titled_title = text_exact(&elements, "demo.rs").rect;
    let titled_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(titled_card, element.rect))
        .expect("titled reading language tag");
    let untitled_tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(untitled_card, element.rect))
        .expect("untitled reading language tag");
    assert!(titled_title[0] < titled_tag.rect[0]);
    assert!(
        titled_tag.rect[0] + titled_tag.rect[2] >= titled_card[0] + titled_card[2] - 24.0,
        "titled reading header keeps tag right-aligned: tag={:?} card={titled_card:?}",
        titled_tag.rect
    );
    assert!(
        untitled_tag.rect[0] - untitled_card[0] <= 24.0,
        "untitled reading header keeps language tag left-aligned: tag={:?} card={untitled_card:?}",
        untitled_tag.rect
    );
    assert!(
        untitled_tag.rect[0] < preview_untitled_tag_x - 20.0,
        "removing the source entry restores the prior left-aligned untitled tag: reading={} preview={}",
        untitled_tag.rect[0],
        preview_untitled_tag_x
    );
}

#[test]
fn language_only_block_shows_tag_without_filename_and_plain_fence_stays_builtin() {
    let rt = open_fixture("code-block-language.md");
    let on_disk = fixture_text("code-block-language.md");
    let elements = rt.elements();

    // `rust {2}` (title omitted): enhanced card with language tag + highlighted line 2.
    let card = code_card(&elements, "fn greet() {");
    assert!(
        card.radius >= 16.0 - 0.05,
        "enhanced card radius {}",
        card.radius
    );
    let tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(card.rect, element.rect))
        .expect("language tag inside enhanced card");
    assert_eq!(tag.text_color, Some(color("#8fae9f")));
    let mut card_texts: Vec<&str> = elements
        .iter()
        .filter(|element| rect_contains(card.rect, element.rect))
        .filter_map(|element| element.text.as_deref())
        .collect();
    card_texts.sort_unstable();
    let mut expected = vec![
        "fn greet() {",
        "    println!(\"hi\");",
        "}",
        "rust",
        strings::SOURCE,
    ];
    expected.sort_unstable();
    assert_eq!(
        card_texts, expected,
        "header shows only the language tag (no filename), the 源码 button and all code lines"
    );
    let rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.fill == color("#1c3d30") && rect_contains(card.rect, element.rect)
        })
        .collect();
    assert_eq!(rows.len(), 1, "only line 2 highlighted");
    let line2 = text_exact(&elements, "    println!(\"hi\");");
    assert!(rect_contains(rows[0].rect, line2.rect));
    assert!(!rect_contains(
        rows[0].rect,
        text_exact(&elements, "fn greet() {").rect
    ));
    assert!(card.rect[0] <= tag.rect[0]);

    // The second fence is a plain ```rust fence with no metadata: built-in Markdown path.
    let plain_text = text_containing(&elements, "fn plain()");
    assert!(
        plain_text.text.as_deref().unwrap().contains("let x = 1;"),
        "plain fence keeps built-in multi-line code rendering"
    );
    assert_eq!(plain_text.text_color, Some(color("#e6f1ea")));
    let plain_panel = elements
        .iter()
        .find(|element| {
            element.role == "code"
                && element.fill == color("#10231c")
                && rect_contains(element.rect, plain_text.rect)
        })
        .expect("plain fence code panel");
    assert!(
        near(plain_panel.radius, 14.0),
        "plain fence keeps built-in code radius 14, got {}",
        plain_panel.radius
    );
    assert!(
        !rect_contains(card.rect, plain_text.rect),
        "plain fence is a separate panel from the enhanced card"
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.text.as_deref() == Some("rust"))
            .count(),
        1,
        "only the enhanced block renders a visible language tag text"
    );

    assert_eq!(rt.state.session.source(), on_disk);
}

#[test]
fn malformed_code_fences_fall_back_to_ordinary_fenced_code_blocks() {
    let rt = open_fixture("code-block-malformed.md");
    let on_disk = fixture_text("code-block-malformed.md");
    assert_eq!(rt.state.session.source(), on_disk);
    let elements = rt.elements();

    assert_eq!(text_exact(&elements, "畸形围栏").role, "heading");
    let bodies = [
        "fn broken() {}",
        "fn zero() {}",
        "fn negative() {}",
        "fn word() {}",
        "fn open() {}",
        "fn unquoted() {}",
        "fn reversed() {}",
        "fn max_zero() {}",
    ];
    for body in bodies {
        let code = text_containing(&elements, body);
        assert_eq!(
            code.text_color,
            Some(color("#e6f1ea")),
            "fallback fence {body:?} uses code-block ink"
        );
    }
    for bad_title in [
        "broken.rs",
        "bad.rs",
        "neg.rs",
        "txt.rs",
        "extra.rs",
        "plain.rs",
    ] {
        assert!(
            !has_text(&elements, bad_title),
            "malformed title {bad_title:?} must not leak as a filename header"
        );
    }
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(
        panels.len(),
        8,
        "eight malformed fences become ordinary code blocks"
    );
    for panel in &panels {
        assert!(
            near(panel.radius, 14.0),
            "ordinary built-in code panel radius, got {}",
            panel.radius
        );
    }
    assert!(
        elements
            .iter()
            .all(|element| element.fill != color("#1c3d30")),
        "no enhanced highlight rows appear on the fallback path"
    );
    assert_eq!(rt.state.session.source(), on_disk);
}

// ---------------------------------------------------------------------------------------------
// Temp-root edge cases: out-of-range lines, unknown language.
// ---------------------------------------------------------------------------------------------

#[test]
fn out_of_range_highlight_lines_are_ignored() {
    let root = TempRoot::new("out-of-range");
    let source = "# 越界行号\n\n```rust title=\"short.rs\" {2,99,999999999999999999999999999999999999}\nfn a() {\n    let b = 2;\n}\n```\n";
    root.file("short.md", source);
    let rt = open_in(root.path(), "short.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    let card = code_card(&elements, "short.rs");
    assert!(card.radius >= 16.0 - 0.05);
    let tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("rust"))
        .find(|element| rect_contains(card.rect, element.rect))
        .expect("language tag");
    assert!(rect_contains(card.rect, tag.rect));
    let rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.fill == color("#1c3d30") && rect_contains(card.rect, element.rect)
        })
        .collect();
    assert_eq!(rows.len(), 1, "line 99 is out of range and ignored");
    let line2 = text_exact(&elements, "    let b = 2;");
    assert!(rect_contains(rows[0].rect, line2.rect));
    for other in ["fn a() {", "}"] {
        assert!(!rect_contains(
            rows[0].rect,
            text_exact(&elements, other).rect
        ));
    }
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn unknown_language_with_valid_metadata_renders_enhanced_without_syntax_colors() {
    let root = TempRoot::new("unknown-lang");
    let source = "# 未知语言\n\n```mysterylang title=\"mystery.xyz\" {2}\nfn mystery() {\n    let secret = 42;\n}\n```\n";
    root.file("mystery.md", source);
    let rt = open_in(root.path(), "mystery.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    let card = code_card(&elements, "mystery.xyz");
    assert!(card.radius >= 16.0 - 0.05);
    let tag = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("mysterylang"))
        .find(|element| rect_contains(card.rect, element.rect))
        .expect("language tag for unknown language");
    assert_eq!(tag.text_color, Some(color("#8fae9f")));
    let row = elements
        .iter()
        .find(|element| element.fill == color("#1c3d30") && rect_contains(card.rect, element.rect))
        .expect("highlighted row despite unknown language");
    let line2 = text_exact(&elements, "    let secret = 42;");
    assert!(rect_contains(row.rect, line2.rect));
    for line in ["fn mystery() {", "    let secret = 42;", "}"] {
        assert_eq!(
            text_exact(&elements, line).text_color,
            Some(color("#e6f1ea")),
            "unknown language keeps plain code ink"
        );
    }
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn enhanced_code_lines_are_selectable_and_accessible() {
    let mut rt = open_fixture("code-block-titled.md");
    let elements = rt.elements();

    // Hovering a code line shows the text I-beam (selectable body).
    let line = text_exact(&elements, "    let ready = seatbelt && true;").clone();
    let (x, y) = (
        line.rect[0] + line.rect[2] * 0.5,
        line.rect[1] + line.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.cursor(), rune::Cursor::Text);

    // Each enhanced card is role=code inside a role=group named by its language;
    // filename and language tag are text nodes; the a11y tree carries them.
    let cards: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(cards.len(), 3, "three enhanced code cards");
    for card in &cards {
        assert!(card.radius >= 16.0 - 0.05);
        assert!(
            elements.iter().any(|group| {
                group.role == "group"
                    && group.label.as_deref() == Some("rust")
                    && rect_contains(group.rect, card.rect)
            }),
            "code card sits inside a language-named group"
        );
    }
    for filename in ["safety.rs", "route.rs", "notes.rs"] {
        let title = text_exact(&elements, filename);
        assert_eq!(title.role, "text");
        let group = elements
            .iter()
            .find(|group| {
                group.role == "group"
                    && group.label.as_deref() == Some("rust")
                    && rect_contains(group.rect, title.rect)
            })
            .unwrap_or_else(|| panic!("{filename} inside a language group"));
        assert!(group.rect[2] > 250.0);
    }
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains("safety.rs"));
    assert!(a11y.contains("rust"));
    assert!(a11y.contains("code"));
}

#[test]
fn duplicate_and_extra_malformed_metadata_falls_back_but_spaced_lists_work() {
    let root = TempRoot::new("more-malformed");
    let source = "# 更多畸形\n\n\
```rust {1} {2}\nfn dup_braces() {}\n```\n\n\
```rust title=\"a.rs\" title=\"b.rs\" {1}\nfn dup_title() {}\n```\n\n\
```rust title=\"a.rs\" {1,,2}\nfn empty_item() {}\n```\n\n\
```rust title=\"a.rs\" {}\nfn empty_braces() {}\n```\n\n\
```rust title=\"a.rs\" {1} junk\nfn extra_token() {}\n```\n\n\
```rust title=\"\" {1}\nfn empty_title() {}\n```\n\n\
```rust { 1 , 3 }\nlet one = 1;\nlet two = 2;\nlet three = 3;\n```\n";
    root.file("more.md", source);
    let rt = open_in(root.path(), "more.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    for body in [
        "fn dup_braces() {}",
        "fn dup_title() {}",
        "fn empty_item() {}",
        "fn empty_braces() {}",
        "fn extra_token() {}",
        "fn empty_title() {}",
    ] {
        let code = text_containing(&elements, body);
        assert_eq!(code.text_color, Some(color("#e6f1ea")));
    }
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(
        panels.len(),
        7,
        "six malformed fallbacks + one enhanced card"
    );
    assert_eq!(
        panels
            .iter()
            .filter(|panel| near(panel.radius, 14.0))
            .count(),
        6,
        "malformed fences become built-in code panels"
    );
    // `{ 1 , 3 }` with whitespace around numbers is a valid line list.
    let card = code_card(&elements, "let one = 1;");
    assert!(card.radius >= 16.0 - 0.05);
    let rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.fill == color("#1c3d30") && rect_contains(card.rect, element.rect)
        })
        .collect();
    assert_eq!(rows.len(), 2, "lines 1 and 3 highlighted");
    assert!(
        rows.iter()
            .any(|row| rect_contains(row.rect, text_exact(&elements, "let one = 1;").rect))
    );
    assert!(
        rows.iter()
            .any(|row| rect_contains(row.rect, text_exact(&elements, "let three = 3;").rect))
    );
    assert!(
        !rows
            .iter()
            .any(|row| rect_contains(row.rect, text_exact(&elements, "let two = 2;").rect))
    );
}

// ---------------------------------------------------------------------------------------------
// Binary headless CLI: PNG pixels + element tree JSON for the three ticket fixtures.
// ---------------------------------------------------------------------------------------------

struct CliOutput {
    dir: PathBuf,
    png: PathBuf,
    tree: Json,
}

impl Drop for CliOutput {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run_cli(tag: &str, args: &[&str], envs: &[(&str, &str)]) -> CliOutput {
    let dir = std::env::temp_dir().join(format!(
        "amarkdown-code-cli-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for headless run");
    let png = dir.join("preview.png");
    let tree_path = dir.join("tree.json");

    let mut command = Command::new(env!("CARGO_BIN_EXE_amarkdown"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("AMARKDOWN_ROOT")
        .env_remove(amarkdown::app::THEME_PRESET_ENV)
        .env_remove("AMARKDOWN_OPEN");
    command
        .arg("--snap")
        .arg(&png)
        .arg("--tree")
        .arg(&tree_path)
        .arg("--theme")
        .arg("light")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("spawn amarkdown headless binary");
    assert!(
        output.status.success(),
        "amarkdown {args:?} failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree_text = std::fs::read_to_string(&tree_path).expect("headless --tree writes tree.json");
    let tree: Json = rune_json::parse_owned(&tree_text).expect("tree.json is valid JSON");
    CliOutput { dir, png, tree }
}

fn png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = std::fs::read(path).expect("PNG file readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let cache = rune::ImageCache::new(Arc::new(|| {}));
    let image = cache.load(bytes);
    let [width, height] = match image.wait() {
        Ok(size) => size,
        Err(_) => panic!("Rune's image decoder rejected the snapshot PNG"),
    };
    let (decoded_w, decoded_h, rgba) = image
        .pixels()
        .to_rgba()
        .expect("decoded PNG pixels readable as RGBA");
    assert_eq!((decoded_w, decoded_h), (width, height));
    assert_eq!(rgba.len(), (width as usize) * (height as usize) * 4);
    (width, height, rgba)
}

fn rgb_from_color(color: rune::Color) -> [u8; 3] {
    let encode = |v: f32| {
        let linear = v.clamp(0.0, 1.0);
        let srgb = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [encode(color.r), encode(color.g), encode(color.b)]
}

fn rgb(hex_color: &str) -> [u8; 3] {
    let c = color(hex_color);
    rgb_from_color(c)
}

fn count_rgb_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    target: [u8; 3],
) -> usize {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            if rgba[i..i + 3] == target {
                count += 1;
            }
        }
    }
    count
}

fn count_near_rgb_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    target: [u8; 3],
    tolerance: i32,
) -> usize {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            if (0..3).all(|k| (rgba[i + k] as i32 - target[k] as i32).abs() <= tolerance) {
                count += 1;
            }
        }
    }
    count
}

fn tree_elements(tree: &Json) -> &[Json] {
    tree.get("elements")
        .and_then(Json::as_array)
        .expect("tree.json elements array")
}

fn j_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("element rect");
    assert_eq!(rect.len(), 4);
    let num = |v: &Json| match v {
        Json::Int(n) => *n as f64,
        Json::Uint(n) => *n as f64,
        Json::Float(n) => *n,
        other => panic!("rect number, got {other:?}"),
    };
    [num(&rect[0]), num(&rect[1]), num(&rect[2]), num(&rect[3])]
}

fn j_by_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| element.get("key").and_then(Json::as_str) == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?}"))
}

fn j_has_key(elements: &[Json], key: &str) -> bool {
    elements
        .iter()
        .any(|element| element.get("key").and_then(Json::as_str) == Some(key))
}

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

fn j_rect_contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    inner[0] >= outer[0] - 0.6
        && inner[1] >= outer[1] - 0.6
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.6
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.6
}

fn tree_a11y(tree: &Json) -> &Json {
    tree.get("accessibility")
        .expect("tree.json accessibility tree")
}

fn a11y_node<'a>(node: &'a Json, key: &str) -> Option<&'a Json> {
    if node.get("key").and_then(Json::as_str) == Some(key) {
        return Some(node);
    }
    for child in node
        .get("children")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(found) = a11y_node(child, key) {
            return Some(found);
        }
    }
    None
}

#[test]
fn headless_cli_renders_titled_fixture_png_tree_syntax_colors_and_a11y() {
    let on_disk = fixture_text("code-block-titled.md");
    let run = run_cli(
        "titled",
        &["--size", "390x1000", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "code-block-titled.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1000));
    let elements = tree_elements(&run.tree);

    // Element tree snapshot of the first three enhanced blocks.
    let card = j_by_key(elements, "code-block-0");
    assert_eq!(j_str(card, "role"), Some("code"));
    assert_eq!(j_str(card, "fill"), Some("#10231cff"));
    assert_eq!(j_str(card, "borderColor"), Some("#1c3d30ff"));
    assert_eq!(card.get("radius").and_then(Json::as_f64), Some(16.0));
    let header = j_by_key(elements, "code-header-0");
    let title = j_by_key(elements, "code-title-0");
    let tag = j_by_key(elements, "code-lang-0");
    assert_eq!(j_str(title, "text"), Some("safety.rs"));
    assert_eq!(j_str(tag, "role"), Some("group"));
    assert!(j_rect_contains(j_rect(card), j_rect(title)));
    assert!(j_rect_contains(j_rect(card), j_rect(tag)));
    assert!(j_rect_contains(j_rect(header), j_rect(title)));
    assert!(j_rect_contains(j_rect(header), j_rect(tag)));
    assert!(j_rect(title)[0] < j_rect(tag)[0]);

    let highlight_rows: Vec<&Json> = elements
        .iter()
        .filter(|element| {
            j_str(element, "fill") == Some("#1c3d30ff")
                && j_rect_contains(j_rect(card), j_rect(element))
        })
        .collect();
    assert_eq!(
        highlight_rows.len(),
        4,
        "safety.rs lines 2, 3, 4 and 6 paint highlight rows"
    );
    let mut previous_y = 0.0;
    for (n, highlighted, text) in [
        (1, false, "fn check(seatbelt: bool) {"),
        (2, true, "    let ready = seatbelt && true;"),
        (3, true, "    println!(\"ready = {ready}\");"),
        (4, true, "    verify(ready);"),
        (5, false, "    log(ready);"),
        (6, true, "    finish();"),
    ] {
        let line = elements
            .iter()
            .find(|element| {
                j_str(element, "text") == Some(text)
                    && j_rect_contains(j_rect(card), j_rect(element))
            })
            .unwrap_or_else(|| panic!("safety.rs line {n} text element present"));
        let line_rect = j_rect(line);
        if n > 1 {
            assert!(previous_y < line_rect[1]);
        }
        previous_y = line_rect[1];
        let highlighted_row = highlight_rows
            .iter()
            .any(|row| j_rect_contains(j_rect(row), line_rect));
        assert_eq!(
            highlighted_row, highlighted,
            "safety.rs line {n} highlight state"
        );
    }
    let line2 = j_by_key(elements, "code-line-0-2");
    let line2_text = j_by_key(elements, "code-text-0-2");
    assert_eq!(
        j_str(line2_text, "text"),
        Some("    let ready = seatbelt && true;")
    );
    assert!(j_rect_contains(j_rect(line2), j_rect(line2_text)));
    assert!((j_rect(line2)[2] - j_rect(card)[2]).abs() <= 3.0);

    let route_card = j_by_key(elements, "code-block-1");
    assert_eq!(
        j_str(j_by_key(elements, "code-title-1"), "text"),
        Some("route.rs")
    );
    for (n, highlighted) in [(1, true), (2, false), (3, true)] {
        let line = j_by_key(elements, &format!("code-line-1-{n}"));
        let expected = if highlighted {
            "#1c3d30ff"
        } else {
            "#00000000"
        };
        assert_eq!(j_str(line, "fill"), Some(expected), "route.rs line {n}");
        assert!(j_rect_contains(j_rect(route_card), j_rect(line)));
    }
    let notes_card = j_by_key(elements, "code-block-2");
    assert_eq!(
        j_str(j_by_key(elements, "code-title-2"), "text"),
        Some("notes.rs")
    );
    assert!(
        elements.iter().all(|element| {
            !(j_rect_contains(j_rect(notes_card), j_rect(element))
                && j_str(element, "fill") == Some("#1c3d30ff"))
        }),
        "notes.rs has no highlighted rows"
    );

    // Accessibility tree: language group carries the language name, filename is visible text.
    let group =
        a11y_node(tree_a11y(&run.tree), "code-group-0").expect("language group in a11y tree");
    assert_eq!(j_str(group, "name"), Some("rust"));
    let a11y_title = a11y_node(tree_a11y(&run.tree), "code-title-0").expect("title in a11y tree");
    assert_eq!(j_str(a11y_title, "name"), Some("safety.rs"));
    assert_eq!(j_str(a11y_title, "role"), Some("label"));

    // PNG: deep-green card, highlight row, header ink/tag ink, and syntax colours from the
    // same dark Study SyntaxTheme the built-in Markdown code blocks use.
    let card_rect = j_rect(card);
    let bg_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#10231c"));
    assert!(bg_px > 15_000, "card #10231c pixels: {bg_px}");
    let row_px = count_rgb_in_rect(&rgba, width, height, j_rect(line2), rgb("#1c3d30"));
    assert!(row_px > 3_000, "highlight row #1c3d30 pixels: {row_px}");
    let ink_px = count_near_rgb_in_rect(&rgba, width, height, card_rect, rgb("#e6f1ea"), 30);
    assert!(ink_px > 100, "code/title ink pixels: {ink_px}");
    let tag_px = count_near_rgb_in_rect(&rgba, width, height, j_rect(tag), rgb("#8fae9f"), 35);
    assert!(tag_px > 10, "language tag muted ink pixels: {tag_px}");

    let syntax = SyntaxTheme::from_kit(&theme::study_kit(true));
    let keyword = rgb_from_color(syntax.color(Syntax::Keyword));
    let string = rgb_from_color(syntax.color(Syntax::String));
    let keyword_px = count_near_rgb_in_rect(&rgba, width, height, card_rect, keyword, 28);
    let string_px = count_near_rgb_in_rect(&rgba, width, height, card_rect, string, 28);
    assert!(
        keyword_px > 20,
        "keyword syntax pixels {keyword:?}: {keyword_px}"
    );
    assert!(
        string_px > 10,
        "string syntax pixels {string:?}: {string_px}"
    );
    assert_eq!(fixture_text("code-block-titled.md"), on_disk);
}

#[test]
fn headless_cli_renders_language_only_fixture_png_and_tree() {
    let run = run_cli(
        "language-only",
        &["--size", "390x800", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "code-block-language.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 800));
    let elements = tree_elements(&run.tree);

    let card = j_by_key(elements, "code-block-0");
    assert_eq!(j_str(card, "role"), Some("code"));
    assert_eq!(j_str(card, "fill"), Some("#10231cff"));
    assert_eq!(card.get("radius").and_then(Json::as_f64), Some(16.0));
    assert!(
        !j_has_key(elements, "code-title-0"),
        "omitted title shows no filename"
    );
    let tag = j_by_key(elements, "code-lang-0");
    assert!(j_rect_contains(j_rect(card), j_rect(tag)));
    let tag_texts: Vec<&Json> = elements
        .iter()
        .filter(|element| {
            j_str(element, "text") == Some("rust") && j_rect_contains(j_rect(card), j_rect(element))
        })
        .collect();
    assert_eq!(
        tag_texts.len(),
        1,
        "language tag text inside the enhanced card"
    );
    assert!(j_has_key(elements, "code-line-0-1"));
    assert_eq!(
        j_str(j_by_key(elements, "code-line-0-1"), "fill"),
        Some("#00000000")
    );
    assert_eq!(
        j_str(j_by_key(elements, "code-line-0-2"), "fill"),
        Some("#1c3d30ff")
    );
    assert_eq!(
        j_str(j_by_key(elements, "code-line-0-3"), "fill"),
        Some("#00000000")
    );
    let line2_text = j_by_key(elements, "code-text-0-2");
    assert_eq!(j_str(line2_text, "text"), Some("    println!(\"hi\");"));

    // The plain fence stays a built-in code panel (radius 14, no header keys).
    let panels: Vec<&Json> = elements
        .iter()
        .filter(|element| {
            j_str(element, "role") == Some("code") && j_str(element, "fill") == Some("#10231cff")
        })
        .collect();
    assert_eq!(panels.len(), 2, "enhanced card + plain built-in code panel");
    assert!(
        panels
            .iter()
            .any(|panel| panel.get("radius").and_then(Json::as_f64) == Some(14.0))
    );
    assert!(elements.iter().any(|element| {
        j_str(element, "role") == Some("text")
            && j_str(element, "text").is_some_and(|text| text.contains("fn plain()"))
    }));

    let card_rect = j_rect(card);
    let bg_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#10231c"));
    assert!(bg_px > 8_000, "card #10231c pixels: {bg_px}");
    let row_px = count_rgb_in_rect(
        &rgba,
        width,
        height,
        j_rect(j_by_key(elements, "code-line-0-2")),
        rgb("#1c3d30"),
    );
    assert!(row_px > 3_000, "highlight row #1c3d30 pixels: {row_px}");
    let syntax = SyntaxTheme::from_kit(&theme::study_kit(true));
    let keyword_px = count_near_rgb_in_rect(
        &rgba,
        width,
        height,
        card_rect,
        rgb_from_color(syntax.color(Syntax::Keyword)),
        28,
    );
    assert!(keyword_px > 10, "keyword syntax pixels: {keyword_px}");
}

#[test]
fn headless_cli_renders_malformed_fixture_png_and_tree() {
    let on_disk = fixture_text("code-block-malformed.md");
    let run = run_cli(
        "malformed",
        &["--size", "390x1000", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "code-block-malformed.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1000));
    let elements = tree_elements(&run.tree);

    let panels: Vec<&Json> = elements
        .iter()
        .filter(|element| {
            j_str(element, "role") == Some("code") && j_str(element, "fill") == Some("#10231cff")
        })
        .collect();
    assert_eq!(
        panels.len(),
        8,
        "eight malformed fences fall back to built-in code blocks"
    );
    for panel in &panels {
        assert_eq!(panel.get("radius").and_then(Json::as_f64), Some(14.0));
    }
    assert!(
        elements
            .iter()
            .all(|element| j_str(element, "fill") != Some("#1c3d30ff")),
        "no enhanced highlight row fill on the fallback path"
    );
    assert!(
        elements
            .iter()
            .all(|element| !j_has_key_prefix(element, "code-")),
        "no enhanced block keys on the fallback path"
    );
    let all_text = elements
        .iter()
        .filter_map(|element| j_str(element, "text"))
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "畸形围栏",
        "fn broken() {}",
        "fn zero() {}",
        "fn negative() {}",
        "fn word() {}",
        "fn open() {}",
        "fn unquoted() {}",
        "fn reversed() {}",
        "fn max_zero() {}",
    ] {
        assert!(
            all_text.contains(expected),
            "malformed tree text missing {expected:?}"
        );
    }
    for bad_title in [
        "broken.rs",
        "bad.rs",
        "neg.rs",
        "txt.rs",
        "extra.rs",
        "plain.rs",
    ] {
        assert!(
            !all_text.contains(bad_title),
            "{bad_title:?} must not render as filename"
        );
    }
    let bg_px: usize = panels
        .iter()
        .map(|panel| count_rgb_in_rect(&rgba, width, height, j_rect(panel), rgb("#10231c")))
        .sum();
    assert!(bg_px > 15_000, "fallback dark code panel pixels: {bg_px}");
    assert_eq!(fixture_text("code-block-malformed.md"), on_disk);
}

fn j_has_key_prefix(element: &Json, prefix: &str) -> bool {
    j_str(element, "key").is_some_and(|key| key.starts_with(prefix))
}

#[test]
fn headless_cli_unknown_language_paints_plain_ink_without_syntax_colors() {
    let root = TempRoot::new("unknown-cli");
    let source = "# 未知语言\n\n```mysterylang title=\"mystery.xyz\" {2}\nfn mystery() {\n    let secret = 42;\n}\n```\n";
    root.file("mystery.md", source);
    let root_str = root.path().to_str().expect("utf-8 temp root");
    let run = run_cli(
        "unknown",
        &["--size", "390x700", "--scale", "1"],
        &[
            ("AMARKDOWN_ROOT", root_str),
            ("AMARKDOWN_OPEN", "mystery.md"),
        ],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 700));
    let elements = tree_elements(&run.tree);

    let card = j_by_key(elements, "code-block-0");
    assert_eq!(j_str(card, "role"), Some("code"));
    assert_eq!(card.get("radius").and_then(Json::as_f64), Some(16.0));
    assert_eq!(
        j_str(j_by_key(elements, "code-title-0"), "text"),
        Some("mystery.xyz")
    );
    let tag_text = elements
        .iter()
        .find(|element| {
            j_str(element, "text") == Some("mysterylang")
                && j_rect_contains(j_rect(card), j_rect(element))
        })
        .expect("unknown language tag text");
    assert_eq!(j_str(tag_text, "color"), Some("#8fae9fff"));
    assert_eq!(
        j_str(j_by_key(elements, "code-line-0-2"), "fill"),
        Some("#1c3d30ff")
    );
    let line2 = j_by_key(elements, "code-text-0-2");
    assert_eq!(j_str(line2, "text"), Some("    let secret = 42;"));
    assert_eq!(j_str(line2, "color"), Some("#e6f1eaff"));

    let card_rect = j_rect(card);
    let bg_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#10231c"));
    assert!(bg_px > 8_000, "card #10231c pixels: {bg_px}");
    let row_px = count_rgb_in_rect(
        &rgba,
        width,
        height,
        j_rect(j_by_key(elements, "code-line-0-2")),
        rgb("#1c3d30"),
    );
    assert!(row_px > 3_000, "highlight row #1c3d30 pixels: {row_px}");
    let syntax = SyntaxTheme::from_kit(&theme::study_kit(true));
    for kind in [
        Syntax::Keyword,
        Syntax::String,
        Syntax::Number,
        Syntax::Function,
    ] {
        let target = rgb_from_color(syntax.color(kind));
        let px = count_near_rgb_in_rect(&rgba, width, height, card_rect, target, 20);
        assert_eq!(
            px, 0,
            "unknown language must not paint {kind:?} syntax colour {target:?}"
        );
    }
}

#[test]
fn range_and_max_lines_metadata_edge_cases_and_huge_ranges_stay_bounded() {
    let root = TempRoot::new("code-grammar");
    let source = r#"# 元数据

```rust title="huge.rs" {1-1000000000,2}
fn a() {}
fn b() {}
fn c() {}
```

```rust { 1-2 , 4 }
one
two
three
four
```

```rust max-lines=2 max-lines=3
fn dup_max() {}
```

```rust max-lines=-1
fn neg_max() {}
```

```rust max-lines=2x
fn bad_max() {}
```

```rust title="x.rs" {1} junk
fn junk() {}
```
"#;
    root.file("grammar.md", source);
    let rt = open_in(root.path(), "grammar.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    // A huge inclusive range stays compact and clamps to the three code lines.
    let huge = code_card(&elements, "huge.rs");
    assert!(huge.radius >= 16.0 - 0.05);
    for line in ["fn a() {}", "fn b() {}", "fn c() {}"] {
        assert_line_highlighted(&elements, line, true);
        assert!(rect_contains(huge.rect, text_exact(&elements, line).rect));
    }
    assert_eq!(
        elements
            .iter()
            .filter(|element| {
                !element.exiting
                    && element.role == "text"
                    && element
                        .text
                        .as_deref()
                        .is_some_and(|text| text.starts_with("fn "))
                    && rect_contains(huge.rect, element.rect)
            })
            .count(),
        3,
        "only the three real code lines are rendered inside the huge-range card"
    );

    // Mixed single/range selection with spaces around comma items.
    let second = code_card(&elements, "one");
    assert!(second.radius >= 16.0 - 0.05);
    for (line, highlighted) in [
        ("one", true),
        ("two", true),
        ("three", false),
        ("four", true),
    ] {
        assert_line_highlighted(&elements, line, highlighted);
    }

    // Duplicate/invalid max-lines and unknown trailing tokens fall back to built-in blocks.
    for body in [
        "fn dup_max() {}",
        "fn neg_max() {}",
        "fn bad_max() {}",
        "fn junk() {}",
    ] {
        let card = code_card(&elements, body);
        assert!(
            near(card.radius, 14.0),
            "malformed fence {body:?} falls back to a built-in code panel, got radius {}",
            card.radius
        );
    }
    let all_code: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(all_code.len(), 6, "2 enhanced cards + 4 built-in fallbacks");
    assert_eq!(
        all_code
            .iter()
            .filter(|panel| near(panel.radius, 14.0))
            .count(),
        4
    );
    assert!(
        elements.iter().all(|element| !element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("x.rs"))),
        "junk trailing token rejects the title too"
    );
}

#[test]
fn max_lines_none_duplicate_and_invalid_attributes_keep_expected_fallbacks() {
    let root = TempRoot::new("max-lines-attrs");
    let source = r#"# 元数据边界

```rust title="full.rs" max-lines=none
fn full_one() {}
fn full_two() {}
fn full_three() {}
```

```rust max-lines=1 max-lines=2
fn dup_attr() {}
```

```rust max-lines=0
fn zero_attr() {}
```

```rust max-lines=notanumber
fn word_attr() {}
```
"#;
    root.file("attrs.md", source);
    let rt = open_in(root.path(), "attrs.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    // max-lines=none is an enhanced card showing every line and no toggle.
    let full = code_card(&elements, "full.rs");
    assert!(full.radius >= 16.0 - 0.05);
    assert_eq!(
        full.accessible_name.as_deref(),
        Some(strings::code_block_label("rust", Some("full.rs")).as_str())
    );
    for line in ["fn full_one() {}", "fn full_two() {}", "fn full_three() {}"] {
        assert!(has_text(&elements, line));
        assert!(rect_contains(full.rect, text_exact(&elements, line).rect));
    }
    assert!(
        elements.iter().all(|element| {
            !(element.role == "button"
                && rect_contains(full.rect, element.rect)
                && element.accessible_name.as_deref().is_some_and(|name| {
                    name == strings::CODE_EXPAND || name == strings::CODE_COLLAPSE
                }))
        }),
        "max-lines=none shows no expand/collapse toggle"
    );

    // Duplicate max-lines attributes and zero/non-numeric values fall back to built-in panels.
    for body in ["fn dup_attr() {}", "fn zero_attr() {}", "fn word_attr() {}"] {
        let card = code_card(&elements, body);
        assert!(
            near(card.radius, 14.0),
            "malformed max-lines fence {body:?} falls back to built-in panel, got {}",
            card.radius
        );
    }
    assert_eq!(
        elements
            .iter()
            .filter(|element| {
                element.role == "code"
                    && element.fill == color("#10231c")
                    && element.radius >= 16.0 - 0.05
            })
            .count(),
        1,
        "only the max-lines=none block renders as an enhanced card"
    );
}
