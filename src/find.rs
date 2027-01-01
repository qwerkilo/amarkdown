//! Find & replace state for the edit screen: the query and replacement buffers, literal
//! Unicode full-case-folded case-insensitive matching (Rune kit `search::Fold`, with accents,
//! widths and ligatures folded; CJK exact) or literal case-sensitive matching (`Aa`), the
//! current match index, and small command effects.

use std::ops::Range;

use rune::TextEdit;
use rune_kit::search::Fold;

use crate::session::EditingSession;

/// Effect of a find/replace command for the app coordinator to apply.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FindEffect {
    /// View/state changed; a redraw is due.
    pub changed: bool,
    /// A replacement changed the document source (autosave is armed via `due`).
    pub source_changed: bool,
    /// Debounced autosave deadline to arm, when source changed.
    pub due: Option<f64>,
}

/// Find & replace session over the edit screen. Owns pure search state and the query/replacement
/// text buffers; never touches Rune views or `Tx`.
#[derive(Default)]
pub struct FindSession {
    query: TextEdit,
    replacement: TextEdit,
    case_sensitive: bool,
    matches: Vec<Range<usize>>,
    current: usize,
    open: bool,
}

impl FindSession {
    /// Whether the inline find panel is showing.
    pub fn panel_open(&self) -> bool {
        self.open
    }

    /// Bound query buffer (read).
    pub fn query_edit(&self) -> &TextEdit {
        &self.query
    }

    /// Bound query buffer (mutable, for the `TextInput` edit lens).
    pub fn query_mut(&mut self) -> &mut TextEdit {
        &mut self.query
    }

    /// Bound replacement buffer (read).
    pub fn replacement_edit(&self) -> &TextEdit {
        &self.replacement
    }

    /// Bound replacement buffer (mutable, for the `TextInput` edit lens).
    pub fn replacement_mut(&mut self) -> &mut TextEdit {
        &mut self.replacement
    }

    /// Whether matching is case-sensitive (`Aa` toggled on).
    pub fn case_sensitive(&self) -> bool {
        self.case_sensitive
    }

    /// Query text currently typed.
    pub fn query_text(&self) -> &str {
        &self.query.text
    }

    /// Computed non-overlapping literal match ranges in source byte offsets.
    pub fn matches(&self) -> &[Range<usize>] {
        &self.matches
    }

    /// 0-based index of the active match (meaningful when `matches` is non-empty).
    pub fn current_index(&self) -> usize {
        self.current
    }

    /// Active match range, when there is one.
    pub fn current_range(&self) -> Option<Range<usize>> {
        self.matches.get(self.current).cloned()
    }

    /// Opens the panel. A non-empty single-line editor `selection` prefills the query; otherwise
    /// the document's retained query is kept. Matches recompute against `source`.
    pub fn open(&mut self, source: &str, selection: Option<&str>) -> FindEffect {
        let mut changed = !self.open;
        self.open = true;
        if let Some(selection) = usable_selection(selection)
            && self.query.text != selection
        {
            self.query.replace_text(selection.to_owned());
            self.query.set_caret(selection.len());
            changed = true;
        }
        changed |= self.recompute(source, true);
        FindEffect {
            changed,
            ..FindEffect::default()
        }
    }

    /// Closes the panel, retaining query, replacement, case mode, matches and current index.
    pub fn close(&mut self) -> FindEffect {
        let changed = self.open;
        self.open = false;
        FindEffect {
            changed,
            ..FindEffect::default()
        }
    }

    /// The query buffer changed: recompute matches from `source` and activate the first match.
    pub fn query_changed(&mut self, source: &str) -> FindEffect {
        let _ = self.recompute(source, true);
        FindEffect {
            changed: true,
            ..FindEffect::default()
        }
    }

    /// Toggles case sensitivity and recomputes matches from `source`.
    pub fn toggle_case(&mut self, source: &str) -> FindEffect {
        self.case_sensitive = !self.case_sensitive;
        let _ = self.recompute(source, true);
        FindEffect {
            changed: true,
            ..FindEffect::default()
        }
    }

