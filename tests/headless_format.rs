//! P2 写作工具: selection formatting toolbar acceptance tests through observable roles, names,
//! visible text, geometry, focus, rendered textbox content and saved file bytes at the headless
//! app seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::strings;
use rune::{Key, Mods, Runtime};

const VIEWPORTS: [(f32, f32); 2] = [(390.0, 844.0), (360.0, 640.0)];

fn open_edit_note(tag: &str, content: &str) -> (TempRoot, Runtime<State>) {
    let root = TempRoot::new(tag);
    root.file("note.md", content);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    ensure_editor_focused(&mut rt);
    (root, rt)
}

fn assert_rect_inside(rect: [f32; 4], viewport: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -0.5
            && rect[1] >= -0.5
            && rect[0] + rect[2] <= viewport.0 + 0.5
            && rect[1] + rect[3] <= viewport.1 + 0.5,
        "{what} fits inside viewport {viewport:?}: {rect:?}"
    );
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
        if right > bar_right {
            swipe(rt, (viewport.0 - 32.0, y), (40.0, y));
        } else {
            swipe(rt, (40.0, y), (viewport.0 - 32.0, y));
        }
    }
    panic!("could not reveal format action {name:?} in the toolbar");
}

fn tap_format(rt: &mut Runtime<State>, viewport: (f32, f32), name: &str) {
    reveal_toolbar_action(rt, viewport, name);
    tap_button(rt, name);
}

#[test]
fn format_toolbar_shows_eleven_named_actions_above_the_card_at_both_viewports() {
    let actions = [
        (strings::FORMAT_BOLD, strings::FORMAT_BOLD_DESC),
        (strings::FORMAT_ITALIC, strings::FORMAT_ITALIC_DESC),
        (
            strings::FORMAT_STRIKETHROUGH,
            strings::FORMAT_STRIKETHROUGH_DESC,
        ),
        (
            strings::FORMAT_INLINE_CODE,
            strings::FORMAT_INLINE_CODE_DESC,
        ),
        (
            strings::FORMAT_INLINE_MATH,
            strings::FORMAT_INLINE_MATH_DESC,
        ),
        (strings::FORMAT_LINK, strings::FORMAT_LINK_DESC),
        (strings::FORMAT_HEADING, strings::FORMAT_HEADING_DESC),
        (strings::FORMAT_QUOTE, strings::FORMAT_QUOTE_DESC),
        (
            strings::FORMAT_BULLET_LIST,
            strings::FORMAT_BULLET_LIST_DESC,
        ),
        (
            strings::FORMAT_ORDERED_LIST,
            strings::FORMAT_ORDERED_LIST_DESC,
        ),
        (strings::FORMAT_TASK_LIST, strings::FORMAT_TASK_LIST_DESC),
    ];
    for viewport in VIEWPORTS {
        let root = TempRoot::new("format-toolbar");
        root.file("note.md", "abc");
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_edit(&mut rt, "note.md");

        let topbar = rt
            .find_by_role("navigation", strings::DOC_NAV)
            .expect("edit top bar landmark");
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar landmark");
        assert_rect_inside(topbar.rect, viewport, "top bar");
        assert_rect_inside(toolbar.rect, viewport, "format toolbar");
        assert!(
            toolbar.rect[1] >= topbar.rect[1] + topbar.rect[3] - 0.5,
            "format toolbar sits directly below the top bar at {viewport:?}: toolbar={:?} topbar={:?}",
            toolbar.rect,
            topbar.rect
        );
        let card = rt
            .find_by_role("region", strings::EDIT_CARD)
            .expect("editor card region");
        assert_rect_inside(card.rect, viewport, "editor card");
        assert!(
            card.rect[1] >= toolbar.rect[1] + toolbar.rect[3] - 0.5,
            "editor card starts below the format toolbar at {viewport:?}: card={:?} toolbar={:?}",
            card.rect,
            toolbar.rect
        );

        let prefix = format!("{}/", toolbar.path);
        let order: Vec<String> = rt
            .elements()
            .into_iter()
            .filter(|element| {
                !element.exiting && element.role == "button" && element.path.starts_with(&prefix)
            })
            .filter_map(|element| element.accessible_name)
            .collect();
        assert_eq!(
            order,
            actions
                .iter()
                .map(|(name, _)| name.to_string())
                .collect::<Vec<_>>(),
            "all eleven formatting actions in fixed order at {viewport:?}"
        );

        for (name, help) in actions {
            let button = rt
                .find_by_role_in(&toolbar.path, "button", name)
                .unwrap_or_else(|err| panic!("format action {name:?}: {err}"));
            assert_eq!(button.role, "button");
            assert_eq!(button.label.as_deref(), Some(name));
            assert_eq!(button.accessible_name.as_deref(), Some(name));
            assert_eq!(button.help.as_deref(), Some(help));
            assert!(button.focusable, "{name} is keyboard focusable");
            assert!(
                button.rect[2] >= 36.0 && button.rect[3] >= 36.0,
                "{name} touch target at least 36pt: {:?}",
                button.rect
            );
            assert!(
                button.rect[1] >= toolbar.rect[1] - 0.5
                    && button.rect[1] + button.rect[3] <= toolbar.rect[1] + toolbar.rect[3] + 0.5,
                "{name} fits vertically inside the toolbar: button={:?} toolbar={:?}",
                button.rect,
                toolbar.rect
            );
        }

        // Opening find keeps the toolbar visible above the search panel and reflows the card.
        tap_button(&mut rt, strings::FIND);
        let panel = rt
            .find_by_role("search", strings::FIND_TITLE)
            .expect("find panel");
        let toolbar_with_find = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar with find open");
        let card_with_find = rt
            .find_by_role("region", strings::EDIT_CARD)
            .expect("card with find open");
        assert_rect_inside(toolbar_with_find.rect, viewport, "toolbar with find open");
        assert_rect_inside(panel.rect, viewport, "find panel");
        assert_rect_inside(card_with_find.rect, viewport, "card with find open");
        assert!(
            toolbar_with_find.rect[1] + toolbar_with_find.rect[3] <= panel.rect[1] + 0.5,
            "toolbar stays above the find panel at {viewport:?}: toolbar={:?} panel={:?}",
            toolbar_with_find.rect,
            panel.rect
        );
        assert!(
            panel.rect[1] + panel.rect[3] <= card_with_find.rect[1] + 0.5,
            "find panel stays above the card at {viewport:?}: panel={:?} card={:?}",
            panel.rect,
            card_with_find.rect
        );
        let a11y = rt.accessibility_json().to_string();
        for expected in [
            strings::FORMAT_BAR,
            strings::FORMAT_BOLD,
            strings::FORMAT_TASK_LIST,
            strings::FORMAT_LINK,
        ] {
            assert!(
                a11y.contains(expected),
                "accessibility tree missing {expected:?} at {viewport:?}"
            );
        }
    }
}

