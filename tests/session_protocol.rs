//! Supplementary protocol tests for `EditingSession`'s direct editor/replacement helpers:
//! char-boundary clamping for caret/selection and validation of invalid/unsorted/overlapping
//! replace requests. Acceptance tests still drive the app through the headless UI seam; this
//! suite is listed in `docs/amarkdown-audit.md` as an allowed supplementary protocol test.

mod common;

use std::ops::Range;

use amarkdown::files::LocalDir;
use amarkdown::format::FormatEdit;
use amarkdown::session::{EditingSession, SaveStatus};
use common::TempRoot;

const SOURCE: &str = "aé中b\n"; // bytes: a=0..1, é=1..3, 中=3..6, b=6..7, \n=7..8

/// Builds a byte range without literal reversed-range syntax (the tests deliberately pass
/// start > end to prove the session rejects it).
fn rg(start: usize, end: usize) -> Range<usize> {
    start..end
}

fn open(root: &TempRoot) -> (EditingSession, LocalDir) {
    root.file("note.md", SOURCE);
    let dir = LocalDir::new(root.path());
    let mut session = EditingSession::default();
    session
        .open(&dir, "note.md")
        .expect("session opens temp note");
    (session, dir)
}

#[test]
fn set_caret_and_select_range_floor_offsets_to_char_boundaries() {
    let root = TempRoot::new("session-clamp");
    let (mut session, _dir) = open(&root);

    for (input, expected) in [
        (0usize, 0usize),
        (1, 1),
        (2, 1),
        (3, 3),
        (4, 3),
        (5, 3),
        (6, 6),
        (7, 7),
        (8, 8),
        (99, 8),
    ] {
        session.set_caret(input);
        assert_eq!(
            session.editor().range(),
            (expected, expected),
            "set_caret({input}) clamps to floor char boundary"
        );
    }

    for (range, expected) in [
        (0usize..1usize, (0usize, 1usize)),
        (1..3, (1, 3)),
        (2..5, (1, 3)),
        (2..99, (1, 8)),
        (4..4, (3, 3)),
        (5..7, (3, 7)),
    ] {
        session.select_range(range);
        assert_eq!(
            session.editor().range(),
            expected,
            "select_range clamps both ends to floor char boundaries"
        );
    }
    assert_eq!(
        session.editor().text,
        SOURCE,
        "clamping never edits the buffer"
    );
}

#[test]
fn replace_range_rejects_invalid_ranges_as_noop_without_arming_autosave() {
    let root = TempRoot::new("session-invalid-range");
    let (mut session, _dir) = open(&root);
    for range in [
        rg(0, 9),
        rg(5, 2),
        rg(2, 3),
        rg(1, 2),
        rg(2, 4),
        rg(4, 5),
        rg(5, 5),
    ] {
        let outcome = session.replace_range(range.clone(), "X", 1.0);
        assert!(
            !outcome.source_changed && outcome.due.is_none(),
            "invalid range {range:?} is a no-op"
        );
        assert_eq!(session.source(), SOURCE);
        assert_eq!(session.editor().text, SOURCE);
        assert_eq!(session.status(), SaveStatus::Saved);
    }
    assert_eq!(root.read_text("note.md"), SOURCE);
}

#[test]
fn apply_format_edit_rejects_invalid_ranges_as_noop_without_arming_autosave() {
    let root = TempRoot::new("session-invalid-format-range");
    let (mut session, _dir) = open(&root);
    for range in [
        rg(0, 9),
        rg(5, 2),
        rg(2, 3),
        rg(1, 2),
        rg(2, 4),
        rg(4, 5),
        rg(5, 5),
    ] {
        let edit = FormatEdit {
            range: range.clone(),
            replacement: "X".to_owned(),
            selection: 0..0,
        };
        let outcome = session.apply_format_edit(&edit, 1.0);
        assert!(
            !outcome.source_changed && outcome.due.is_none(),
            "invalid format range {range:?} is a no-op"
        );
        assert_eq!(session.source(), SOURCE);
        assert_eq!(session.editor().text, SOURCE);
        assert_eq!(session.status(), SaveStatus::Saved);
    }
    assert_eq!(root.read_text("note.md"), SOURCE);
}

