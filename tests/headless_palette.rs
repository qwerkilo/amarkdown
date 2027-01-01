//! Ticket 08 acceptance tests, driven through the single headless Rune app seam: typing `/` or
//! tapping the round `/` button opens the 书房 slash palette, selecting a command inserts its
//! fenced snippet at the caret, and dismissal leaves the document untouched.

mod common;

use common::*;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use amarkdown::app::Screen;
use amarkdown::strings;
use amarkdown::theme::StudyPalette;
use rune::{Key, KeyEvent, Mods, Runtime, TextEdit};
use rune_json::Value as Json;

/// Standard snippets expected from each command (spec + tickets 05/06/07 grammars).
const TABS_SNIPPET: &str =
    "\n\n<!-- tabs -->\n# | 标签一\n- 内容一\n\n# | 标签二\n- 内容二\n<!-- /tabs -->\n";
const FOLD_SNIPPET: &str =
    "\n\n<!-- fold -->\n**补充备注…**\n\n展开查看补充说明。\n<!-- /fold -->\n";
const CODE_SNIPPET: &str =
    "\n\n```rust title=\"demo.rs\" {1}\nfn main() {\n    println!(\"hi\");\n}\n```\n";

// ---------------------------------------------------------------------------------------------
// Slice 1: typing `/` in the focused editor opens the palette and never inserts the slash.
// ---------------------------------------------------------------------------------------------

#[test]
fn typing_slash_opens_palette_without_inserting_slash_and_keeps_caret() {
    let root = TempRoot::new("slash-trigger");
    root.file("note.md", "# 标题\n\n正文。");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    type_text(&mut rt, "甲");
    let before = "# 标题\n\n正文。甲";
    assert_eq!(rt.state.session.source(), before);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "palette stays closed before typing `/`"
    );

    // Typing `/` is intercepted before the editor sees it: no slash is inserted, palette opens.
    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    assert_eq!(
        rt.state.session.source(),
        before,
        "slash must not enter source"
    );
    assert_eq!(
        textbox_text(&rt),
        before,
        "slash must not enter editor text"
    );
    assert_eq!(rt.state.surface.screen(), Screen::Edit);
    let palette = rt
        .find_by_role("dialog", "插入块")
        .expect("palette opens on /");
    assert_eq!(palette.label.as_deref(), Some("插入块"));

    // Esc closes without touching source, and the caret stayed right after 甲.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "Esc closes the palette"
    );
    assert_eq!(rt.state.session.source(), before);
    assert_eq!(textbox_text(&rt), before);
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused,
        "dismissing the palette leaves focus in the editor"
    );
    type_text(&mut rt, "乙");
    assert_eq!(
        rt.state.session.source(),
        format!("{before}乙"),
        "caret did not move when `/` opened the palette"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 2: the round `/` button beside the 预览 FAB opens the same palette; outside press and Esc
// dismiss it without changing source.
// ---------------------------------------------------------------------------------------------

#[test]
fn slash_button_opens_palette_and_outside_or_esc_dismiss_keeps_source() {
    let root = TempRoot::new("button");
    let original = "# 标题\n\n正文。";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);

    let p = StudyPalette::for_theme(false);
    let elements = rt.elements();
    let fab = rt
        .find_by_role("button", strings::PREVIEW)
        .expect("preview FAB")
        .clone();
    let slash = rt
        .find_by_role("button", strings::PALETTE_OPEN)
        .expect("slash button")
        .clone();
    assert_eq!(slash.role, "button");
    assert_eq!(slash.label.as_deref(), Some(strings::PALETTE_OPEN));
    assert_eq!(
        slash.accessible_name.as_deref(),
        Some(strings::PALETTE_OPEN)
    );
    assert!(slash.focusable);
    assert_eq!(slash.fill, p.paper, "paper fill");
    assert_eq!(slash.border_color, Some(p.border), "hairline border");
    assert!(slash.radius >= 22.95, "round pill: radius {}", slash.radius);
    assert!(
        near(slash.rect[2], 46.0) && near(slash.rect[3], 46.0),
        "46pt round target: {:?}",
        slash.rect
    );
    // Immediately left of the accent FAB: 12pt gap, vertically centred on the 54pt FAB.
    let slash_right = slash.rect[0] + slash.rect[2];
    assert!(
        near(fab.rect[0] - slash_right, 12.0),
        "slash button sits 12pt left of the FAB: slash right {slash_right}, fab left {}",
        fab.rect[0]
    );
    let slash_mid = slash.rect[1] + slash.rect[3] / 2.0;
    let fab_mid = fab.rect[1] + fab.rect[3] / 2.0;
    assert!(near(slash_mid, fab_mid), "vertically aligned with FAB");
    // The FAB itself stays anchored bottom-right (16pt / 20pt) and 54pt tall.
    assert!(near(WINDOW.0 - (fab.rect[0] + fab.rect[2]), 16.0));
    assert!(near(WINDOW.1 - (fab.rect[1] + fab.rect[3]), 20.0));
    assert!(near(fab.rect[3], 54.0));
    // The button draws a monospace `/` glyph.
    let glyph = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some("/")
                && element.path.starts_with(&format!("{}/", slash.path))
        })
        .expect("`/` text inside the round button");
    assert_eq!(glyph.text, Some("/".to_owned()));
    // Tapping it opens the palette above the FAB, bottom-right, 248pt wide, without editing.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    assert_eq!(rt.state.surface.screen(), Screen::Edit);
    assert_eq!(rt.state.session.source(), original);
    assert_eq!(textbox_text(&rt), original);
    let palette = rt
        .find_by_role("dialog", strings::PALETTE_TITLE)
        .expect("slash palette dialog")
        .clone();
    assert_eq!(palette.role, "dialog");
    assert_eq!(palette.label.as_deref(), Some(strings::PALETTE_TITLE));
    assert!(
        near(palette.rect[2], 248.0),
        "palette width {}",
        palette.rect[2]
    );
    assert!(
        near(palette.rect[0] + palette.rect[2], fab.rect[0] + fab.rect[2]),
        "palette right edge aligns with the FAB right edge: {:?}",
        palette.rect
    );
    assert!(
        near(fab.rect[1] - (palette.rect[1] + palette.rect[3]), 12.0),
        "palette floats 12pt above the FAB: palette {:?}, fab {:?}",
        palette.rect,
        fab.rect
    );
    assert!(palette.rect[0] >= 0.0 && palette.rect[1] >= 0.0);

    // Tapping outside on blank canvas (behind the dismiss scrim) closes without modifying source.
    rt.pointer_down(6.0, 420.0);
    rt.pointer_up(6.0, 420.0);
    advance(&mut rt, 0.2);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "outside press closes the palette"
    );
    assert_eq!(rt.state.surface.screen(), Screen::Edit);
    assert_eq!(rt.state.session.source(), original);
    assert_eq!(textbox_text(&rt), original);

    // Opening via the button and pressing Esc also closes with source untouched.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(rt.find_by_role("dialog", "插入块").is_ok());
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "Esc closes the palette"
    );
    assert_eq!(rt.state.session.source(), original);
    assert_eq!(textbox_text(&rt), original);
    assert!(rt.find_by_role("textbox", "Markdown 源码").is_ok());
}

