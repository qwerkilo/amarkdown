//! P1 阅读与导航: Edit-screen find & replace acceptance tests through the single headless Rune
//! app seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::app::Screen;
use amarkdown::strings;
use rune::{Key, KeyEvent, Mods, Runtime};

fn tap_key(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.25);
}

fn focus_textbox(rt: &mut Runtime<State>, label: &str) {
    rt.focus_by_role("textbox", label);
    advance(rt, 0.05);
}

fn find_status(rt: &Runtime<State>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|element| !element.exiting && element.key.as_deref() == Some("find-status"))
        .map(|element| {
            element
                .accessible_name
                .clone()
                .or_else(|| element.label.clone())
                .unwrap_or_default()
        })
}

fn input_text(rt: &Runtime<State>, label: &str) -> String {
    rt.find_by_role("textbox", label)
        .unwrap_or_else(|err| panic!("textbox {label}: {err}"))
        .text
        .unwrap_or_default()
}

fn alpha_ranges(source: &str) -> Vec<(usize, usize)> {
    source
        .to_lowercase()
        .match_indices("alpha")
        .map(|(start, matched)| (start, start + matched.len()))
        .collect()
}

fn open_edit(rt: &mut Runtime<State>, name: &str) {
    open_card(rt, name);
    tap(rt, "edit-fab");
    assert_eq!(rt.state.screen, Screen::Edit);
}

#[test]
fn find_panel_opens_focused_handles_empty_query_and_keyboard_navigation_wraps() {
    let root = TempRoot::new("find-nav");
    let source = "Alpha beta alpha ALPHA\n第二行 alpha\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    let ranges = alpha_ranges(source);
    assert_eq!(ranges.len(), 4);

    // Preview has no search; edit top bar's 查找 opens the inline search panel.
    tap_key(&mut rt, "edit-find");
    assert_eq!(rt.state.screen, Screen::Edit);
    let panel = rt
        .find_by_role("search", strings::FIND_TITLE)
        .expect("named search landmark panel");
    assert_eq!(panel.key.as_deref(), Some("find-panel"));
    let elements = rt.elements();
    let query = by_key(&elements, "find-query");
    let focused = elements.iter().any(|element| {
        element.focused
            && (element.key.as_deref() == Some("find-query")
                || element.path.starts_with(&format!("{}/", query.path)))
    });
    assert!(focused, "query field autofocuses when the panel opens");
    // The panel sits below the top bar and above the source card.
    let panel_rect = panel.rect;
    let card = by_key(&elements, "editor-card");
    assert!(
        panel_rect[1] > 52.0 && panel_rect[1] + panel_rect[3] < card.rect[1],
        "find panel sits between top bar and editor card: panel={:?} card={:?}",
        panel_rect,
        card.rect
    );

    // Empty query hides the match status and disables stepping/replacement.
    assert!(find_status(&rt).is_none(), "empty query hides status");
    for key in ["find-prev", "find-next", "find-replace", "find-replace-all"] {
        let elements = rt.elements();
        let button = by_key(&elements, key);
        assert_eq!(button.role, "button", "{key} role");
        assert!(button.disabled, "{key} disabled while query is empty");
        assert!(!button.focusable, "{key} disabled buttons skip focus");
    }
    let case = by_key(&elements, "find-case");
    assert_eq!(case.role, "switch");
    assert_eq!(case.accessible_name.as_deref(), Some(strings::FIND_CASE));
    assert!(case.focusable);
    assert!(has_text(&elements, strings::FIND_CASE_GLYPH));

    // Typing a query recomputes literal matches and shows `current/total`.
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(find_status(&rt).as_deref(), Some("1/4"));
    assert_eq!(
        rt.state.session.editor().range(),
        ranges[0],
        "current match is selected in the editor"
    );
    {
        let elements = rt.elements();
        for key in ["find-prev", "find-next", "find-replace", "find-replace-all"] {
            let button = by_key(&elements, key);
            assert!(!button.disabled, "{key} enabled with matches");
            assert!(button.focusable, "{key} focusable with matches");
        }
    }
    let status = by_key(&rt.elements(), "find-status").clone();
    assert_eq!(status.role, "status");
    assert_eq!(status.accessible_name.as_deref(), Some("1/4"));

    // Enter = next, Shift+Enter = previous; both wrap around.
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(find_status(&rt).as_deref(), Some("2/4"));
    assert_eq!(rt.state.session.editor().range(), ranges[1]);
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::SHIFT,
    });
    rt.frame(0.0);
    assert_eq!(find_status(&rt).as_deref(), Some("1/4"));
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::SHIFT,
    });
    rt.frame(0.0);
    assert_eq!(
        find_status(&rt).as_deref(),
        Some("4/4"),
        "previous wraps to last"
    );
    assert_eq!(rt.state.session.editor().range(), ranges[3]);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.05);
    assert_eq!(
        find_status(&rt).as_deref(),
        Some("1/4"),
        "next wraps to first"
    );
    assert_eq!(rt.state.session.editor().range(), ranges[0]);

    // Button stepping matches the same wrap-around.
    tap_key(&mut rt, "find-prev");
    assert_eq!(find_status(&rt).as_deref(), Some("4/4"));
    tap_key(&mut rt, "find-next");
    assert_eq!(find_status(&rt).as_deref(), Some("1/4"));

    // Aa toggles case sensitivity and recomputes: only lowercase "alpha" remains.
    tap_key(&mut rt, "find-case");
    assert_eq!(find_status(&rt).as_deref(), Some("1/2"));
    let lower = ranges_of_lowercase(source);
    assert_eq!(rt.state.session.editor().range(), lower[0]);
    tap_key(&mut rt, "find-case");
    assert_eq!(find_status(&rt).as_deref(), Some("1/4"));

    // Escape closes the panel, focuses the editor, and keeps the query for this document.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find("find-panel").is_none(), "Esc closes the find panel");
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "Esc returns focus to the editor"
    );
    // Collapse the selected active match so reopening has no selection to prefill from.
    press_key(&mut rt, Key::Right);
    advance(&mut rt, 0.05);
    tap_key(&mut rt, "edit-find");
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "alpha");
    assert_eq!(find_status(&rt).as_deref(), Some("1/4"));

    // Escape from the replacement field also closes and returns focus to the editor.
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.25);
    assert!(rt.find("find-panel").is_none());
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "Esc from replacement returns focus to the editor"
    );
}