#[test]
fn apply_format_edit_selects_floored_selection_and_arms_autosave() {
    let root = TempRoot::new("session-valid-format-range");
    let (mut session, dir) = open(&root);
    let edit = FormatEdit {
        range: 0..1,
        replacement: "X".to_owned(),
        selection: 2..4,
    };
    let outcome = session.apply_format_edit(&edit, 3.0);
    assert!(outcome.source_changed);
    assert_eq!(
        outcome.due,
        Some(3.0 + amarkdown::session::AUTOSAVE_DEBOUNCE)
    );
    assert_eq!(session.source(), "Xé中b\n");
    assert_eq!(session.editor().text, "Xé中b\n");
    assert_eq!(
        session.editor().range(),
        (1, 3),
        "format edit selection floors to UTF-8 char boundaries in the edited source"
    );
    assert!(session.flush(&dir).is_ok());
    assert_eq!(root.read_text("note.md"), "Xé中b\n");
}

#[test]
fn replace_ranges_rejects_empty_unsorted_overlapping_and_malformed_edits() {
    let root = TempRoot::new("session-invalid-ranges");
    let (mut session, _dir) = open(&root);
    let invalid: Vec<Vec<(Range<usize>, String)>> = vec![
        vec![],
        vec![(3..6, "X".to_owned()), (0..1, "Y".to_owned())],
        vec![(0..3, "X".to_owned()), (2..6, "Y".to_owned())],
        vec![(0..1, "X".to_owned()), (0..1, "Y".to_owned())],
        vec![(2..3, "X".to_owned())],
        vec![(0..1, "X".to_owned()), (7..99, "Y".to_owned())],
        vec![(0..1, "X".to_owned()), (rg(5, 2), "Y".to_owned())],
        vec![(0..3, "X".to_owned()), (2..3, "Y".to_owned())],
    ];
    for edits in invalid {
        let outcome = session.replace_ranges(&edits, 1.0);
        assert!(
            !outcome.source_changed && outcome.due.is_none(),
            "invalid edit batch {edits:?} is a no-op"
        );
        assert_eq!(session.source(), SOURCE);
        assert_eq!(session.editor().text, SOURCE);
        assert_eq!(session.status(), SaveStatus::Saved);
    }
    assert_eq!(root.read_text("note.md"), SOURCE);
}

#[test]
fn replace_ranges_applies_sorted_non_overlapping_edits_in_one_pass() {
    let root = TempRoot::new("session-valid-ranges");
    let (mut session, dir) = open(&root);
    let outcome = session.replace_ranges(&[(0..1, "A".to_owned()), (6..7, "B".to_owned())], 5.0);
    assert!(outcome.source_changed);
    assert_eq!(
        outcome.due,
        Some(5.0 + amarkdown::session::AUTOSAVE_DEBOUNCE)
    );
    assert_eq!(session.source(), "Aé中B\n");
    assert_eq!(session.editor().text, "Aé中B\n");
    assert_eq!(
        session.editor().range(),
        (7, 7),
        "caret at last replacement end"
    );
    assert_eq!(session.status(), SaveStatus::Saving);
    assert_eq!(
        root.read_text("note.md"),
        SOURCE,
        "nothing written before flush"
    );
    assert!(session.flush(&dir).is_ok());
    assert_eq!(root.read_text("note.md"), "Aé中B\n");
    assert_eq!(session.status(), SaveStatus::Saved);
}

#[test]
fn close_clears_document_source_editor_and_autosave_state() {
    let root = TempRoot::new("session-close");
    let (mut session, dir) = open(&root);
    let _ = session.replace_range(1..3, "x", 5.0);
    session.set_caret(2);
    assert!(session.is_dirty());
    assert_eq!(session.status(), SaveStatus::Saving);

    session.close();
    assert!(session.doc().is_none());
    assert_eq!(session.source(), "");
    assert_eq!(session.status(), SaveStatus::Saved);
    assert!(!session.is_dirty());
    assert_eq!(session.due(), None);
    assert_eq!(session.editor().text, "");
    assert_eq!(session.editor().range(), (0, 0));
    assert!(!session.flush(&dir).unwrap(), "closed session has no work");
    assert_eq!(
        root.read_text("note.md"),
        SOURCE,
        "closing drops the draft without touching disk"
    );

    session.open(&dir, "note.md").expect("reopen after close");
    assert_eq!(session.source(), SOURCE);
    assert_eq!(session.status(), SaveStatus::Saved);
}