// ---------------------------------------------------------------------------------------------
// Slice 3: fixed twelve-item 书房 bubble in two groups: title, group headings, divider, icon
// squares, names, mono syntax hints; no search.
// ---------------------------------------------------------------------------------------------

#[test]
fn palette_lists_twelve_commands_in_groups_with_icons_names_and_syntax_hints() {
    let root = TempRoot::new("items");
    root.file("note.md", "# 标题\n\n正文。");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);

    let p = StudyPalette::for_theme(false);
    let palette = rt
        .find_by_role("dialog", strings::PALETTE_TITLE)
        .expect("slash palette dialog");
    let palette_path = format!("{}/", palette.path);
    assert_eq!(palette.role, "dialog");
    assert_eq!(palette.label.as_deref(), Some(strings::PALETTE_TITLE));
    assert_eq!(palette.fill, p.paper, "paper bubble fill");
    assert_eq!(
        palette.border_color,
        Some(p.border),
        "hairline bubble border"
    );
    assert!(
        near(palette.radius, 18.0),
        "bubble radius {}",
        palette.radius
    );
    assert!(
        near(palette.rect[2], 248.0),
        "palette stays 248pt wide: {}",
        palette.rect[2]
    );

    // Title and both group headers are visible muted copy inside the bubble, in order.
    let find_copy = |needle: &str| {
        let elements = rt.elements();
        elements
            .iter()
            .find(|element| {
                !element.exiting
                    && element.text.as_deref() == Some(needle)
                    && element.path.starts_with(&palette_path)
            })
            .unwrap_or_else(|| panic!("palette copy {needle:?}"))
            .clone()
    };
    let title = find_copy(strings::PALETTE_TITLE);
    let upstream = find_copy(strings::PALETTE_GROUP_UPSTREAM);
    let markdown = find_copy(strings::PALETTE_GROUP_MARKDOWN);
    for header in [&title, &upstream, &markdown] {
        assert_eq!(header.text_color, Some(p.muted));
    }
    for (header, label) in [
        (&upstream, strings::PALETTE_GROUP_UPSTREAM),
        (&markdown, strings::PALETTE_GROUP_MARKDOWN),
    ] {
        assert_eq!(
            header.role, "heading",
            "group header {label:?} is a heading"
        );
        assert_eq!(header.level, Some(2), "group header {label:?} level");
        assert_eq!(
            header.accessible_name.as_deref(),
            Some(label),
            "group header {label:?} accessible name"
        );
    }
    assert!(title.rect[1] < upstream.rect[1]);
    assert!(upstream.rect[1] < markdown.rect[1]);

    let expected = [
        (
            strings::PALETTE_TABS_NAME,
            strings::PALETTE_TABS_SYNTAX,
            strings::PALETTE_TABS_DESC,
        ),
        (
            strings::PALETTE_FOLD_NAME,
            strings::PALETTE_FOLD_SYNTAX,
            strings::PALETTE_FOLD_DESC,
        ),
        (
            strings::PALETTE_CODE_NAME,
            strings::PALETTE_CODE_SYNTAX,
            strings::PALETTE_CODE_DESC,
        ),
        (
            strings::PALETTE_IMAGE_NAME,
            strings::PALETTE_IMAGE_SYNTAX,
            strings::PALETTE_IMAGE_DESC,
        ),
        (
            strings::PALETTE_UNORDERED_LIST_NAME,
            strings::PALETTE_UNORDERED_LIST_SYNTAX,
            strings::PALETTE_UNORDERED_LIST_DESC,
        ),
        (
            strings::PALETTE_ORDERED_LIST_NAME,
            strings::PALETTE_ORDERED_LIST_SYNTAX,
            strings::PALETTE_ORDERED_LIST_DESC,
        ),
        (
            strings::PALETTE_TASK_LIST_NAME,
            strings::PALETTE_TASK_LIST_SYNTAX,
            strings::PALETTE_TASK_LIST_DESC,
        ),
        (
            strings::PALETTE_QUOTE_NAME,
            strings::PALETTE_QUOTE_SYNTAX,
            strings::PALETTE_QUOTE_DESC,
        ),
        (
            strings::PALETTE_TABLE_NAME,
            strings::PALETTE_TABLE_SYNTAX,
            strings::PALETTE_TABLE_DESC,
        ),
        (
            strings::PALETTE_DIVIDER_NAME,
            strings::PALETTE_DIVIDER_SYNTAX,
            strings::PALETTE_DIVIDER_DESC,
        ),
        (
            strings::PALETTE_MATH_NAME,
            strings::PALETTE_MATH_SYNTAX,
            strings::PALETTE_MATH_DESC,
        ),
        (
            strings::PALETTE_MERMAID_NAME,
            strings::PALETTE_MERMAID_SYNTAX,
            strings::PALETTE_MERMAID_DESC,
        ),
    ];
    let elements = rt.elements();
    let order: Vec<String> = elements
        .iter()
        .filter(|element| {
            !element.exiting && element.role == "button" && element.path.starts_with(&palette_path)
        })
        .filter_map(|element| element.accessible_name.clone())
        .collect();
    assert_eq!(
        order,
        expected
            .iter()
            .map(|(name, _, _)| (*name).to_owned())
            .collect::<Vec<_>>(),
        "twelve commands in fixed display order, upstream four then standard Markdown eight"
    );

    let mut previous_y = f32::NEG_INFINITY;
    for (name, syntax, help) in expected {
        let item = rt
            .find_by_role_in(&palette.path, "button", name)
            .unwrap_or_else(|err| panic!("palette command {name:?}: {err}"));
        let item_path = format!("{}/", item.path);
        assert_eq!(item.role, "button");
        assert_eq!(item.label.as_deref(), Some(name));
        assert_eq!(item.accessible_name.as_deref(), Some(name));
        assert_eq!(item.help.as_deref(), Some(help));
        assert!(item.focusable);
        assert!(
            item.rect[0] >= palette.rect[0] - 0.1
                && item.rect[0] + item.rect[2] <= palette.rect[0] + palette.rect[2] + 0.1
                && item.rect[1] >= palette.rect[1] - 0.1
                && item.rect[1] + item.rect[3] <= palette.rect[1] + palette.rect[3] + 0.1,
            "{name} lies inside the 248pt bubble on the default viewport: {:?} in {:?}",
            item.rect,
            palette.rect
        );
        assert!(
            item.rect[1] > previous_y,
            "palette items stack in fixed order: {name}"
        );
        previous_y = item.rect[1];

        // Tinted 32pt icon square with a 16pt accent icon.
        let icon_square = elements
            .iter()
            .find(|element| {
                element.path.starts_with(&item_path)
                    && element.fill == p.accent_surface
                    && near(element.rect[2], 32.0)
                    && near(element.rect[3], 32.0)
            })
            .unwrap_or_else(|| panic!("{name} tinted icon square"));
        assert!(near(icon_square.radius, 10.0));
        let icon = elements
            .iter()
            .find(|element| {
                element.role == "icon"
                    && element.path.starts_with(&format!("{}/", icon_square.path))
            })
            .unwrap_or_else(|| panic!("{name} vector icon"));
        assert!(near(icon.rect[2], 16.0) && near(icon.rect[3], 16.0));

        // Name in ink and the literal syntax token in muted monospace on the right.
        let name_text = elements
            .iter()
            .find(|element| {
                element.path.starts_with(&item_path) && element.text.as_deref() == Some(name)
            })
            .unwrap_or_else(|| panic!("{name} name text"));
        assert_eq!(name_text.text_color, Some(p.ink));
        let hint = elements
            .iter()
            .find(|element| {
                element.path.starts_with(&item_path) && element.text.as_deref() == Some(syntax)
            })
            .unwrap_or_else(|| panic!("{name} syntax hint {syntax:?}"));
        assert_eq!(hint.text_color, Some(p.muted));
        let hint_style = hint.text_style.as_ref().expect("syntax hint text style");
        let family = hint_style.family.as_deref().unwrap_or("").to_lowercase();
        assert!(
            family.contains("mono") || family.contains("courier") || family.contains("code"),
            "syntax hint is monospace: {:?}",
            hint_style.family
        );
        assert!(near(hint_style.size, 10.0), "hint size {}", hint_style.size);
        assert!(
            hint.rect[0] > name_text.rect[0] + name_text.rect[2] - 0.5,
            "hint sits to the right of the name"
        );
    }

    // The first four commands sit under 上游块, the new eight under 标准 Markdown, with a
    // hairline group separator between them.
    let image = rt
        .find_by_role_in(&palette.path, "button", strings::PALETTE_IMAGE_NAME)
        .expect("image command");
    let first_new = rt
        .find_by_role_in(
            &palette.path,
            "button",
            strings::PALETTE_UNORDERED_LIST_NAME,
        )
        .expect("unordered-list command");
    assert!(
        upstream.rect[1]
            < rt.find_by_role_in(&palette.path, "button", strings::PALETTE_TABS_NAME)
                .unwrap()
                .rect[1]
    );
    assert!(image.rect[1] + image.rect[3] <= markdown.rect[1] + 0.5);
    assert!(markdown.rect[1] < first_new.rect[1]);
    let divider = rt
        .elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.path.starts_with(&palette_path)
                && element.fill == p.border
                && near(element.rect[3], 1.0)
                && element.rect[1] >= image.rect[1] + image.rect[3] - 0.5
                && element.rect[1] <= markdown.rect[1]
        })
        .expect("group divider between 上游块 and 标准 Markdown");
    assert_eq!(
        divider.role, "separator",
        "group divider separator semantics"
    );
    assert!(
        divider.rect[2] > 150.0,
        "group divider spans the bubble body"
    );

    // Exactly twelve command buttons; no close/search controls.
    let palette_buttons = rt
        .elements()
        .into_iter()
        .filter(|element| {
            !element.exiting && element.role == "button" && element.path.starts_with(&palette_path)
        })
        .count();
    assert_eq!(palette_buttons, 12, "twelve commands, no close/search");
    assert!(
        rt.elements()
            .iter()
            .all(|element| !(element.role == "textbox" && element.path.starts_with(&palette_path))),
        "no search filter in the palette"
    );

    let a11y = rt.accessibility_json().to_string();
    for expected in [
        strings::PALETTE_TITLE,
        strings::PALETTE_GROUP_UPSTREAM,
        strings::PALETTE_GROUP_MARKDOWN,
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
        strings::PALETTE_TABLE_DESC,
        strings::PALETTE_MERMAID_DESC,
    ] {
        assert!(
            a11y.contains(expected),
            "palette accessibility tree missing {expected:?}"
        );
    }
}

