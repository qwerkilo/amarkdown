//! P1 阅读与导航: Edit-screen find & replace acceptance tests through observable roles,
//! names, visible textbox content, geometry and file bytes at the headless app seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::strings;
use rune::{ElementInfo, Key, Mods, Runtime};

fn panel(rt: &Runtime<State>) -> ElementInfo {
    rt.find_by_role("search", strings::FIND_TITLE)
        .unwrap_or_else(|err| panic!("find panel search landmark: {err}"))
}

fn panel_status(rt: &Runtime<State>) -> Option<String> {
    let panel = rt.find_by_role("search", strings::FIND_TITLE).ok()?;
    let prefix = format!("{}/", panel.path);
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting && element.role == "status" && element.path.starts_with(&prefix)
        })
        .and_then(|element| element.accessible_name)
}

fn save_status(rt: &Runtime<State>) -> String {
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
        .expect("autosave status is exposed by role=status")
}

fn open_find(rt: &mut Runtime<State>) {
    tap_button(rt, strings::FIND);
    panel(rt);
}

fn panel_button(rt: &Runtime<State>, name: &str) -> ElementInfo {
    let panel = panel(rt);
    rt.find_by_role_in(&panel.path, "button", name)
        .unwrap_or_else(|err| panic!("find panel button {name:?}: {err}"))
}

fn click_panel_button(rt: &mut Runtime<State>, name: &str) {
    let button = panel_button(rt, name);
    rt.click(&button.path);
    advance(rt, 0.2);
}

fn case_switch(rt: &Runtime<State>) -> ElementInfo {
    let panel = panel(rt);
    rt.find_by_role_in(&panel.path, "switch", strings::FIND_CASE)
        .expect("find case switch")
}

fn set_query(rt: &mut Runtime<State>, query: &str) {
    replace_text_input(rt, strings::FIND_QUERY_LABEL, query);
}

fn set_replacement(rt: &mut Runtime<State>, replacement: &str) {
    replace_text_input(rt, strings::FIND_REPLACE_LABEL, replacement);
}

fn rect_bottom(rect: [f32; 4]) -> f32 {
    rect[1] + rect[3]
}

fn rect_right(rect: [f32; 4]) -> f32 {
    rect[0] + rect[2]
}

fn assert_rect_inside_viewport(rect: [f32; 4], viewport: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -0.5
            && rect[1] >= -0.5
            && rect_right(rect) <= viewport.0 + 0.5
            && rect_bottom(rect) <= viewport.1 + 0.5,
        "{what} fits inside viewport {viewport:?}: {rect:?}"
    );
}

fn assert_inside(inner: [f32; 4], outer: [f32; 4], what: &str) {
    assert!(
        inner[0] >= outer[0] - 0.5
            && inner[1] >= outer[1] - 0.5
            && rect_right(inner) <= rect_right(outer) + 0.5
            && rect_bottom(inner) <= rect_bottom(outer) + 0.5,
        "{what} lies inside its container: inner={inner:?} outer={outer:?}"
    );
}

struct EditGeometry {
    topbar: [f32; 4],
    card: [f32; 4],
    editor: [f32; 4],
    panel: Option<[f32; 4]>,
}

fn textbox_wrapper_rect(rt: &Runtime<State>, label: &str) -> [f32; 4] {
    let elements = rt.elements();
    let mut index = elements
        .iter()
        .position(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(label)
        })
        .unwrap_or_else(|| panic!("no labelled textbox {label:?}"));
    let inner = elements[index].rect;
    while let Some(parent) = elements[index].parent {
        index = parent;
        if elements[index].role == "textbox" {
            return elements[index].rect;
        }
    }
    inner
}

fn edit_geometry(rt: &Runtime<State>) -> EditGeometry {
    EditGeometry {
        topbar: rt
            .find_by_role("navigation", strings::DOC_NAV)
            .expect("edit top bar landmark")
            .rect,
        card: rt
            .find_by_role("region", strings::EDIT_CARD)
            .expect("editor card region")
            .rect,
        editor: textbox_wrapper_rect(rt, strings::EDITOR_LABEL),
        panel: rt
            .find_by_role("search", strings::FIND_TITLE)
            .ok()
            .map(|panel| panel.rect),
    }
}

