//! Document statistics calculated purely from the Markdown source.

/// Word, character and paragraph counts for a document's source text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocumentStats {
    /// Each CJK character (Han, Hiragana, Katakana, Hangul) counts 1; each maximal run of
    /// non-CJK Unicode alphabetic/numeric characters counts 1; punctuation, symbols, Markdown
    /// markers and whitespace count 0.
    pub words: usize,
    /// Unicode scalar count of the whole source (including whitespace).
    pub chars_with_spaces: usize,
    /// Unicode scalar count excluding whitespace.
    pub chars_no_spaces: usize,
    /// Contiguous non-blank line blocks separated by blank (or whitespace-only) lines.
    pub paragraphs: usize,
}

impl DocumentStats {
    /// Calculates statistics from `source` (the same line-aligned summary monoid used by the
    /// incremental block index, applied to the whole source as one segment).
    pub fn from_source(source: &str) -> Self {
        BlockSummary::from_text(source).to_document_stats()
    }
}

/// Composable statistics summary for one line-aligned source segment (a block plus its trailing
/// separator lines). Combining summaries in source order yields the exact document statistics
/// without rescanning earlier blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BlockSummary {
    chars: usize,
    chars_no_spaces: usize,
    words: usize,
    leading_word: bool,
    trailing_word: bool,
    paragraphs: usize,
    first_line_nonblank: bool,
    last_line_nonblank: bool,
    has_lines: bool,
}

impl BlockSummary {
    /// Summarises one line-aligned source segment.
    pub(crate) fn from_text(text: &str) -> Self {
        let (chars, chars_no_spaces, words, leading_word, trailing_word) = word_summary(text);
        let (paragraphs, first_line_nonblank, last_line_nonblank, has_lines) =
            paragraph_summary(text);
        Self {
            chars,
            chars_no_spaces,
            words,
            leading_word,
            trailing_word,
            paragraphs,
            first_line_nonblank,
            last_line_nonblank,
            has_lines,
        }
    }

    /// Combines this summary with the following line-aligned segment.
    pub(crate) fn combine(self, next: Self) -> Self {
        let (paragraphs, first_line_nonblank, last_line_nonblank, has_lines) =
            combine_paragraphs(self, next);
        Self {
            chars: self.chars + next.chars,
            chars_no_spaces: self.chars_no_spaces + next.chars_no_spaces,
            words: self.words + next.words - usize::from(self.trailing_word && next.leading_word),
            leading_word: leading_word_of(self, next),
            trailing_word: trailing_word_of(self, next),
            paragraphs,
            first_line_nonblank,
            last_line_nonblank,
            has_lines,
        }
    }

    /// Adjusts a single-line segment summary for an interior inline edit that does not add or
    /// remove newlines. `left`/`right` are the characters immediately outside the replaced slice.
    pub(crate) fn apply_inline_edit(
        &mut self,
        old: &str,
        new: &str,
        left: Option<char>,
        right: Option<char>,
    ) -> Option<()> {
        let old_chars = old.chars().count();
        let new_chars = new.chars().count();
        self.chars = self
            .chars
            .checked_add_signed(new_chars as isize - old_chars as isize)?;
        let old_no_spaces = old.chars().filter(|ch| !ch.is_whitespace()).count();
        let new_no_spaces = new.chars().filter(|ch| !ch.is_whitespace()).count();
        self.chars_no_spaces = self
            .chars_no_spaces
            .checked_add_signed(new_no_spaces as isize - old_no_spaces as isize)?;
        let delta = inline_word_delta(old, new, left, right)?;
        self.words = self.words.checked_add_signed(delta)?;
        Some(())
    }

    /// Converts the aggregated summary into document statistics.
    pub(crate) fn to_document_stats(self) -> DocumentStats {
        DocumentStats {
            words: self.words,
            chars_with_spaces: self.chars,
            chars_no_spaces: self.chars_no_spaces,
            paragraphs: self.paragraphs,
        }
    }
}

fn word_char(ch: char) -> bool {
    !is_cjk_char(ch) && ch.is_alphanumeric()
}

fn inline_word_delta(
    old: &str,
    new: &str,
    left: Option<char>,
    right: Option<char>,
) -> Option<isize> {
    let left_word = left.is_some_and(word_char);
    let right_word = right.is_some_and(word_char);
    let before = inline_word_effect(old, left_word, right_word)?;
    let after = inline_word_effect(new, left_word, right_word)?;
    Some(after - before)
}