fn reveal_palette_command(rt: &mut Runtime<amarkdown::State>, viewport: (f32, f32), name: &str) {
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
fn palette_scrolls_vertically_to_insert_each_new_command_on_narrow_and_keyboard_viewports() {
    let cases = [
        (
            strings::PALETTE_UNORDERED_LIST_NAME,
            strings::SNIPPET_UNORDERED_LIST,
        ),
        (
            strings::PALETTE_ORDERED_LIST_NAME,
            strings::SNIPPET_ORDERED_LIST,
        ),
        (strings::PALETTE_TASK_LIST_NAME, strings::SNIPPET_TASK_LIST),
        (strings::PALETTE_QUOTE_NAME, strings::SNIPPET_QUOTE),
        (strings::PALETTE_TABLE_NAME, strings::SNIPPET_TABLE),
        (strings::PALETTE_DIVIDER_NAME, strings::SNIPPET_DIVIDER),
        (strings::PALETTE_MATH_NAME, strings::SNIPPET_MATH),
        (strings::PALETTE_MERMAID_NAME, strings::SNIPPET_MERMAID),
    ];
    for (name, snippet) in cases {
        let root = TempRoot::new("palette-new-command");
        root.file("note.md", "前");
        let mut rt = launch_in_viewport(root.path(), (360.0, 640.0));
        open_doc(&mut rt, "note.md");
        tap_button(&mut rt, strings::SOURCE);
        ensure_editor_focused(&mut rt);
        tap_button(&mut rt, strings::PALETTE_OPEN);
        advance(&mut rt, 0.4);
        let dialog = rt
            .find_by_role("dialog", strings::PALETTE_TITLE)
            .expect("palette dialog");
        assert!(
            near(dialog.rect[2], 248.0),
            "palette stays 248pt wide on the short viewport: {}",
            dialog.rect[2]
        );
        assert!(
            dialog.rect[0] >= -0.5
                && dialog.rect[1] >= -0.5
                && dialog.rect[0] + dialog.rect[2] <= 360.5
                && dialog.rect[1] + dialog.rect[3] <= 640.5,
            "palette bubble fits the 360x640 viewport: {:?}",
            dialog.rect
        );
        // On a short viewport the bottom commands start scrolled out of view.
        let mermaid = rt
            .find_by_role("button", strings::PALETTE_MERMAID_NAME)
            .expect("mermaid command exists in the scrollable list");
        assert!(
            mermaid.rect[1] + mermaid.rect[3] > dialog.rect[1] + dialog.rect[3] - 1.0,
            "bottom command is below the visible scroll viewport before scrolling: {:?} in {:?}",
            mermaid.rect,
            dialog.rect
        );
        reveal_palette_command(&mut rt, (360.0, 640.0), name);
        let item = rt.find_by_role("button", name).expect("revealed command");
        assert!(
            item.rect[1] >= dialog.rect[1] - 0.5
                && item.rect[1] + item.rect[3] <= dialog.rect[1] + dialog.rect[3] + 0.5,
            "{name} is scrolled into the palette viewport: {:?} in {:?}",
            item.rect,
            dialog.rect
        );
        rt.click_by_role("button", name);
        advance(&mut rt, 0.15);
        assert!(
            rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
            "selecting {name} closes the palette"
        );
        let inserted = format!("前{snippet}");
        assert_eq!(textbox_text(&rt), inserted, "{name} inserts its template");
        assert!(
            rt.find_by_role("textbox", strings::EDITOR_LABEL)
                .expect("editor")
                .focused,
            "{name} returns focus to the editor"
        );
        assert!(has_text(&rt.elements(), strings::SAVING));
        assert_eq!(
            root.bytes("note.md"),
            "前".as_bytes(),
            "{name} write is debounced"
        );
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), inserted.as_bytes());
        assert!(has_text(&rt.elements(), strings::SAVED));
    }

    // With the software keyboard open the palette stays above the keyboard/FAB and scrolls.
    let root = TempRoot::new("palette-keyboard");
    root.file("note.md", "前");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    rt.set_keyboard_inset(300.0);
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    let dialog = rt
        .find_by_role("dialog", strings::PALETTE_TITLE)
        .expect("palette dialog above keyboard");
    assert!(
        dialog.rect[1] >= -0.5 && dialog.rect[1] + dialog.rect[3] <= 844.0 - 300.0 + 0.5,
        "palette stays above the 300pt keyboard: {:?}",
        dialog.rect
    );
    reveal_palette_command(&mut rt, (390.0, 844.0), strings::PALETTE_MERMAID_NAME);
    rt.click_by_role("button", strings::PALETTE_MERMAID_NAME);
    advance(&mut rt, 0.15);
    assert_eq!(textbox_text(&rt), format!("前{}", strings::SNIPPET_MERMAID));
}