fn assert_edit_layout(rt: &Runtime<State>, viewport: (f32, f32), scene: &str) {
    let geometry = edit_geometry(rt);
    assert_rect_inside_viewport(geometry.topbar, viewport, &format!("{scene} topbar"));
    assert_rect_inside_viewport(geometry.card, viewport, &format!("{scene} editor card"));
    assert_rect_inside_viewport(geometry.editor, viewport, &format!("{scene} editor"));
    assert_inside(
        geometry.editor,
        geometry.card,
        &format!("{scene} editor inside card"),
    );
    assert!(
        geometry.card[1] >= rect_bottom(geometry.topbar) - 0.5,
        "{scene}: card starts below the top bar"
    );
    if let Some(panel) = geometry.panel {
        assert_rect_inside_viewport(panel, viewport, &format!("{scene} find panel"));
        assert!(
            panel[1] >= rect_bottom(geometry.topbar) - 0.5,
            "{scene}: find panel sits below the top bar: panel={panel:?} topbar={:?}",
            geometry.topbar
        );
        assert!(
            rect_bottom(panel) <= geometry.card[1] + 0.5,
            "{scene}: find panel sits above the source card: panel={panel:?} card={:?}",
            geometry.card
        );
    }
}

fn long_document(sections: usize) -> String {
    let mut source = String::new();
    for index in 0..sections {
        source.push_str(&format!(
            "# 第 {index:02} 节标题\n\n这是用于撑开长文档编辑区高度的正文段落 {index:02}。\n\n"
        ));
    }
    source
}

#[test]
fn find_panel_layout_shrinks_editor_on_long_documents_at_multiple_viewports() {
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        let root = TempRoot::new("find-layout");
        root.file("long.md", &long_document(40));
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_edit(&mut rt, "long.md");
        assert_edit_layout(&rt, viewport, "closed");
        let closed = edit_geometry(&rt);
        let closed_panel = closed.panel;
        assert!(closed_panel.is_none());

        open_find(&mut rt);
        assert_edit_layout(&rt, viewport, "open");
        let open = edit_geometry(&rt);
        let panel_rect = open.panel.expect("find panel visible");
        assert!(
            open.card[1] > closed.card[1] + 50.0,
            "find panel pushes the card down at {viewport:?}: closed={:?} open={:?}",
            closed.card,
            open.card
        );
        assert!(
            open.card[3] < closed.card[3] - 50.0,
            "card shrinks to make room for the find panel at {viewport:?}: closed={:?} open={:?}",
            closed.card,
            open.card
        );
        assert!(
            open.editor[3] < closed.editor[3] - 50.0,
            "source editor shrinks so it no longer clips past the card at {viewport:?}: closed={:?} open={:?}",
            closed.editor,
            open.editor
        );
        assert!(
            rect_bottom(panel_rect) <= open.editor[1] + 0.5,
            "find panel sits above the editor text: panel={panel_rect:?} editor={:?}",
            open.editor
        );

        press_key(&mut rt, Key::Escape);
        advance(&mut rt, 0.35);
        assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
        assert_edit_layout(&rt, viewport, "reclosed");
        let reclosed = edit_geometry(&rt);
        assert!((reclosed.editor[3] - closed.editor[3]).abs() < 1.0);
        assert!((reclosed.card[1] - closed.card[1]).abs() < 1.0);
    }
}