fn inline_word_effect(text: &str, left_word: bool, right_word: bool) -> Option<isize> {
    if text.is_empty() {
        return Some(-isize::from(left_word && right_word));
    }
    let mut words = 0isize;
    let mut in_word_run = false;
    let mut leading_word = false;
    let mut trailing_word = false;
    for (index, ch) in text.chars().enumerate() {
        let is_word = word_char(ch);
        if index == 0 {
            leading_word = is_word;
        }
        trailing_word = is_word;
        if is_cjk_char(ch) {
            words += 1;
            in_word_run = false;
        } else if ch.is_alphanumeric() {
            if !in_word_run {
                words += 1;
            }
            in_word_run = true;
        } else {
            in_word_run = false;
        }
    }
    Some(words - isize::from(left_word && leading_word) - isize::from(trailing_word && right_word))
}

fn word_summary(text: &str) -> (usize, usize, usize, bool, bool) {
    let mut chars = 0usize;
    let mut chars_no_spaces = 0usize;
    let mut words = 0usize;
    let mut leading_word = false;
    let mut trailing_word = false;
    let mut first_char = true;
    let mut in_word_run = false;
    for ch in text.chars() {
        chars += 1;
        chars_no_spaces += usize::from(!ch.is_whitespace());
        let cjk = is_cjk_char(ch);
        let word_char = !cjk && ch.is_alphanumeric();
        if first_char {
            leading_word = word_char;
            first_char = false;
        }
        trailing_word = word_char;
        if cjk {
            words += 1;
            in_word_run = false;
        } else if ch.is_alphanumeric() {
            if !in_word_run {
                words += 1;
            }
            in_word_run = true;
        } else {
            in_word_run = false;
        }
    }
    (chars, chars_no_spaces, words, leading_word, trailing_word)
}

fn paragraph_summary(text: &str) -> (usize, bool, bool, bool) {
    let mut paragraphs = 0usize;
    let mut first_line_nonblank = false;
    let mut last_line_nonblank = false;
    let mut has_lines = false;
    let mut first_line = true;
    let mut in_paragraph = false;
    for line in text.lines() {
        has_lines = true;
        let blank = line.trim().is_empty();
        if first_line {
            first_line_nonblank = !blank;
            first_line = false;
        }
        last_line_nonblank = !blank;
        if blank {
            in_paragraph = false;
        } else if !in_paragraph {
            paragraphs += 1;
            in_paragraph = true;
        }
    }
    (
        paragraphs,
        first_line_nonblank,
        last_line_nonblank,
        has_lines,
    )
}

fn combine_paragraphs(a: BlockSummary, b: BlockSummary) -> (usize, bool, bool, bool) {
    let joined = a.has_lines && b.has_lines && a.last_line_nonblank && b.first_line_nonblank;
    let paragraphs = a.paragraphs + b.paragraphs - usize::from(joined);
    let first = if a.has_lines {
        a.first_line_nonblank
    } else {
        b.first_line_nonblank
    };
    let last = if b.has_lines {
        b.last_line_nonblank
    } else {
        a.last_line_nonblank
    };
    (paragraphs, first, last, a.has_lines || b.has_lines)
}

fn leading_word_of(a: BlockSummary, b: BlockSummary) -> bool {
    if a.chars > 0 {
        a.leading_word
    } else {
        b.leading_word
    }
}

fn trailing_word_of(a: BlockSummary, b: BlockSummary) -> bool {
    if b.chars > 0 {
        b.trailing_word
    } else {
        a.trailing_word
    }
}