#[test]
fn palette_commands_are_keyboard_activatable_and_a11y_grouped() {
    let root = TempRoot::new("palette-keyboard-action");
    root.file("note.md", "前");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    let a11y = rt.accessibility_json().to_string();
    for expected in [
        strings::PALETTE_GROUP_UPSTREAM,
        strings::PALETTE_GROUP_MARKDOWN,
        strings::PALETTE_TABLE_NAME,
        strings::PALETTE_MERMAID_NAME,
        strings::PALETTE_TABLE_DESC,
        strings::PALETTE_MERMAID_DESC,
    ] {
        assert!(
            a11y.contains(expected),
            "accessibility tree missing {expected:?}"
        );
    }
    let table = rt
        .find_by_role("button", strings::PALETTE_TABLE_NAME)
        .expect("table command");
    assert!(table.focusable);
    rt.focus_by_role("button", strings::PALETTE_TABLE_NAME);
    advance(&mut rt, 0.1);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.15);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
    assert_eq!(
        textbox_text(&rt),
        format!("前{}", strings::SNIPPET_TABLE),
        "Return on a focused palette command inserts its template"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("editor")
            .focused
    );
    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        format!("前{}", strings::SNIPPET_TABLE).as_bytes()
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 4: choosing an item inserts its snippet at the caret, closes the palette, keeps editing
// focus after the snippet, and triggers the existing debounced autosave.
// ---------------------------------------------------------------------------------------------

#[test]
fn selecting_tabs_inserts_snippet_at_caret_closes_palette_and_autosaves() {
    let root = TempRoot::new("insert-tabs");
    root.file("note.md", "开头结尾");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Move the caret between 开头 and 结尾 (caret starts at end after opening the document).
    press_key(&mut rt, Key::Left);
    press_key(&mut rt, Key::Left);
    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    assert!(
        rt.find_by_role("dialog", "插入块").is_ok(),
        "typing / opens the palette"
    );
    assert_eq!(rt.state.session.source(), "开头结尾", "slash is not kept");

    rt.click_by_role("button", "内容标签");
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "selection closes the palette"
    );
    assert_eq!(
        rt.state.surface.screen(),
        Screen::Edit,
        "stays on edit screen"
    );
    let inserted = format!("开头{TABS_SNIPPET}结尾");
    assert_eq!(
        rt.state.session.source(),
        inserted,
        "tabs snippet inserted at the caret"
    );
    assert_eq!(textbox_text(&rt), inserted);
    let elements = rt.elements();
    assert!(
        has_text(&elements, "保存中…"),
        "insertion arms the autosave status"
    );
    assert!(!has_text(&elements, "已自动保存"));
    assert_eq!(
        root.bytes("note.md"),
        "开头结尾".as_bytes(),
        "write is still debounced"
    );
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused,
        "focus returns to the editor after insertion"
    );

    // Caret ends at the end of the snippet: typing appends right after it, before 结尾.
    type_text(&mut rt, "后续");
    let final_source = format!("开头{TABS_SNIPPET}后续结尾");
    assert_eq!(rt.state.session.source(), final_source);

    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        final_source.as_bytes(),
        "debounced autosave writes the inserted snippet bytes"
    );
    let elements = rt.elements();
    assert!(has_text(&elements, "已自动保存"));
    assert!(!has_text(&elements, "保存中…"));
}