    /// Advances to the next match, wrapping around.
    pub fn next_match(&mut self) -> FindEffect {
        if self.matches.is_empty() {
            return FindEffect::default();
        }
        self.current = (self.current + 1) % self.matches.len();
        FindEffect {
            changed: true,
            ..FindEffect::default()
        }
    }

    /// Steps to the previous match, wrapping around.
    pub fn prev_match(&mut self) -> FindEffect {
        if self.matches.is_empty() {
            return FindEffect::default();
        }
        self.current = if self.current == 0 {
            self.matches.len() - 1
        } else {
            self.current - 1
        };
        FindEffect {
            changed: true,
            ..FindEffect::default()
        }
    }

    /// Source changed outside find (editor typing/snippet): recompute matches while open,
    /// clamping the active index without resetting it.
    pub fn source_changed(&mut self, source: &str) -> FindEffect {
        if !self.open {
            return FindEffect::default();
        }
        let changed = self.recompute(source, false);
        FindEffect {
            changed,
            ..FindEffect::default()
        }
    }

    /// Installs already-computed source-change matches (incremental path), keeping the
    /// panel-open/current-index semantics of [`Self::source_changed`].
    pub(crate) fn apply_source_matches(&mut self, matches: Vec<Range<usize>>) -> bool {
        if !self.open {
            return false;
        }
        let old_current = self.current;
        let changed = matches != self.matches;
        self.matches = matches;
        if self.current >= self.matches.len() {
            self.current = 0;
        }
        changed || old_current != self.current
    }

    /// Replaces the active match through `session`, keeping the caret at the end of the
    /// replacement and refreshing matches/current.
    pub fn replace_current(&mut self, session: &mut EditingSession, now: f64) -> FindEffect {
        let Some(range) = self.current_range() else {
            return FindEffect::default();
        };
        if self.query.text.is_empty() {
            return FindEffect::default();
        }
        let replacement = self.replacement.text.clone();
        let caret_end = range.start + replacement.len();
        let outcome = session.replace_range(range, &replacement, now);
        let _ = self.recompute(session.source(), false);
        if self.matches.is_empty() {
            self.current = 0;
        } else {
            self.current = self
                .matches
                .iter()
                .position(|matched| matched.start >= caret_end)
                .unwrap_or(0);
        }
        FindEffect {
            changed: true,
            source_changed: outcome.source_changed,
            due: outcome.due,
        }
    }

    /// Replaces every match in one pass through `session`; no-op when there are no matches.
    pub fn replace_all(&mut self, session: &mut EditingSession, now: f64) -> FindEffect {
        if self.matches.is_empty() || self.query.text.is_empty() {
            return FindEffect::default();
        }
        let replacement = self.replacement.text.clone();
        let edits: Vec<(Range<usize>, String)> = self
            .matches
            .iter()
            .cloned()
            .map(|range| (range, replacement.clone()))
            .collect();
        let outcome = session.replace_ranges(&edits, now);
        let _ = self.recompute(session.source(), true);
        FindEffect {
            changed: true,
            source_changed: outcome.source_changed,
            due: outcome.due,
        }
    }

    /// Clears query, replacement, case mode, matches, current index and panel state.
    pub fn reset(&mut self) -> FindEffect {
        let changed = self.open
            || !self.query.text.is_empty()
            || !self.replacement.text.is_empty()
            || self.case_sensitive
            || !self.matches.is_empty();
        self.query.replace_text(String::new());
        self.query.set_caret(0);
        self.replacement.replace_text(String::new());
        self.replacement.set_caret(0);
        self.case_sensitive = false;
        self.matches.clear();
        self.current = 0;
        self.open = false;
        FindEffect {
            changed,
            ..FindEffect::default()
        }
    }

    fn recompute(&mut self, source: &str, reset_current: bool) -> bool {
        let matches = find_matches(source, &self.query.text, self.case_sensitive);
        let old_current = self.current;
        let changed = matches != self.matches;
        self.matches = matches;
        if reset_current || self.current >= self.matches.len() {
            self.current = 0;
        }
        changed || old_current != self.current
    }
}