fn ranges_of_lowercase(source: &str) -> Vec<(usize, usize)> {
    source
        .match_indices("alpha")
        .map(|(start, matched)| (start, start + matched.len()))
        .collect()
}

#[test]
fn find_selection_prefill_multi_line_retention_close_and_zero_match() {
    let root = TempRoot::new("find-prefill");
    let source = "first beta line\nsecond line\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");

    // A non-empty single-line editor selection prefills the query.
    let start = source.find("beta").unwrap();
    rt.state
        .session
        .editor_mut()
        .set_selection(start, start + 4);
    rt.frame(0.0);
    tap_key(&mut rt, "edit-find");
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "beta");
    assert_eq!(find_status(&rt).as_deref(), Some("1/1"));
    let elements = rt.elements();
    let query = by_key(&elements, "find-query");
    assert!(
        elements.iter().any(|element| {
            element.focused
                && (element.key.as_deref() == Some("find-query")
                    || element.path.starts_with(&format!("{}/", query.path)))
        }),
        "query field has focus after reopening"
    );

    // A multi-line selection leaves the retained query alone.
    rt.state.session.editor_mut().set_selection(0, source.len());
    rt.frame(0.0);
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.2);
    tap_key(&mut rt, "edit-find");
    assert_eq!(
        input_text(&rt, strings::FIND_QUERY_LABEL),
        "beta",
        "multi-line selection does not replace the retained query"
    );

    // A query with zero matches shows 无匹配 and disables actions; closing via the close button
    // focuses the editor.
    rt.focus_by_role("textbox", strings::FIND_QUERY_LABEL);
    rt.frame(0.0);
    // Replace the query text with a zero-match literal via keyboard selection + typing.
    rt.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods::CMD,
    });
    rt.frame(0.0);
    type_text(&mut rt, "zzz");
    advance(&mut rt, 0.1);
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    for key in ["find-prev", "find-next", "find-replace", "find-replace-all"] {
        let elements = rt.elements();
        assert!(
            by_key(&elements, key).disabled,
            "{key} disabled with 0 matches"
        );
    }
    tap_key(&mut rt, "find-close");
    assert!(rt.find("find-panel").is_none(), "close button closes panel");
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused,
        "close button returns focus to the editor"
    );
    assert_eq!(
        rt.state.session.source(),
        source,
        "no-match find never edits source"
    );
    // Collapse the editor selection left from the earlier prefill before testing retention.
    press_key(&mut rt, Key::Right);
    advance(&mut rt, 0.05);

    // Leaving edit for preview closes the panel without resetting the query.
    tap_key(&mut rt, "edit-find");
    rt.click("preview-fab");
    advance(&mut rt, 0.25);
    assert_eq!(rt.state.screen, Screen::Preview);
    assert!(rt.find("find-panel").is_none());
    assert!(
        rt.find_by_role("button", strings::FIND).is_err(),
        "preview has no 查找 control"
    );
    rt.click("edit-fab");
    advance(&mut rt, 0.25);
    tap_key(&mut rt, "edit-find");
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "zzz");
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));

    // Switching notes / returning to the library resets the find state.
    tap_key(&mut rt, "edit-back");
    assert_eq!(rt.state.screen, Screen::Library);
    open_edit(&mut rt, "note.md");
    tap_key(&mut rt, "edit-find");
    assert_eq!(
        input_text(&rt, strings::FIND_QUERY_LABEL),
        "",
        "returning to the library resets the query"
    );
    assert!(find_status(&rt).is_none(), "empty reset query hides status");
    assert!(by_key(&rt.elements(), "find-case").fill == color("#fbfcf9"));
}