// ---------------------------------------------------------------------------------------------
// Slice 5: fold and enhanced-code commands insert their standard fences; the inserted rust and
// fold fences render in preview (collapsed fold, titled rust block with highlighted line 1).
// ---------------------------------------------------------------------------------------------

#[test]
fn selecting_fold_and_enhanced_code_inserts_standard_fences_that_render() {
    let p = StudyPalette::for_theme(false);
    let root = TempRoot::new("insert-fold-code");
    root.file("note.md", "内容");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Open via the round button (no slash input) and pick 折叠块.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "折叠块");
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert_eq!(rt.state.surface.screen(), Screen::Edit);
    let after_fold = format!("内容{FOLD_SNIPPET}");
    assert_eq!(rt.state.session.source(), after_fold);
    assert_eq!(textbox_text(&rt), after_fold);
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor after fold insert")
            .focused
    );

    // Open again and pick 增强代码块.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "增强代码块");
    advance(&mut rt, 0.1);
    let with_code = format!("内容{FOLD_SNIPPET}{CODE_SNIPPET}");
    assert_eq!(rt.state.session.source(), with_code);
    assert_eq!(textbox_text(&rt), with_code);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor after code insert")
            .focused
    );

    // Typing continues at the end of the code snippet.
    type_text(&mut rt, "完");
    let final_source = format!("{with_code}完");
    assert_eq!(rt.state.session.source(), final_source);
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), final_source.as_bytes());

    // Preview renders both inserted fences: collapsed fold summary and enhanced rust block.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.2);
    let fold_toggle = rt
        .find_by_role("button", "补充备注…")
        .expect("inserted fold summary toggle");
    assert_eq!(fold_toggle.role, "button");
    assert_eq!(fold_toggle.label.as_deref(), Some("补充备注…"));
    assert_eq!(fold_toggle.expanded, Some(false));
    assert!(fold_toggle.rect[2] > 0.0);
    assert!(
        rt.find_by_role("region", strings::FOLD).is_err(),
        "fold starts collapsed"
    );
    tap_button(&mut rt, "补充备注…");
    assert!(
        rt.elements()
            .iter()
            .any(|element| element.role == "region"
                && element.label.as_deref() == Some(strings::FOLD)),
        "tapping the inserted fold expands its body"
    );

    // Enhanced code block grammar: title demo.rs, language rust, line 1 highlighted.
    let elements = rt.elements();
    let code_block = rt
        .find_by_role("code", &strings::code_block_label("rust", Some("demo.rs")))
        .expect("inserted enhanced code block");
    assert_eq!(code_block.role, "code");
    assert!(has_text(&elements, "demo.rs"));
    assert!(has_text(&elements, "rust"));
    assert!(
        elements
            .iter()
            .any(|element| element.text.as_deref() == Some("fn main() {"))
    );
    assert!(
        elements
            .iter()
            .any(|element| element.text.as_deref() == Some("    println!(\"hi\");"))
    );
    let line_highlighted = |needle: &str| {
        let idx = elements
            .iter()
            .position(|element| element.text.as_deref() == Some(needle))
            .unwrap_or_else(|| panic!("code line {needle:?}"));
        let mut current = Some(idx);
        while let Some(index) = current {
            if elements[index].fill == p.code_highlight {
                return true;
            }
            current = elements[index].parent;
        }
        false
    };
    assert!(
        line_highlighted("fn main() {"),
        "line 1 highlighted by {{1}}"
    );
    assert!(!line_highlighted("    println!(\"hi\");"));
}

// ---------------------------------------------------------------------------------------------
// Slice 6: tabs and fold inserted from the palette render in preview (first tab active, fold
// collapsed); switching tabs/folds is UI-only and never edits source.
// ---------------------------------------------------------------------------------------------