/// Only a non-empty single-line selection is usable as a query prefill (the predicate lives
/// here so app orchestration and find state share one definition).
fn usable_selection(selection: Option<&str>) -> Option<&str> {
    selection.filter(|selection| {
        !selection.is_empty() && !selection.chars().any(|ch| ch == '\n' || ch == '\r')
    })
}

/// Literal non-overlapping left-to-right matches of `query` in `source`. Case-insensitive
/// matching uses Rune kit's Unicode full case folding (`Fold::default`): ß/ẞ → ss, İ → i,
/// Greek sigma variants, accented Latin skeleton and full-width forms fold together while CJK
/// text matches exactly. Never regex or whole-word. `case_sensitive` keeps exact literal
/// substring matching (`Aa`).
pub(crate) fn find_matches(source: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if source.is_empty() || query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        let mut matches = Vec::new();
        let mut from = 0usize;
        while let Some(offset) = source[from..].find(query) {
            let start = from + offset;
            let end = start + query.len();
            matches.push(start..end);
            from = end;
        }
        return matches;
    }
    Fold::default().find(source, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_matches_handles_empty_inputs_and_literal_case_sensitive_ranges() {
        assert!(find_matches("", "a", false).is_empty());
        assert!(find_matches("abc", "", false).is_empty());
        assert!(find_matches("abc", "", true).is_empty());
        assert_eq!(
            find_matches("aaaa", "aa", true),
            vec![0..2, 2..4],
            "literal matches advance left-to-right without overlapping"
        );
        assert_eq!(find_matches("AaA", "aa", true), Vec::<Range<usize>>::new());
        let folded = find_matches("AaA", "aa", false);
        assert_eq!(folded.len(), 1);
        assert_eq!(
            &"AaA"[folded[0].clone()],
            "Aa",
            "matches advance left-to-right without overlapping after folding"
        );
        assert!(find_matches("中 文", "中文", true).is_empty());
        assert_eq!(find_matches("中文 查找 中文", "中文", true).len(), 2);
    }

    #[test]
    fn find_matches_uses_full_unicode_case_folding() {
        for (source, query) in [
            ("Straße", "STRASSE"),
            ("Straße", "strasse"),
            ("İstanbul", "istanbul"),
            ("İstanbul", "i"),
            ("ΟΔΟΣ", "οδος"),
            ("ΟΔΟΣ", "οδοσ"),
            ("Café Łódź", "cafe"),
            ("Café Łódź", "lodz"),
            ("ＣＡＴ", "cat"),
        ] {
            let matches = find_matches(source, query, false);
            assert!(
                !matches.is_empty(),
                "folded query {query:?} should match {source:?}"
            );
            assert!(
                find_matches(source, query, true).is_empty() || source.contains(query),
                "case-sensitive mode must not fold {query:?} in {source:?}"
            );
        }
        let matches = find_matches("Straße", "STRASSE", false);
        assert_eq!(matches, vec![0..7]);
        let matches = find_matches("İstanbul", "i", false);
        assert_eq!(matches.len(), 1);
        assert_eq!(&"İstanbul"[matches[0].clone()], "İ");
    }

    #[test]
    fn find_session_tracks_matches_navigation_and_reset() {
        let mut find = FindSession::default();
        assert!(!find.panel_open());
        assert!(find.matches().is_empty());

        let out = find.open("cat cat", Some("cat"));
        assert!(out.changed);
        assert!(find.panel_open());
        assert_eq!(find.query_text(), "cat");
        assert_eq!(find.matches().len(), 2);
        assert_eq!(find.current_range(), Some(0..3));

        assert!(find.next_match().changed);
        assert_eq!(find.current_index(), 1);
        assert!(find.next_match().changed);
        assert_eq!(find.current_index(), 0, "next wraps around");
        assert!(find.prev_match().changed);
        assert_eq!(find.current_index(), 1, "previous wraps around");

        find.open("cat cat", Some("cat\ncat"));
        assert_eq!(
            find.query_text(),
            "cat",
            "multi-line selections do not replace the query"
        );

        let out = find.open("cat dog", Some("dog"));
        assert!(out.changed);
        assert_eq!(find.query_text(), "dog");
        assert_eq!(find.matches().to_vec(), vec![4..7]);

        assert!(find.toggle_case("cat dog").changed);
        assert!(find.case_sensitive());
        find.query_mut().replace_text("CAT".to_owned());
        assert!(find.query_changed("cat dog").changed);
        assert!(find.matches().is_empty());
        assert!(!find.next_match().changed);
        assert!(!find.prev_match().changed);
        find.toggle_case("cat dog");
        assert!(!find.case_sensitive());
        find.query_mut().replace_text("CAT".to_owned());
        find.query_changed("cat dog");
        assert_eq!(find.matches().len(), 1);

        let closed = find.close();
        assert!(closed.changed);
        assert!(!find.panel_open());
        assert_eq!(find.query_text(), "CAT", "close retains query state");
        assert!(!find.source_changed("cat dog cat").changed);
        assert_eq!(find.matches().len(), 1, "closed panel ignores source edits");

        find.open("cat dog cat", None);
        assert_eq!(
            find.matches().len(),
            2,
            "reopening retains and recomputes matches"
        );
        assert!(find.reset().changed);
        assert!(!find.panel_open());
        assert_eq!(find.query_text(), "");
        assert_eq!(find.replacement_edit().text, "");
        assert!(find.matches().is_empty());
        assert_eq!(find.current_index(), 0);
        assert!(!find.case_sensitive());

        let mut empty_session = EditingSession::default();
        assert_eq!(
            find.replace_current(&mut empty_session, 1.0),
            FindEffect::default()
        );
        assert_eq!(
            find.replace_all(&mut empty_session, 1.0),
            FindEffect::default()
        );
    }

    struct MemoryNote {
        text: std::cell::RefCell<String>,
    }

    impl MemoryNote {
        fn new(text: &str) -> Self {
            Self {
                text: std::cell::RefCell::new(text.to_owned()),
            }
        }
    }

    impl crate::files::FileProvider for MemoryNote {
        fn list_dir(
            &self,
            _dir: &str,
        ) -> Result<Vec<crate::files::Entry>, crate::files::FileError> {
            Ok(Vec::new())
        }

        fn read(&self, _name: &str) -> Result<Vec<u8>, crate::files::FileError> {
            Ok(self.text.borrow().as_bytes().to_vec())
        }

        fn write(&self, _name: &str, bytes: &[u8]) -> Result<(), crate::files::FileError> {
            *self.text.borrow_mut() = String::from_utf8_lossy(bytes).into_owned();
            Ok(())
        }

        fn read_text(&self, _name: &str) -> Result<String, crate::files::FileError> {
            Ok(self.text.borrow().clone())
        }
    }

    #[test]
    fn find_replace_zero_matches_and_stale_invalid_ranges_leave_source_unchanged() {
        let files = MemoryNote::new("abc abc");
        let mut session = EditingSession::default();
        session.open(&files, "note.md").expect("open memory note");

        let mut no_match = FindSession::default();
        no_match.open("abc abc", Some("zzz"));
        assert!(no_match.matches().is_empty());
        assert_eq!(
            no_match.replace_all(&mut session, 1.0),
            FindEffect::default()
        );
        assert_eq!(session.source(), "abc abc");

        let mut stale = FindSession::default();
        stale.open("abc abc", Some("abc"));
        assert_eq!(stale.matches().len(), 2);
        // Shrink the source behind the find session's back so its stored match ranges are now
        // invalid; the whole replace_all batch must be rejected without changing source.
        let _ = session.replace_range(0..7, "x", 0.5);
        assert_eq!(session.source(), "x");
        let outcome = stale.replace_all(&mut session, 1.0);
        assert!(!outcome.source_changed);
        assert_eq!(outcome.due, None);
        assert_eq!(session.source(), "x");
        assert!(stale.matches().is_empty());
    }
}