#[test]
fn find_replaces_literally_and_current_replacement_moves_caret_and_autosaves() {
    let root = TempRoot::new("find-replace");
    let source = "first a.*a then a.*a\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");

    tap_key(&mut rt, "edit-find");
    type_text(&mut rt, "a.*a");
    advance(&mut rt, 0.1);
    assert_eq!(
        find_status(&rt).as_deref(),
        Some("1/2"),
        "regex metacharacters match literally"
    );

    // Type the replacement in the replacement field.
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    type_text(&mut rt, "X");
    advance(&mut rt, 0.1);
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "X");

    // Replace current: replaces the active match through the editing session, moves the editor
    // caret to the end of the replacement, refreshes matches, and autosaves the file.
    tap_key(&mut rt, "find-replace");
    assert_eq!(rt.state.session.source(), "first X then a.*a\n");
    assert_eq!(
        rt.state.session.editor().range(),
        (7, 7),
        "caret lands at the end of the replacement"
    );
    assert_eq!(find_status(&rt).as_deref(), Some("1/1"));
    assert_eq!(
        rt.state.session.status(),
        amarkdown::session::SaveStatus::Saving
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), "first X then a.*a\n");
    assert_eq!(
        rt.state.session.status(),
        amarkdown::session::SaveStatus::Saved
    );

    // Replace the remaining match: matches become empty and status shows 无匹配.
    tap_key(&mut rt, "find-replace");
    assert_eq!(rt.state.session.source(), "first X then X\n");
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    assert!(by_key(&rt.elements(), "find-replace").disabled);
    assert_eq!(
        rt.state.session.editor().range(),
        (14, 14),
        "caret at end of the second replacement"
    );

    // Editing the source in the editor while the panel is open refreshes matches live.
    focus_textbox(&mut rt, strings::EDITOR_LABEL);
    type_text(&mut rt, " a.*a");
    advance(&mut rt, 0.1);
    assert_eq!(rt.state.session.source(), "first X then X a.*a\n");
    assert_eq!(find_status(&rt).as_deref(), Some("1/1"));
    let _ = source;
}

