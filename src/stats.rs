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
    /// Calculates statistics from `source`.
    pub fn from_source(source: &str) -> Self {
        let mut words = 0usize;
        let mut chars_with_spaces = 0usize;
        let mut chars_no_spaces = 0usize;
        let mut in_word_run = false;
        for ch in source.chars() {
            chars_with_spaces += 1;
            if !ch.is_whitespace() {
                chars_no_spaces += 1;
            }
            if is_cjk_char(ch) {
                words += 1;
                in_word_run = false;
            } else if ch.is_alphanumeric() {
                if !in_word_run {
                    words += 1;
                    in_word_run = true;
                }
            } else {
                in_word_run = false;
            }
        }

        let mut paragraphs = 0usize;
        let mut in_paragraph = false;
        for line in source.lines() {
            if line.trim().is_empty() {
                in_paragraph = false;
            } else if !in_paragraph {
                paragraphs += 1;
                in_paragraph = true;
            }
        }

        Self {
            words,
            chars_with_spaces,
            chars_no_spaces,
            paragraphs,
        }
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