#[test]
fn format_toolbar_scrolls_horizontally_to_reach_trailing_actions() {
    for viewport in VIEWPORTS {
        let root = TempRoot::new("format-scroll");
        root.file("note.md", "abc");
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_edit(&mut rt, "note.md");
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar landmark");
        let last = rt
            .find_by_role("button", strings::FORMAT_TASK_LIST)
            .expect("trailing task-list action exists in the toolbar");
        assert!(
            last.rect[0] + last.rect[2] > viewport.0 + 0.5,
            "trailing action starts clipped outside the {viewport:?} viewport: {:?}",
            last.rect
        );
        let y = toolbar.rect[1] + toolbar.rect[3] / 2.0;
        for _ in 0..4 {
            let button = rt
                .find_by_role("button", strings::FORMAT_TASK_LIST)
                .unwrap();
            if button.rect[0] >= toolbar.rect[0] - 0.5
                && button.rect[0] + button.rect[2] <= toolbar.rect[0] + toolbar.rect[2] + 0.5
            {
                break;
            }
            swipe(&mut rt, (viewport.0 - 32.0, y), (40.0, y));
        }
        let revealed = rt
            .find_by_role("button", strings::FORMAT_TASK_LIST)
            .unwrap();
        assert!(
            revealed.rect[0] >= toolbar.rect[0] - 0.5
                && revealed.rect[0] + revealed.rect[2] <= toolbar.rect[0] + toolbar.rect[2] + 0.5,
            "swiping the toolbar reveals the trailing action at {viewport:?}: {:?} in {:?}",
            revealed.rect,
            toolbar.rect
        );
        tap_button(&mut rt, strings::FORMAT_TASK_LIST);
        assert_eq!(textbox_text(&rt), "- [ ] abc");
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), b"- [ ] abc");
    }
}