/// CJK scripts whose characters each count as one word: Han ideographs, Hiragana, Katakana and
/// Hangul.
fn is_cjk_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x1100..=0x11FF
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x3130..=0x318F
            | 0x31F0..=0x31FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7AF
            | 0xD7B0..=0xD7FF
            | 0xF900..=0xFAFF
            | 0xFF66..=0xFF9F
            | 0xFFA0..=0xFFDC
            | 0x20000..=0x2A6DF
            | 0x2A700..=0x2EBEF
            | 0x2F800..=0x2FA1F
            | 0x30000..=0x323AF
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_aligned_chunks(source: &str) -> Vec<&str> {
        let mut chunks = Vec::new();
        let mut start = 0usize;
        for (offset, ch) in source.char_indices() {
            if ch == '\n' {
                let end = offset + ch.len_utf8();
                chunks.push(&source[start..end]);
                start = end;
            }
        }
        if start < source.len() {
            chunks.push(&source[start..]);
        }
        chunks
    }

    #[test]
    fn block_summary_combine_matches_full_stats_on_line_aligned_chunks() {
        let long_emoji = "🚀".repeat(40);
        let documents = [
            "",
            "\n\n",
            "alpha\nbeta\n\ngamma\n",
            "\u{feff}# Title\r\n\r\nBody\r\n",
            "alpha\rbeta\r# Head\r",
            "# 标题 🚀\n\n你好 world Café\n\n- item\n",
            "abc-def 42\nfoo_bar\n",
            "--- *** !!!\n\nAlpha\nBeta\n\n\n   \nGamma\n",
            long_emoji.as_str(),
        ];
        for source in documents {
            let expected = DocumentStats::from_source(source);
            let mut combined = BlockSummary::default();
            for chunk in line_aligned_chunks(source) {
                combined = combined.combine(BlockSummary::from_text(chunk));
            }
            assert_eq!(combined.to_document_stats(), expected, "source {source:?}");
            assert_eq!(
                BlockSummary::default().combine(combined),
                combined,
                "identity combine for {source:?}"
            );
        }
    }

    #[test]
    fn block_summary_merges_latin_word_runs_and_paragraphs_across_blocks() {
        let left = BlockSummary::from_text("abc");
        let right = BlockSummary::from_text("def");
        assert_eq!(left.combine(right).words, 1);
        let spaced = BlockSummary::from_text(" def");
        assert_eq!(left.combine(spaced).words, 2);
        let cjk = BlockSummary::from_text("中文");
        assert_eq!(left.combine(cjk).words, 3);
        assert_eq!(cjk.combine(left).words, 3);
        assert_eq!(cjk.combine(cjk).words, 4);
        let emoji = BlockSummary::from_text("🚀");
        assert_eq!(left.combine(emoji).combine(right).words, 2);

        let line = BlockSummary::from_text("alpha\n");
        let next = BlockSummary::from_text("beta\n");
        assert_eq!(line.combine(next).paragraphs, 1);
        let blank = BlockSummary::from_text("\n");
        assert_eq!(line.combine(blank).combine(next).paragraphs, 2);
        assert_eq!(line.combine(BlockSummary::from_text("beta\n")).words, 2);
    }

    #[test]
    fn stats_of_empty_and_whitespace_only_sources_are_zero() {
        assert_eq!(DocumentStats::from_source(""), DocumentStats::default());
        assert_eq!(
            DocumentStats::from_source(" \t\r\n\n\u{3000}"),
            DocumentStats {
                words: 0,
                chars_with_spaces: 6,
                chars_no_spaces: 0,
                paragraphs: 0,
            }
        );
    }

    #[test]
    fn stats_count_cjk_words_runs_characters_and_paragraphs() {
        let source = "你好 world 123\n\n第二段\n";
        let stats = DocumentStats::from_source(source);
        assert_eq!(stats.words, 7);
        assert_eq!(stats.chars_with_spaces, source.chars().count());
        assert_eq!(stats.chars_no_spaces, 13);
        assert_eq!(stats.paragraphs, 2);

        let mixed = DocumentStats::from_source("abc-def 42\nfoo_bar");
        assert_eq!(mixed.words, 5);
        assert_eq!(
            mixed.paragraphs, 1,
            "contiguous non-blank lines share a paragraph"
        );

        let scripts = DocumentStats::from_source("あア한");
        assert_eq!(scripts.words, 3);
        assert_eq!(scripts.chars_no_spaces, 3);
        assert_eq!(scripts.paragraphs, 1);
    }

    #[test]
    fn stats_ignore_punctuation_symbols_and_count_paragraph_blocks() {
        let source = "--- *** !!!\n\nAlpha\nBeta\n\n\n   \nGamma\n";
        let stats = DocumentStats::from_source(source);
        assert_eq!(stats.words, 3, "Alpha Beta Gamma only");
        assert_eq!(stats.paragraphs, 3);
        assert_eq!(stats.chars_with_spaces, source.chars().count());
        assert_eq!(
            stats.chars_no_spaces,
            source.chars().filter(|ch| !ch.is_whitespace()).count()
        );
    }
}