#[test]
fn find_panel_opens_focused_handles_empty_query_and_keyboard_navigation_wraps() {
    let root = TempRoot::new("find-nav");
    let source = "Alpha beta alpha ALPHA\n第二行 alpha\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");

    // Preview has no search; edit top bar's 查找 opens the inline search panel below it.
    tap_button(&mut rt, strings::FIND);
    let panel_el = panel(&rt);
    assert_eq!(panel_el.role, "search");
    assert_eq!(
        panel_el.accessible_name.as_deref(),
        Some(strings::FIND_TITLE)
    );
    let topbar = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("edit top bar");
    let card = rt
        .find_by_role("region", strings::EDIT_CARD)
        .expect("editor card");
    assert!(
        panel_el.rect[1] >= rect_bottom(topbar.rect) - 0.5
            && rect_bottom(panel_el.rect) <= card.rect[1] + 0.5,
        "find panel sits between top bar and editor card: panel={:?} topbar={:?} card={:?}",
        panel_el.rect,
        topbar.rect,
        card.rect
    );
    let query = rt
        .find_by_role("textbox", strings::FIND_QUERY_LABEL)
        .expect("labelled query input");
    assert!(
        query.focused,
        "query field autofocuses when the panel opens"
    );

    // Empty query hides the match status and disables stepping/replacement.
    assert!(panel_status(&rt).is_none(), "empty query hides status");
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
    let case = case_switch(&rt);
    assert_eq!(case.accessible_name.as_deref(), Some(strings::FIND_CASE));
    assert!(case.focusable);
    assert!(has_text(&rt.elements(), strings::FIND_CASE_GLYPH));

    // Typing a query recomputes literal matches and shows `current/total`.
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));
    for name in [
        strings::FIND_PREV,
        strings::FIND_NEXT,
        strings::FIND_REPLACE,
        strings::FIND_REPLACE_ALL,
    ] {
        let button = panel_button(&rt, name);
        assert!(!button.disabled, "{name} enabled with matches");
        assert!(button.focusable, "{name} focusable with matches");
    }
    let status = rt
        .find_by_role_in(&panel(&rt).path, "status", "1/4")
        .expect("named status readout");
    assert_eq!(status.role, "status");

    // Enter = next, Shift+Enter = previous; both wrap around.
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some("2/4"));
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("4/4"),
        "previous wraps to last"
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/4"),
        "next wraps to first"
    );

    // Button stepping matches the same wrap-around.
    click_panel_button(&mut rt, strings::FIND_PREV);
    assert_eq!(panel_status(&rt).as_deref(), Some("4/4"));
    click_panel_button(&mut rt, strings::FIND_NEXT);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));

    // Aa toggles case sensitivity and recomputes: only lowercase "alpha" remains.
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/2"));
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(panel_status(&rt).as_deref(), Some("1/4"));

    // Escape closes the panel, focuses the editor, and keeps the active match selected: typing
    // replaces that selected match.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "Esc returns focus to the editor"
    );
    type_text(&mut rt, "Z");
    advance(&mut rt, 0.2);
    let replaced = "Z beta alpha ALPHA\n第二行 alpha\n";
    assert_eq!(
        textbox_text(&rt),
        replaced,
        "active match was selected in the editor and replaced by typing"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), replaced);

    // Reopening after collapsing the selection keeps the retained query for this document.
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    tap_button(&mut rt, strings::FIND_CLOSE);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .unwrap()
            .focused
    );

    // Escape from the replacement field also closes and returns focus to the editor.
    open_find(&mut rt);
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "Esc from replacement returns focus to the editor"
    );
}

#[test]
fn find_prefills_from_single_line_selection_and_retains_on_multiline_selection() {
    let single = TempRoot::new("find-prefill-single");
    single.file("single.md", "first beta line");
    let mut rt = launch_in(single.path());
    open_edit(&mut rt, "single.md");
    ensure_editor_focused(&mut rt);
    // The editor opens with the caret at the end (byte 15); select "beta" (bytes 6..10) by
    // moving left five then extending four with Shift+Left.
    press_repeat(&mut rt, Key::Left, Mods::default(), 5);
    press_repeat(&mut rt, Key::Left, Mods::SHIFT, 4);
    open_find(&mut rt);
    assert_eq!(
        input_text(&rt, strings::FIND_QUERY_LABEL),
        "beta",
        "single-line selection prefills the query"
    );
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert!(
        rt.find_by_role("textbox", strings::FIND_QUERY_LABEL)
            .unwrap()
            .focused,
        "query field has focus after prefill"
    );
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    type_text(&mut rt, "X");
    assert_eq!(
        textbox_text(&rt),
        "first X line",
        "the prefilled query's match is selected in the editor"
    );

    // A multi-line selection must not replace the retained query.
    let multi = TempRoot::new("find-prefill-multi");
    multi.file("multi.md", "first beta line\nsecond line");
    let mut rt = launch_in(multi.path());
    open_edit(&mut rt, "multi.md");
    ensure_editor_focused(&mut rt);
    press_repeat(&mut rt, Key::Left, Mods::SHIFT, 11);
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "second line");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    select_all(&mut rt);
    advance(&mut rt, 0.05);
    open_find(&mut rt);
    assert_eq!(
        input_text(&rt, strings::FIND_QUERY_LABEL),
        "second line",
        "multi-line selection leaves the retained query alone"
    );
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(textbox_text(&rt), "first beta line\nsecond line");
}