#[test]
fn find_replace_all_replaces_every_match_preserves_draft_on_failure_and_noops_at_zero() {
    let root = TempRoot::new("find-replace-all");
    let source = "alpha beta alpha ALPHA\n";
    root.file("note.md", source);
    let (mut rt, writable) = launch_with_local(root.path());
    writable.set_writable(true);
    open_card(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    assert_eq!(rt.state.screen, Screen::Edit);

    // Chinese queries match exactly; case-insensitive default replaces all case variants.
    tap_key(&mut rt, "edit-find");
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(find_status(&rt).as_deref(), Some("1/3"));
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    type_text(&mut rt, "omega");
    advance(&mut rt, 0.1);

    // Block writes: replace all must keep the in-memory draft, arm autosave, and surface 保存失败.
    writable.set_writable(false);
    tap_key(&mut rt, "find-replace-all");
    assert_eq!(rt.state.session.source(), "omega beta omega omega\n");
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    advance(&mut rt, 0.8);
    assert_eq!(
        rt.state.session.status(),
        amarkdown::session::SaveStatus::Failed
    );
    assert_eq!(
        root.read_text("note.md"),
        source,
        "failed write keeps old file"
    );
    assert_eq!(
        rt.state.session.source(),
        "omega beta omega omega\n",
        "failed write never discards the draft"
    );
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    writable.set_writable(true);
    tap_key(&mut rt, "save-retry");
    advance(&mut rt, 0.3);
    assert_eq!(root.read_text("note.md"), "omega beta omega omega\n");

    // Zero-match query: actions disable and replace-all is a no-op.
    focus_textbox(&mut rt, strings::FIND_QUERY_LABEL);
    rt.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods::CMD,
    });
    rt.frame(0.0);
    type_text(&mut rt, "zzz");
    advance(&mut rt, 0.1);
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
    let status_before = rt.state.session.status();
    assert_eq!(status_before, amarkdown::session::SaveStatus::Saved);
    let before = rt.state.session.source().to_owned();
    advance(&mut rt, 0.8);
    assert_eq!(rt.state.session.source(), before);
    assert_eq!(
        rt.state.session.status(),
        amarkdown::session::SaveStatus::Saved,
        "zero-match replace-all never arms autosave"
    );
}

#[test]
fn find_state_is_reset_when_opening_a_different_note_and_chinese_matches_exact() {
    let root = TempRoot::new("find-reset");
    root.file("one.md", "中文 查找 中文\n");
    root.file("two.md", "# two\n\nalpha\n");
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "one.md");
    tap_key(&mut rt, "edit-find");
    type_text(&mut rt, "中文");
    advance(&mut rt, 0.1);
    assert_eq!(find_status(&rt).as_deref(), Some("1/2"));
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    type_text(&mut rt, "字");
    advance(&mut rt, 0.1);
    tap_key(&mut rt, "find-case");
    tap_key(&mut rt, "find-close");

    // Back to library then open another note: find state resets on both transitions.
    tap_key(&mut rt, "edit-back");
    assert_eq!(rt.state.screen, Screen::Library);
    open_edit(&mut rt, "two.md");
    tap_key(&mut rt, "edit-find");
    assert_eq!(input_text(&rt, strings::FIND_QUERY_LABEL), "");
    assert_eq!(input_text(&rt, strings::FIND_REPLACE_LABEL), "");
    assert!(find_status(&rt).is_none());
    // Aa is off again: paper fill, not accent surface.
    assert_eq!(by_key(&rt.elements(), "find-case").fill, color("#fbfcf9"));
    type_text(&mut rt, "alpha");
    advance(&mut rt, 0.1);
    assert_eq!(find_status(&rt).as_deref(), Some("1/1"));
}

#[test]
fn find_matches_literal_substrings_and_non_overlapping_occurrences() {
    let root = TempRoot::new("find-literal");
    root.file("note.md", "cat concatenate aaaa\n");
    let mut rt = launch_in(root.path());
    open_edit(&mut rt, "note.md");
    tap_key(&mut rt, "edit-find");
    type_text(&mut rt, "cat");
    advance(&mut rt, 0.1);
    assert_eq!(
        find_status(&rt).as_deref(),
        Some("1/2"),
        "matches substrings inside words (no whole-word matching)"
    );
    rt.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods::CMD,
    });
    rt.frame(0.0);
    type_text(&mut rt, "aa");
    advance(&mut rt, 0.1);
    assert_eq!(
        find_status(&rt).as_deref(),
        Some("1/2"),
        "matches are non-overlapping left to right"
    );
    focus_textbox(&mut rt, strings::FIND_REPLACE_LABEL);
    type_text(&mut rt, "b");
    advance(&mut rt, 0.1);
    tap_key(&mut rt, "find-replace-all");
    assert_eq!(rt.state.session.source(), "cat concatenate bb\n");
    assert_eq!(find_status(&rt).as_deref(), Some(strings::FIND_NO_MATCHES));
}