#[test]
fn inserted_tabs_and_fold_render_in_preview_with_first_tab_active_and_fold_collapsed() {
    let p = StudyPalette::for_theme(false);
    let root = TempRoot::new("preview-inserted");
    let original = "# 笔记\n\n正文。";
    root.file("note.md", original);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Insert 内容标签 by typing `/` at the caret, then 折叠块 via the round button.
    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    rt.click_by_role("button", "内容标签");
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "折叠块");
    advance(&mut rt, 0.1);
    let source = format!("{original}{TABS_SNIPPET}{FOLD_SNIPPET}");
    assert_eq!(rt.state.session.source(), source);

    // Switch to preview: the inserted fences parse into real custom blocks.
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.3);
    let elements = rt.elements();
    let tablist = rt
        .find_by_role("tablist", strings::TABLIST)
        .expect("inserted tabs tablist");
    assert_eq!(tablist.role, "tablist");
    let tab1 = rt.find_by_role("tab", "标签一").expect("first tab");
    let tab2 = rt.find_by_role("tab", "标签二").expect("second tab");
    assert_eq!(tab1.role, "tab");
    assert_eq!(tab1.label.as_deref(), Some("标签一"));
    assert_eq!(tab2.role, "tab");
    assert_eq!(tab2.label.as_deref(), Some("标签二"));
    // First tab is active by default; its section body renders as Markdown list items.
    assert_eq!(tab1.fill, p.accent, "first tab selected");
    assert_eq!(tab2.fill, p.accent_surface, "second tab idle");
    assert_eq!(
        rt.find_by_role("tabpanel", strings::TAB_PANEL)
            .expect("tab panel")
            .role,
        "tabpanel"
    );
    assert!(
        has_text_containing(&elements, "内容一"),
        "first section body renders by default"
    );
    assert!(!has_text_containing(&elements, "内容二"));

    // Tapping the second pill switches bodies without editing source.
    rt.click_by_role("tab", "标签二");
    pump(&mut rt);
    advance(&mut rt, 0.5);
    let elements = rt.elements();
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    let tab1 = rt.find_by_role("tab", "标签一").expect("first tab");
    let tab2 = rt.find_by_role("tab", "标签二").expect("second tab");
    assert!(!tab1.item_selected);
    assert!(tab2.item_selected);
    assert_eq!(tab1.fill, p.accent_surface);
    assert_eq!(tab2.fill, p.accent);
    assert!(has_text_containing(&elements, "内容二"));
    assert!(!has_text_containing(&elements, "内容一"));
    assert_eq!(
        rt.state.session.source(),
        source,
        "tab switch never edits source"
    );

    // The inserted fold block (second custom block) starts collapsed with its summary line.
    let toggle = rt
        .find_by_role("button", "补充备注…")
        .expect("inserted fold toggle");
    assert_eq!(toggle.role, "button");
    assert_eq!(toggle.label.as_deref(), Some("补充备注…"));
    assert_eq!(toggle.expanded, Some(false));
    assert!(has_text(&elements, "补充备注…"));
    assert!(
        rt.find_by_role("region", strings::FOLD).is_err(),
        "inserted fold starts collapsed"
    );

    // Expanding shows the fold body; source stays untouched.
    tap_button(&mut rt, "补充备注…");
    let toggle = rt
        .find_by_role("button", "补充备注…")
        .expect("expanded fold toggle");
    assert_eq!(toggle.expanded, Some(true));
    let body = rt
        .find_by_role("region", strings::FOLD)
        .expect("expanded fold body region");
    assert!(body.rect[2] > 0.0);
    assert_eq!(
        rt.state.session.source(),
        source,
        "fold toggle never edits source"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 7: with no usable caret/edit state, insertion degrades to appending at the end of
// `source`, keeps the palette closing, refocuses the editor and keeps autosave working.
// ---------------------------------------------------------------------------------------------

#[test]
fn insertion_falls_back_to_appending_at_end_when_no_usable_caret() {
    // (a) No usable edit state (the editor model does not mirror the document yet).
    let root = TempRoot::new("fallback-state");
    root.file("note.md", "原文");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    rt.update(|s, _| {
        *s.session.editor_mut() = TextEdit::default();
    });
    rt.frame(0.0);
    assert_eq!(rt.state.session.source(), "原文");

    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "内容标签");
    advance(&mut rt, 0.1);
    let appended = format!("原文{TABS_SNIPPET}");
    assert_eq!(
        rt.state.session.source(),
        appended,
        "fallback appends at end"
    );
    assert_eq!(textbox_text(&rt), appended);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused,
        "fallback refocuses the editor"
    );
    type_text(&mut rt, "续");
    let after = format!("{appended}续");
    assert_eq!(rt.state.session.source(), after);
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), after.as_bytes());
    assert!(has_text(&rt.elements(), "已自动保存"));

    // (b) Out-of-range caret bytes on a synced editor also append at the end safely.
    let root = TempRoot::new("fallback-caret");
    root.file("note.md", "原文");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    rt.update(|s, _| {
        s.session.editor_mut().anchor = 99;
        s.session.editor_mut().focus = 99;
    });
    rt.frame(0.0);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "折叠块");
    advance(&mut rt, 0.1);
    let appended = format!("原文{FOLD_SNIPPET}");
    assert_eq!(rt.state.session.source(), appended);
    assert_eq!(textbox_text(&rt), appended);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused
    );
    type_text(&mut rt, "续");
    let after = format!("{appended}续");
    assert_eq!(rt.state.session.source(), after);
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), after.as_bytes());
}

// ---------------------------------------------------------------------------------------------
// Slice 8: selection replacement, extra `/` while open, pasted slash and IME composition.
// ---------------------------------------------------------------------------------------------

#[test]
fn selecting_command_replaces_current_selection_and_caret_follows_snippet() {
    let root = TempRoot::new("selection");
    root.file("note.md", "abcdef");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Select the trailing "ef" with Shift+Left twice.
    for _ in 0..2 {
        rt.key(KeyEvent {
            key: Key::Left,
            mods: Mods::SHIFT,
        });
        rt.frame(0.0);
    }
    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("dialog", "插入块").is_ok());
    assert_eq!(rt.state.session.source(), "abcdef");

    rt.click_by_role("button", "增强代码块");
    advance(&mut rt, 0.1);
    let expected = format!("abcd{CODE_SNIPPET}");
    assert_eq!(
        rt.state.session.source(),
        expected,
        "the selected text is replaced by the inserted snippet"
    );
    assert_eq!(textbox_text(&rt), expected);
    assert!(rt.find_by_role("textbox", "Markdown 源码").unwrap().focused);
    type_text(&mut rt, "完");
    assert_eq!(
        rt.state.session.source(),
        format!("{expected}完"),
        "caret ends after the inserted snippet"
    );
}

#[test]
fn button_opened_palette_inserts_at_current_caret_without_typing_slash() {
    let root = TempRoot::new("button-caret");
    root.file("note.md", "甲乙");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // Put the caret between 甲 and 乙, then open the palette only with the round button.
    press_key(&mut rt, Key::Left);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "内容标签");
    advance(&mut rt, 0.1);
    let expected = format!("甲{TABS_SNIPPET}乙");
    assert_eq!(
        rt.state.session.source(),
        expected,
        "button-opened palette inserts at the current caret"
    );
    assert!(rt.find_by_role("textbox", "Markdown 源码").unwrap().focused);
    type_text(&mut rt, "续");
    assert_eq!(rt.state.session.source(), format!("甲{TABS_SNIPPET}续乙"));
}