#[test]
fn find_replaces_literally_and_current_replacement_moves_caret_and_autosaves() {
    let root = TempRoot::new("find-replace");
    let source = "first a.*a then a.*a\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    open_find(&mut rt);

    type_text(&mut rt, "a.*a");
    advance(&mut rt, 0.1);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/2"),
        "regex metacharacters match literally"
    );
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    type_text(&mut rt, "X");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "X");

    // Replace current: replaces the active match, moves the caret to the end of the
    // replacement, refreshes matches, and autosaves the file.
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(textbox_text(&rt), "first X then a.*a\n");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(save_status(&rt), strings::SAVING);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "first X then a.*a\n");
    assert_eq!(save_status(&rt), strings::SAVED);

    // Replace the remaining match: matches become empty and actions disable.
    click_panel_button(&mut rt, strings::FIND_REPLACE);
    assert_eq!(textbox_text(&rt), "first X then X\n");
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(panel_button(&rt, strings::FIND_REPLACE).disabled);
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "first X then X\n");

    // Caret sits at the end of the second replacement: typing appends right there.
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "!");
    advance(&mut rt, 0.1);
    assert_eq!(
        textbox_text(&rt),
        "first X then X!\n",
        "caret lands at the end of the replacement"
    );

    // Editing the source in the editor while the panel is open refreshes matches live.
    type_text(&mut rt, " a.*a");
    advance(&mut rt, 0.1);
    assert_eq!(textbox_text(&rt), "first X then X! a.*a\n");
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/1"),
        "matches refresh after an editor edit while find is open"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "first X then X! a.*a\n");
}

#[test]
fn find_replace_all_replaces_every_match_and_zero_match_keyboard_stepping_is_noop() {
    let root = TempRoot::new("find-replace-all");
    let source = "alpha beta alpha ALPHA\n";
    root.file("note.md", source);
    let (mut rt, writable) = launch_with_local(root.path());
    writable.set_writable(true);
    open_edit(&mut rt, "note.md");

    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    set_replacement(&mut rt, "omega");
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    assert_eq!(textbox_text(&rt), "omega beta omega omega\n");
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "omega beta omega omega\n");
    assert_eq!(save_status(&rt), strings::SAVED);

    // Zero-match query: actions disable, Enter/Shift+Enter are no-ops, and no autosave starts.
    set_query(&mut rt, "zzz");
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    for name in [strings::FIND_REPLACE, strings::FIND_REPLACE_ALL] {
        assert!(
            panel_button(&rt, name).disabled,
            "{name} disabled with 0 matches"
        );
    }
    assert!(
        rt.find_by_role("textbox", strings::FIND_QUERY_LABEL)
            .unwrap()
            .focused
    );
    let before = textbox_text(&rt);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    press_key_mods(&mut rt, Key::Enter, Mods::SHIFT);
    advance(&mut rt, 0.05);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert_eq!(textbox_text(&rt), before, "zero-match stepping never edits");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "omega beta omega omega\n");
    assert_eq!(
        save_status(&rt),
        strings::SAVED,
        "zero-match replace/stepping never arms autosave"
    );
}

#[test]
fn find_replace_all_failure_preserves_draft_blocks_navigation_and_retries() {
    let root = TempRoot::new("find-replace-failure");
    let source = "alpha beta alpha ALPHA\n";
    root.file("note.md", source);
    let (mut rt, writable) = launch_with_local(root.path());
    writable.set_writable(true);
    open_edit(&mut rt, "note.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    set_replacement(&mut rt, "omega");

    // Block writes: replace all keeps the in-memory draft, arms autosave, and surfaces 保存失败.
    writable.set_writable(false);
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    let draft = "omega beta omega omega\n";
    assert_eq!(textbox_text(&rt), draft);
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(
        root.read_text("note.md"),
        source,
        "failed write keeps the old file bytes"
    );
    assert_eq!(
        textbox_text(&rt),
        draft,
        "failed write never discards the draft"
    );
    let retry = rt
        .find_by_role("button", strings::RETRY_SAVE)
        .expect("retry save affordance");
    assert!(retry.focusable);

    // Back from edit is refused while the flush keeps failing; the draft and retry stay put.
    tap_button(&mut rt, strings::BACK);
    assert_eq!(
        rt.state.surface.screen(),
        amarkdown::app::Screen::Edit,
        "leaving edit is blocked on failed flush"
    );
    assert_eq!(textbox_text(&rt), draft);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());

    // Switching to preview keeps the unsaved draft and failure state; leaving preview is blocked.
    tap_button(&mut rt, strings::PREVIEW);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert!(
        has_text_containing(&rt.elements(), "omega beta omega omega"),
        "preview shows the retained draft"
    );
    tap_button(&mut rt, strings::BACK);
    assert_eq!(
        rt.state.surface.screen(),
        amarkdown::app::Screen::Preview,
        "leaving preview is blocked while the save is failing"
    );
    assert_eq!(save_status(&rt), strings::SAVE_FAILED);
    assert_eq!(root.read_text("note.md"), source);

    // Permission restored: retry writes the draft and unblocks navigation.
    writable.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.3);
    assert_eq!(save_status(&rt), strings::SAVED);
    assert_eq!(root.read_text("note.md"), draft);
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    tap_button(&mut rt, strings::BACK);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Library);
}