#[test]
fn empty_selection_format_actions_insert_marker_pairs_with_caret_inside() {
    let cases = [
        (strings::FORMAT_BOLD, "**X**"),
        (strings::FORMAT_ITALIC, "*X*"),
        (strings::FORMAT_STRIKETHROUGH, "~~X~~"),
        (strings::FORMAT_INLINE_CODE, "`X`"),
        (strings::FORMAT_INLINE_MATH, "$X$"),
    ];
    for (name, expected) in cases {
        let (root, mut rt) = open_edit_note("format-empty-inline", "");
        tap_format(&mut rt, WINDOW, name);
        assert!(
            rt.find_by_role("textbox", strings::EDITOR_LABEL)
                .expect("source editor")
                .focused,
            "{name} returns focus to the source editor"
        );
        type_text(&mut rt, "X");
        assert_eq!(
            textbox_text(&rt),
            expected,
            "{name} inserts its marker pair around the caret"
        );
        assert!(has_text(&rt.elements(), strings::SAVING));
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), expected.as_bytes());
        assert!(has_text(&rt.elements(), strings::SAVED));
    }
}

#[test]
fn empty_selection_link_inserts_default_markdown_and_selects_url_placeholder() {
    let (root, mut rt) = open_edit_note("format-empty-link", "");
    tap_format(&mut rt, WINDOW, strings::FORMAT_LINK);
    let initial = format!(
        "[{}]({})",
        strings::FORMAT_LINK_TEXT,
        strings::FORMAT_LINK_URL
    );
    assert_eq!(textbox_text(&rt), initial);
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused
    );
    type_text(&mut rt, "target");
    let edited = format!("[{}](target)", strings::FORMAT_LINK_TEXT);
    assert_eq!(
        textbox_text(&rt),
        edited,
        "typing replaces the selected url placeholder"
    );
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
}

#[test]
fn format_wraps_selected_text_and_toggles_self_and_surrounding_markers() {
    // Wrapping keeps the inner text selected: typing replaces it, not the markers.
    let (root, mut rt) = open_edit_note("format-wrap", "word");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "**word**");
    type_text(&mut rt, "X");
    assert_eq!(textbox_text(&rt), "**X**");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"**X**");

    // Self-wrapped selection toggles off and keeps the inner text selected.
    let (root, mut rt) = open_edit_note("format-toggle-self", "**word**");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "word");
    type_text(&mut rt, "X");
    assert_eq!(textbox_text(&rt), "X");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"X");

    // Markers immediately surrounding the selection toggle off too.
    let (root, mut rt) = open_edit_note("format-toggle-around", "**word**");
    press_repeat(&mut rt, Key::Left, Mods::default(), 2);
    press_repeat(&mut rt, Key::Left, Mods::SHIFT, 4);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "word", "surrounding marker pair removed");
    type_text(&mut rt, "X");
    assert_eq!(textbox_text(&rt), "X", "inner selection kept after unwrap");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"X");

    // Marker ambiguity on ***word***: bold removes one ** pair, leaving italic.
    let (_, mut rt) = open_edit_note("format-ambiguous", "***word***");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "*word*");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_ITALIC);
    assert_eq!(textbox_text(&rt), "word");

    // Link wraps selected text and selects the url placeholder.
    let (root, mut rt) = open_edit_note("format-link-wrap", "word");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_LINK);
    let wrapped = format!("[word]({})", strings::FORMAT_LINK_URL);
    assert_eq!(textbox_text(&rt), wrapped);
    type_text(&mut rt, "target");
    let linked = "[word](target)";
    assert_eq!(textbox_text(&rt), linked);
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), linked.as_bytes());
}

#[test]
fn inline_actions_wrap_and_toggle_strike_code_and_math() {
    for (name, marker) in [
        (strings::FORMAT_STRIKETHROUGH, "~~"),
        (strings::FORMAT_INLINE_CODE, "`"),
        (strings::FORMAT_INLINE_MATH, "$"),
    ] {
        let (root, mut rt) = open_edit_note("format-inline-wrap", "word");
        select_all(&mut rt);
        tap_format(&mut rt, WINDOW, name);
        let wrapped = format!("{marker}word{marker}");
        assert_eq!(
            textbox_text(&rt),
            wrapped,
            "{name} wraps a non-empty selection"
        );
        type_text(&mut rt, "X");
        assert_eq!(
            textbox_text(&rt),
            format!("{marker}X{marker}"),
            "{name} keeps the inner text selected for typing"
        );
        advance(&mut rt, 0.7);
        assert_eq!(
            root.bytes("note.md"),
            format!("{marker}X{marker}").as_bytes()
        );

        // Self-wrapped selection toggles off and keeps the inner text selected.
        let (root, mut rt) = open_edit_note("format-inline-self", &wrapped);
        select_all(&mut rt);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(textbox_text(&rt), "word", "{name} self-wrapped toggle off");
        type_text(&mut rt, "X");
        assert_eq!(textbox_text(&rt), "X");
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), b"X");

        // Markers immediately surrounding the selection toggle off too.
        let (root, mut rt) = open_edit_note("format-inline-around", &wrapped);
        press_repeat(&mut rt, Key::Left, Mods::default(), marker.len());
        press_repeat(&mut rt, Key::Left, Mods::SHIFT, 4);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            "word",
            "{name} removes surrounding marker pair"
        );
        type_text(&mut rt, "X");
        assert_eq!(textbox_text(&rt), "X");
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), b"X");
    }
}

