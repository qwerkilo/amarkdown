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