#[test]
fn find_state_survives_preview_and_resets_when_returning_to_library_or_switching_note() {
    let root = TempRoot::new("find-reset");
    root.file("one.md", "Alpha alpha ALPHA 中文\n");
    root.file("two.md", "# two\n\nalpha\nALPHA\n");
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "one.md");
    open_find(&mut rt);
    set_query(&mut rt, "alpha");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/3"));
    set_replacement(&mut rt, "字");
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/1"),
        "Aa narrows matches to exact lowercase alpha"
    );

    // Leaving edit for preview closes the panel without resetting the query/replacement/case;
    // preview exposes its own 查找 entry and reopens with the retained state, then closes again.
    tap_button(&mut rt, strings::PREVIEW);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    assert!(
        rt.find_by_role("button", strings::FIND)
            .expect("preview 查找 entry")
            .focusable,
        "preview exposes a focusable 查找 entry"
    );
    tap_button(&mut rt, strings::FIND);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "字");
    assert_eq!(panel_status(&rt).as_deref(), Some("1/1"));
    tap_button(&mut rt, strings::FIND_CLOSE);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    tap_button(&mut rt, strings::SOURCE);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "字");
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/1"),
        "case-sensitive mode is retained across preview"
    );

    // Returning to the library and opening another note resets query, replacement and case.
    tap_button(&mut rt, strings::BACK);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Library);
    open_edit(&mut rt, "two.md");
    open_find(&mut rt);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "");
    assert!(panel_status(&rt).is_none());
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/2"),
        "case-insensitive default is restored after switching notes"
    );
}

#[test]
fn find_unicode_case_folding_and_case_sensitive_exact_mode() {
    let root = TempRoot::new("find-unicode");
    root.file(
        "note.md",
        "Straße\nİstanbul\nΟΔΟΣ\n中文 查找 中文\nCafé Łódź\n",
    );
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    open_find(&mut rt);

    // Unicode full case folding: ß/ẞ -> ss, İ -> i, final sigma variants, accents, widths.
    for (query, status) in [
        ("STRASSE", "1/1"),
        ("strasse", "1/1"),
        ("istanbul", "1/1"),
        ("i", "1/1"),
        ("οδος", "1/1"),
        ("οδοσ", "1/1"),
        ("中文", "1/2"),
        ("查找", "1/1"),
        ("cafe", "1/1"),
        ("ŁÓDŹ", "1/1"),
        ("lodz", "1/1"),
    ] {
        set_query(&mut rt, query);
        assert_eq!(
            panel_status(&rt).as_deref(),
            Some(status),
            "case-insensitive query {query:?}"
        );
    }

    // Aa switches to strictly literal, case-sensitive matching of the same characters.
    let case = case_switch(&rt);
    rt.click(&case.path);
    advance(&mut rt, 0.2);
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
}

#[test]
fn find_matches_literal_substrings_and_non_overlapping_occurrences() {
    let root = TempRoot::new("find-literal");
    root.file("note.md", "cat concatenate aaaa\n");
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    open_find(&mut rt);

    set_query(&mut rt, "cat");
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/2"),
        "matches substrings inside words (no whole-word matching)"
    );
    set_query(&mut rt, "aa");
    assert_eq!(
        panel_status(&rt).as_deref(),
        Some("1/2"),
        "matches are non-overlapping left to right"
    );
    set_replacement(&mut rt, "b");
    click_panel_button(&mut rt, strings::FIND_REPLACE_ALL);
    assert_eq!(textbox_text(&rt), "cat concatenate bb\n");
    assert_eq!(panel_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "cat concatenate bb\n");
}