#[test]
fn extra_slash_while_open_and_pasted_slash_do_not_break_typing() {
    let root = TempRoot::new("slash-behavior");
    root.file("note.md", "x");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("dialog", "插入块").is_ok());

    // Another `/` while the palette is open keeps it open and still never enters source.
    type_text(&mut rt, "/");
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("dialog", "插入块").is_ok());
    assert_eq!(rt.state.session.source(), "x");
    assert_eq!(textbox_text(&rt), "x");

    // Esc closes, focus stays in the editor, normal typing continues.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert!(rt.find_by_role("textbox", "Markdown 源码").unwrap().focused);
    type_text(&mut rt, "正常");
    assert_eq!(rt.state.session.source(), "x正常");

    // Pasting text that contains `/` inserts it literally and does not trigger the palette.
    rt.paste("a/b");
    rt.frame(0.0);
    rt.frame(0.0);
    advance(&mut rt, 0.05);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "pasted slash does not open the palette"
    );
    assert_eq!(rt.state.session.source(), "x正常a/b");
    assert_eq!(textbox_text(&rt), "x正常a/b");
}

#[test]
fn ime_composition_slash_does_not_open_palette() {
    let root = TempRoot::new("ime");
    root.file("note.md", "x");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);

    // IME preedit during composition is not a plain slash key press.
    rt.ime(rune::Ime::Preedit("/".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "IME preedit slash does not open the palette"
    );
    assert_eq!(
        rt.state.session.source(),
        "x",
        "preedit is not committed to source"
    );

    // Even if a text key arrives while composing, the guard leaves it to the IME.
    rt.ime(rune::Ime::Preedit("a".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    rt.key(KeyEvent::from(Key::Text("/".into())));
    rt.frame(0.0);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "plain slash during composition is not intercepted"
    );

    rt.finish_composition();
    rt.frame(0.0);
    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "committing composed text does not open the palette"
    );
    assert!(
        rt.find_by_role("dialog", "插入块").is_err() && rt.state.session.source().contains('/'),
        "IME-committed slash lands as literal text: {:?}",
        rt.state.session.source()
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 9: headless binary CLI PNG + element tree for the open 书房 bubble over the editor.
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

fn run_cli(tag: &str, note_name: &str, note: &str, script: &str, args: &[&str]) -> CliOutput {
    let dir = std::env::temp_dir().join(format!(
        "amarkdown-palette-cli-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for headless run");
    std::fs::write(dir.join(note_name), note).expect("write note fixture");
    let script_path = dir.join("script.json");
    std::fs::write(&script_path, script).expect("write script");
    let png = dir.join("palette.png");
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
        .arg("--script")
        .arg(&script_path)
        .arg("--theme")
        .arg("light")
        .env("AMARKDOWN_ROOT", &dir)
        .env("AMARKDOWN_OPEN", note_name)
        .args(args);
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

fn rgb(hex_color: &str) -> [u8; 3] {
    let c = color(hex_color);
    let encode = |v: f32| {
        let linear = v.clamp(0.0, 1.0);
        let srgb = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [encode(c.r), encode(c.g), encode(c.b)]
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

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

fn j_f64(element: &Json, field: &str) -> Option<f64> {
    element.get(field).and_then(Json::as_f64)
}

#[test]
fn headless_cli_renders_palette_bubble_pixels_tree_and_shadows() {
    let script = r#"[{"t": 0.15, "type": "tap", "key": "nav-source", "hold": 0.03}, {"t": 0.5, "type": "tap", "key": "slash-button", "hold": 0.03}]"#;
    let run = run_cli(
        "bubble",
        "note.md",
        "# 笔记\n\n正文。",
        script,
        &["--size", "390x844", "--scale", "1", "--at", "1.3"],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 844));
    let elements = tree_elements(&run.tree);
    let p = StudyPalette::for_theme(false);
    let paper = p.paper.hex();
    let border = p.border.hex();
    let ink = p.ink.hex();
    let muted = p.muted.hex();
    let accent_surface = p.accent_surface.hex();
    let accent = p.accent.hex();

    // Bubble surface in the element tree: 248pt paper bubble, hairline border, radius 18, shadow.
    let palette = elements
        .iter()
        .find(|element| {
            j_str(element, "role") == Some("dialog")
                && j_str(element, "label") == Some(strings::PALETTE_TITLE)
        })
        .expect("palette dialog by role + label");
    assert_eq!(j_str(palette, "fill"), Some(paper.as_str()));
    assert_eq!(j_str(palette, "borderColor"), Some(border.as_str()));
    assert_eq!(j_f64(palette, "radius"), Some(18.0));
    let rect = j_rect(palette);
    let palette_path = format!(
        "{}/",
        j_str(palette, "path").expect("palette dialog has a tree path")
    );
    assert!((rect[2] - 248.0).abs() < 0.2, "bubble width {}", rect[2]);
    let fab = elements
        .iter()
        .find(|element| {
            j_str(element, "role") == Some("button")
                && j_str(element, "label") == Some(strings::PREVIEW)
        })
        .expect("preview FAB by role + label");
    let fab_rect = j_rect(fab);
    assert!(
        (rect[0] + rect[2] - (fab_rect[0] + fab_rect[2])).abs() < 0.2,
        "bubble right edge aligns with FAB right edge"
    );
    assert!(
        (fab_rect[1] - (rect[1] + rect[3]) - 12.0).abs() < 0.2,
        "bubble floats 12pt above the FAB"
    );
    let shadows = palette
        .get("shadows")
        .and_then(Json::as_array)
        .expect("bubble elevation shadow");
    assert!(!shadows.is_empty());
    assert_eq!(j_f64(&shadows[0], "y"), Some(8.0));
    assert_eq!(j_f64(&shadows[0], "blur"), Some(24.0));

    // Round `/` button: paper, hairline border, its own lighter elevation shadow, `/` glyph.
    let slash = elements
        .iter()
        .find(|element| {
            j_str(element, "role") == Some("button")
                && j_str(element, "label") == Some(strings::PALETTE_OPEN)
        })
        .expect("slash button by role + label");
    assert_eq!(j_str(slash, "fill"), Some(paper.as_str()));
    assert_eq!(j_str(slash, "borderColor"), Some(border.as_str()));
    let slash_shadows = slash
        .get("shadows")
        .and_then(Json::as_array)
        .expect("slash button elevation shadow");
    assert!(!slash_shadows.is_empty());
    assert_eq!(j_f64(&slash_shadows[0], "y"), Some(4.0));
    assert_eq!(j_f64(&slash_shadows[0], "blur"), Some(12.0));

    // Fixed twelve commands in two groups: title, headings/separator, names and real Markdown
    // syntax hints in the tree (located through roles, labels and text, not internal keys).
    let in_palette = |element: &&Json| {
        j_str(element, "path").is_some_and(|path| path.starts_with(&palette_path))
    };
    let title = elements
        .iter()
        .find(|element| {
            j_str(element, "text") == Some(strings::PALETTE_TITLE) && in_palette(element)
        })
        .expect("palette title text");
    assert_eq!(j_str(title, "text"), Some(strings::PALETTE_TITLE));
    for (label, level) in [
        (strings::PALETTE_GROUP_UPSTREAM, 2.0),
        (strings::PALETTE_GROUP_MARKDOWN, 2.0),
    ] {
        let header = elements
            .iter()
            .find(|element| j_str(element, "text") == Some(label) && in_palette(element))
            .unwrap_or_else(|| panic!("palette group heading {label:?}"));
        assert_eq!(j_str(header, "role"), Some("heading"));
        assert_eq!(j_f64(header, "level"), Some(level));
    }
    let divider = elements
        .iter()
        .find(|element| j_str(element, "role") == Some("separator") && in_palette(element))
        .expect("palette group separator");
    assert_eq!(j_str(divider, "fill"), Some(border.as_str()));

    let expected = [
        (strings::PALETTE_TABS_NAME, strings::PALETTE_TABS_SYNTAX),
        (strings::PALETTE_FOLD_NAME, strings::PALETTE_FOLD_SYNTAX),
        (strings::PALETTE_CODE_NAME, strings::PALETTE_CODE_SYNTAX),
        (strings::PALETTE_IMAGE_NAME, strings::PALETTE_IMAGE_SYNTAX),
        (
            strings::PALETTE_UNORDERED_LIST_NAME,
            strings::PALETTE_UNORDERED_LIST_SYNTAX,
        ),
        (
            strings::PALETTE_ORDERED_LIST_NAME,
            strings::PALETTE_ORDERED_LIST_SYNTAX,
        ),
        (
            strings::PALETTE_TASK_LIST_NAME,
            strings::PALETTE_TASK_LIST_SYNTAX,
        ),
        (strings::PALETTE_QUOTE_NAME, strings::PALETTE_QUOTE_SYNTAX),
        (strings::PALETTE_TABLE_NAME, strings::PALETTE_TABLE_SYNTAX),
        (
            strings::PALETTE_DIVIDER_NAME,
            strings::PALETTE_DIVIDER_SYNTAX,
        ),
        (strings::PALETTE_MATH_NAME, strings::PALETTE_MATH_SYNTAX),
        (
            strings::PALETTE_MERMAID_NAME,
            strings::PALETTE_MERMAID_SYNTAX,
        ),
    ];
    let palette_buttons: Vec<&Json> = elements
        .iter()
        .filter(|element| j_str(element, "role") == Some("button") && in_palette(element))
        .collect();
    assert_eq!(palette_buttons.len(), 12, "twelve grouped commands");
    let labels: Vec<&str> = palette_buttons
        .iter()
        .filter_map(|element| j_str(element, "label"))
        .collect();
    assert_eq!(
        labels,
        expected.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        "commands stay in upstream-four then standard-Markdown-eight order"
    );
    for (name, syntax) in expected {
        let item = palette_buttons
            .iter()
            .find(|element| j_str(element, "label") == Some(name))
            .unwrap_or_else(|| panic!("palette command button {name:?}"));
        let item_path = format!(
            "{}/",
            j_str(item, "path").expect("palette command button has a path")
        );
        assert!(
            elements.iter().any(|element| {
                j_str(element, "path").is_some_and(|path| path.starts_with(&item_path))
                    && j_str(element, "text") == Some(name)
            }),
            "palette command {name:?} shows its name"
        );
        assert!(
            elements.iter().any(|element| {
                j_str(element, "path").is_some_and(|path| path.starts_with(&item_path))
                    && j_str(element, "text") == Some(syntax)
            }),
            "palette command {name:?} shows syntax hint {syntax:?}"
        );
    }

    // PNG: paper bubble, hairline border, tinted icon squares, accent icons, text inks.
    let paper_px = count_rgb_in_rect(&rgba, width, height, rect, rgb(&paper));
    assert!(paper_px > 20_000, "paper bubble pixels: {paper_px}");
    let border_px = count_rgb_in_rect(&rgba, width, height, rect, rgb(&border));
    assert!(border_px > 150, "hairline border pixels: {border_px}");
    let ink_px = count_rgb_in_rect(&rgba, width, height, rect, rgb(&ink));
    assert!(ink_px > 50, "item name ink pixels: {ink_px}");
    let muted_px = count_rgb_in_rect(&rgba, width, height, rect, rgb(&muted));
    assert!(muted_px > 20, "title/syntax muted pixels: {muted_px}");
    let icon_rect = elements
        .iter()
        .find(|element| {
            in_palette(element)
                && j_str(element, "fill") == Some(accent_surface.as_str())
                && (j_rect(element)[2] - 32.0).abs() < 0.5
                && (j_rect(element)[3] - 32.0).abs() < 0.5
        })
        .map(j_rect)
        .expect("tinted command icon square");
    let tint_px = count_rgb_in_rect(&rgba, width, height, icon_rect, rgb(&accent_surface));
    assert!(tint_px > 400, "tinted icon square pixels: {tint_px}");
    let accent_px = count_rgb_in_rect(&rgba, width, height, icon_rect, rgb(&accent));
    assert!(accent_px >= 4, "accent icon pixels: {accent_px}");

    // PNG: the round `/` button beside the FAB draws paper fill, hairline border and ink glyph.
    let slash_rect = j_rect(slash);
    let slash_paper = count_rgb_in_rect(&rgba, width, height, slash_rect, rgb(&paper));
    assert!(
        slash_paper > 500,
        "slash button paper pixels: {slash_paper}"
    );
    let slash_border = count_rgb_in_rect(&rgba, width, height, slash_rect, rgb(&border));
    assert!(
        slash_border > 0,
        "slash button hairline border pixels: {slash_border}"
    );
    let slash_ink = count_rgb_in_rect(&rgba, width, height, slash_rect, rgb(&ink));
    assert!(slash_ink >= 4, "slash button glyph pixels: {slash_ink}");
}