#[test]
fn adjacent_marker_toggle_removes_only_the_pair_around_selection() {
    // In `*a*b*` CommonMark pairs the opening `*` with the middle `*` around `a`; toggling
    // italic off removes that pair and leaves the trailing literal `*`.
    let (_, mut rt) = open_edit_note("format-adjacent-italic", "*a*b*");
    press_repeat(&mut rt, Key::Left, Mods::default(), 3);
    press_repeat(&mut rt, Key::Left, Mods::SHIFT, 1);
    tap_format(&mut rt, WINDOW, strings::FORMAT_ITALIC);
    assert_eq!(textbox_text(&rt), "ab*");

    // The `**foo**` pair wraps the selection; the trailing `**` is an unmatched literal.
    let (_, mut rt) = open_edit_note("format-adjacent-bold", "**foo**bar**");
    press_repeat(&mut rt, Key::Left, Mods::default(), 7);
    press_repeat(&mut rt, Key::Left, Mods::SHIFT, 3);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "foobar**");
}

#[test]
fn block_format_actions_prefix_selected_lines_and_toggle_off() {
    let cases = [
        (strings::FORMAT_HEADING, "甲\n乙\n", "## 甲\n## 乙\n"),
        (strings::FORMAT_QUOTE, "甲\n乙\n", "> 甲\n> 乙\n"),
        (strings::FORMAT_BULLET_LIST, "甲\n乙\n", "- 甲\n- 乙\n"),
        (
            strings::FORMAT_TASK_LIST,
            "甲\n乙\n",
            "- [ ] 甲\n- [ ] 乙\n",
        ),
    ];
    for (name, original, prefixed) in cases {
        let (root, mut rt) = open_edit_note("format-block", original);
        select_all(&mut rt);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            prefixed,
            "{name} prefixes every selected line and leaves a trailing empty line alone"
        );
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            original,
            "{name} toggles off one prefix from every selected line"
        );
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), original.as_bytes());
    }

    let (root, mut rt) = open_edit_note("format-ordered", "甲\n乙\n丙\n");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), "1. 甲\n2. 乙\n3. 丙\n");
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), "甲\n乙\n丙\n");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), "甲\n乙\n丙\n".as_bytes());

    // Indented lines keep their indentation through ordered-list toggle on and off.
    let (_, mut rt) = open_edit_note("format-ordered-indent", "  甲\n  乙");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), "  1. 甲\n  2. 乙");
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), "  甲\n  乙");

    // Every block prefix is inserted after leading indentation and toggles off cleanly.
    for (name, prefixed) in [
        (strings::FORMAT_HEADING, "  ## 甲\n\t## 乙\n"),
        (strings::FORMAT_QUOTE, "  > 甲\n\t> 乙\n"),
        (strings::FORMAT_BULLET_LIST, "  - 甲\n\t- 乙\n"),
        (strings::FORMAT_TASK_LIST, "  - [ ] 甲\n\t- [ ] 乙\n"),
    ] {
        let (_, mut rt) = open_edit_note("format-indented-prefix", "  甲\n\t乙\n");
        select_all(&mut rt);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            prefixed,
            "{name} inserts its prefix after leading indentation"
        );
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            "  甲\n\t乙\n",
            "{name} toggles off while preserving indentation"
        );
    }
}

#[test]
fn block_format_single_line_partial_selection_formats_whole_line_and_toggles() {
    for (name, prefixed) in [
        (strings::FORMAT_HEADING, "## hello world"),
        (strings::FORMAT_QUOTE, "> hello world"),
        (strings::FORMAT_BULLET_LIST, "- hello world"),
        (strings::FORMAT_ORDERED_LIST, "1. hello world"),
        (strings::FORMAT_TASK_LIST, "- [ ] hello world"),
    ] {
        let (root, mut rt) = open_edit_note("format-single-line", "hello world");
        press_repeat(&mut rt, Key::Left, Mods::SHIFT, 5);
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            prefixed,
            "{name} formats the whole line intersecting a partial selection"
        );
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            "hello world",
            "{name} toggles the whole line off"
        );
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), b"hello world");
    }
}

#[test]
fn format_actions_preserve_crlf_line_endings() {
    let source = "  甲\r\n  乙\r\n";
    let (root, mut rt) = open_edit_note("format-crlf", source);
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), "  1. 甲\r\n  2. 乙\r\n");
    tap_format(&mut rt, WINDOW, strings::FORMAT_ORDERED_LIST);
    assert_eq!(textbox_text(&rt), source);
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_HEADING);
    let expected = "  ## 甲\r\n  ## 乙\r\n";
    assert_eq!(textbox_text(&rt), expected);
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), expected.as_bytes());
}

#[test]
fn block_format_empty_caret_shifts_caret_by_prefix_length() {
    let (root, mut rt) = open_edit_note("format-caret-block", "abc");
    tap_format(&mut rt, WINDOW, strings::FORMAT_HEADING);
    assert_eq!(textbox_text(&rt), "## abc");
    type_text(&mut rt, "X");
    assert_eq!(textbox_text(&rt), "## abcX");
    tap_format(&mut rt, WINDOW, strings::FORMAT_HEADING);
    assert_eq!(textbox_text(&rt), "abcX");
    type_text(&mut rt, "Y");
    assert_eq!(textbox_text(&rt), "abcXY");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"abcXY");

    let (root, mut rt) = open_edit_note("format-caret-empty", "");
    tap_format(&mut rt, WINDOW, strings::FORMAT_HEADING);
    assert_eq!(textbox_text(&rt), "## ");
    type_text(&mut rt, "T");
    assert_eq!(textbox_text(&rt), "## T");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"## T");

    for (name, prefix) in [
        (strings::FORMAT_QUOTE, "> "),
        (strings::FORMAT_BULLET_LIST, "- "),
        (strings::FORMAT_ORDERED_LIST, "1. "),
        (strings::FORMAT_TASK_LIST, "- [ ] "),
    ] {
        let (root, mut rt) = open_edit_note("format-caret-empty-block", "");
        tap_format(&mut rt, WINDOW, name);
        assert_eq!(
            textbox_text(&rt),
            prefix,
            "{name} inserts its empty-line prefix"
        );
        type_text(&mut rt, "T");
        let expected = format!("{prefix}T");
        assert_eq!(textbox_text(&rt), expected);
        advance(&mut rt, 0.7);
        assert_eq!(root.bytes("note.md"), expected.as_bytes());
    }
}

#[test]
fn format_action_on_failed_save_keeps_draft_and_retry_writes_it() {
    let root = TempRoot::new("format-failure");
    root.file("note.md", "word");
    let (mut rt, local) = launch_with_local(root.path());
    open_edit(&mut rt, "note.md");
    ensure_editor_focused(&mut rt);
    select_all(&mut rt);
    local.set_writable(false);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    advance(&mut rt, 0.8);
    assert_eq!(textbox_text(&rt), "**word**", "draft stays in the editor");
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert!(!has_text(&rt.elements(), strings::SAVED));
    assert_eq!(
        root.bytes("note.md"),
        b"word",
        "failed write leaves the existing file untouched"
    );
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert_eq!(root.bytes("note.md"), b"**word**");
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
}

#[test]
fn format_action_supports_keyboard_activation_and_undo_restores_source() {
    let (_, mut rt) = open_edit_note("format-keyboard", "");
    let bold = rt
        .find_by_role("button", strings::FORMAT_BOLD)
        .expect("bold toolbar action");
    assert!(bold.focusable);
    rt.focus_by_role("button", strings::FORMAT_BOLD);
    advance(&mut rt, 0.1);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "keyboard activation returns focus to the editor"
    );
    type_text(&mut rt, "A");
    assert_eq!(
        textbox_text(&rt),
        "**A**",
        "keyboard focus + Return activates the formatting action at the caret"
    );

    // Undo steps back through the toolbar edit rather than corrupting editor history.
    let (root, mut rt) = open_edit_note("format-undo", "word");
    select_all(&mut rt);
    tap_format(&mut rt, WINDOW, strings::FORMAT_BOLD);
    assert_eq!(textbox_text(&rt), "**word**");
    press_key_mods(&mut rt, Key::Command('z'), Mods::CMD);
    advance(&mut rt, 0.1);
    assert_eq!(
        textbox_text(&rt),
        "word",
        "undo restores the pre-format source"
    );
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), b"word");
}
