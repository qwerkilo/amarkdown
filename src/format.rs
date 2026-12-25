//! Pure formatting transformations for the edit-screen selection toolbar.
//!
//! Every action computes one byte-range replacement plus the resulting selection against an
//! immutable source string. Ranges are clamped to UTF-8 character boundaries and stay valid for
//! empty documents, empty selections and multi-line selections (including CRLF input).

use std::ops::Range;

use rune::Icon;

use crate::icons;
use crate::strings;

/// One formatting toolbar action, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatAction {
    Bold,
    Italic,
    Strikethrough,
    InlineCode,
    InlineMath,
    Link,
    Heading,
    Quote,
    BulletList,
    OrderedList,
    TaskList,
}

/// All formatting actions in toolbar order.
pub const ALL_ACTIONS: [FormatAction; 11] = [
    FormatAction::Bold,
    FormatAction::Italic,
    FormatAction::Strikethrough,
    FormatAction::InlineCode,
    FormatAction::InlineMath,
    FormatAction::Link,
    FormatAction::Heading,
    FormatAction::Quote,
    FormatAction::BulletList,
    FormatAction::OrderedList,
    FormatAction::TaskList,
];

/// A computed formatting edit: replace `range` with `replacement` and select `selection`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatEdit {
    /// Byte range in the original source to replace.
    pub range: Range<usize>,
    /// Replacement text for `range`.
    pub replacement: String,
    /// Resulting selection byte range in the edited source (empty for a caret).
    pub selection: Range<usize>,
}

#[derive(Clone, Copy)]
enum ActionKind {
    Inline(&'static str),
    Link,
    Block(&'static str),
    OrderedList,
}

#[derive(Clone, Copy)]
struct ActionMeta {
    key: &'static str,
    label: &'static str,
    help: &'static str,
    icon: &'static Icon,
    kind: ActionKind,
}

impl FormatAction {
    fn meta(self) -> ActionMeta {
        match self {
            FormatAction::Bold => ActionMeta {
                key: "bold",
                label: strings::FORMAT_BOLD,
                help: strings::FORMAT_BOLD_DESC,
                icon: &ICON_BOLD,
                kind: ActionKind::Inline("**"),
            },
            FormatAction::Italic => ActionMeta {
                key: "italic",
                label: strings::FORMAT_ITALIC,
                help: strings::FORMAT_ITALIC_DESC,
                icon: &ICON_ITALIC,
                kind: ActionKind::Inline("*"),
            },
            FormatAction::Strikethrough => ActionMeta {
                key: "strikethrough",
                label: strings::FORMAT_STRIKETHROUGH,
                help: strings::FORMAT_STRIKETHROUGH_DESC,
                icon: &ICON_STRIKETHROUGH,
                kind: ActionKind::Inline("~~"),
            },
            FormatAction::InlineCode => ActionMeta {
                key: "inline-code",
                label: strings::FORMAT_INLINE_CODE,
                help: strings::FORMAT_INLINE_CODE_DESC,
                icon: &ICON_INLINE_CODE,
                kind: ActionKind::Inline("`"),
            },
            FormatAction::InlineMath => ActionMeta {
                key: "inline-math",
                label: strings::FORMAT_INLINE_MATH,
                help: strings::FORMAT_INLINE_MATH_DESC,
                icon: &icons::ICON_MATH,
                kind: ActionKind::Inline("$"),
            },
            FormatAction::Link => ActionMeta {
                key: "link",
                label: strings::FORMAT_LINK,
                help: strings::FORMAT_LINK_DESC,
                icon: &ICON_LINK,
                kind: ActionKind::Link,
            },
            FormatAction::Heading => ActionMeta {
                key: "heading",
                label: strings::FORMAT_HEADING,
                help: strings::FORMAT_HEADING_DESC,
                icon: &ICON_HEADING,
                kind: ActionKind::Block("## "),
            },
            FormatAction::Quote => ActionMeta {
                key: "quote",
                label: strings::FORMAT_QUOTE,
                help: strings::FORMAT_QUOTE_DESC,
                icon: &icons::ICON_QUOTE,
                kind: ActionKind::Block("> "),
            },
            FormatAction::BulletList => ActionMeta {
                key: "bullet-list",
                label: strings::FORMAT_BULLET_LIST,
                help: strings::FORMAT_BULLET_LIST_DESC,
                icon: &icons::ICON_UNORDERED_LIST,
                kind: ActionKind::Block("- "),
            },
            FormatAction::OrderedList => ActionMeta {
                key: "ordered-list",
                label: strings::FORMAT_ORDERED_LIST,
                help: strings::FORMAT_ORDERED_LIST_DESC,
                icon: &icons::ICON_ORDERED_LIST,
                kind: ActionKind::OrderedList,
            },
            FormatAction::TaskList => ActionMeta {
                key: "task-list",
                label: strings::FORMAT_TASK_LIST,
                help: strings::FORMAT_TASK_LIST_DESC,
                icon: &icons::ICON_TASK_LIST,
                kind: ActionKind::Block("- [ ] "),
            },
        }
    }

    /// Stable short key used for the toolbar buttons' element keys.
    pub fn key(self) -> &'static str {
        self.meta().key
    }

    /// zh-CN accessible label.
    pub fn label(self) -> &'static str {
        self.meta().label
    }

    /// zh-CN accessible help text.
    pub fn help(self) -> &'static str {
        self.meta().help
    }

    /// 1.8px line icon shown in the toolbar.
    pub fn icon(self) -> &'static Icon {
        self.meta().icon
    }
}

/// Applies `action` to `source` at `selection` without mutating `source`.
pub fn apply(source: &str, selection: Range<usize>, action: FormatAction) -> FormatEdit {
    let len = source.len();
    let start = floor_char_boundary(source, selection.start.min(selection.end).min(len));
    let end = floor_char_boundary(source, selection.end.max(selection.start).min(len));

    match action.meta().kind {
        ActionKind::Inline(marker) => apply_inline(source, start, end, marker),
        ActionKind::Link => apply_link(source, start, end),
        ActionKind::Block(prefix) => apply_block_prefix(source, start, end, prefix),
        ActionKind::OrderedList => apply_ordered_list(source, start, end),
    }
}

fn apply_inline(source: &str, start: usize, end: usize, marker: &str) -> FormatEdit {
    let marker_len = marker.len();
    if start == end {
        let mut replacement = String::with_capacity(marker_len * 2);
        replacement.push_str(marker);
        replacement.push_str(marker);
        let caret = start + marker_len;
        return FormatEdit {
            range: start..end,
            replacement,
            selection: caret..caret,
        };
    }
    let selected = &source[start..end];
    if selected.len() >= marker_len * 2
        && selected.starts_with(marker)
        && selected.ends_with(marker)
        && self_wrapped_pair_available(selected, marker, marker_len)
    {
        let inner = &selected[marker_len..selected.len() - marker_len];
        return FormatEdit {
            range: start..end,
            replacement: inner.to_owned(),
            selection: start..start + inner.len(),
        };
    }
    if start >= marker_len
        && end + marker_len <= source.len()
        && source[..start].ends_with(marker)
        && source[end..].starts_with(marker)
        && surrounding_pair_available(source, start, end, marker, marker_len)
    {
        let range_start = start - marker_len;
        return FormatEdit {
            range: range_start..end + marker_len,
            replacement: selected.to_owned(),
            selection: range_start..range_start + selected.len(),
        };
    }
    let mut replacement = String::with_capacity(selected.len() + marker_len * 2);
    replacement.push_str(marker);
    replacement.push_str(selected);
    replacement.push_str(marker);
    FormatEdit {
        range: start..end,
        replacement,
        selection: start + marker_len..end + marker_len,
    }
}

/// Asterisk runs encode both italic (`*`) and bold (`**`) layers; a run only carries an italic
/// layer when its length is odd and a bold layer when it has at least two asterisks. Other inline
/// markers use one delimiter shape, so the adjacent pair already forms one layer.
fn asterisk_layer_available(left_run: usize, right_run: usize, marker_len: usize) -> bool {
    match marker_len {
        1 => left_run % 2 == 1 && right_run % 2 == 1,
        2 => left_run >= 2 && right_run >= 2,
        _ => left_run >= marker_len && right_run >= marker_len,
    }
}

/// Whether the selection's own leading/trailing markers form a removable layer for the action.
fn self_wrapped_pair_available(selected: &str, marker: &str, marker_len: usize) -> bool {
    if !is_asterisk_marker(marker) {
        return true;
    }
    let left_run = selected.bytes().take_while(|&b| b == b'*').count();
    let right_run = selected.bytes().rev().take_while(|&b| b == b'*').count();
    asterisk_layer_available(left_run, right_run, marker_len)
}

/// Whether the markers immediately outside the selection form a removable layer for the action.
fn surrounding_pair_available(
    source: &str,
    start: usize,
    end: usize,
    marker: &str,
    marker_len: usize,
) -> bool {
    if !is_asterisk_marker(marker) {
        return true;
    }
    let bytes = source.as_bytes();
    let left_run = bytes[..start]
        .iter()
        .rev()
        .take_while(|&&b| b == b'*')
        .count();
    let right_run = bytes[end..].iter().take_while(|&&b| b == b'*').count();
    asterisk_layer_available(left_run, right_run, marker_len)
}

fn is_asterisk_marker(marker: &str) -> bool {
    !marker.is_empty() && marker.bytes().all(|b| b == b'*')
}

fn apply_link(source: &str, start: usize, end: usize) -> FormatEdit {
    let url = strings::FORMAT_LINK_URL;
    let replacement = if start == end {
        format!("[{ur}]({url})", ur = strings::FORMAT_LINK_TEXT)
    } else {
        format!("[{}]({url})", &source[start..end])
    };
    let url_start = replacement
        .rfind(url)
        .map(|offset| start + offset)
        .unwrap_or(start + replacement.len());
    FormatEdit {
        range: start..end,
        replacement,
        selection: url_start..url_start + url.len(),
    }
}

/// Target line spans for a block action: every line intersecting a non-empty selection (ending
/// at the next line's start excludes that empty trailing line), or the caret's line.
fn block_target(source: &str, start: usize, end: usize) -> (usize, usize, Vec<&str>) {
    let spans = line_spans(source);
    let first = line_index(&spans, start);
    let mut last = line_index(&spans, end);
    if end > start && last > first && end == spans[last].start {
        last -= 1;
    }
    let target = &spans[first..=last];
    let span_start = target[0].start;
    let span_end = target[target.len() - 1].end;
    let lines = target
        .iter()
        .map(|span| &source[span.start..span.end])
        .collect();
    (span_start, span_end, lines)
}

fn leading_indent_len(line: &str) -> usize {
    line.bytes()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count()
}

fn is_blank_line(line: &str) -> bool {
    line.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r'))
}

/// Lines that receive a block prefix: blank lines are skipped when the target also has content
/// (so multi-line selections don't get stray markers on blank lines), while a selection made
/// entirely of blank lines still receives the prefix (e.g. formatting an empty document).
fn prefix_candidates(lines: &[&str]) -> Vec<usize> {
    if lines.iter().all(|line| is_blank_line(line)) {
        (0..lines.len()).collect()
    } else {
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| !is_blank_line(line))
            .map(|(index, _)| index)
            .collect()
    }
}

/// Maps a caret offset inside a target line when a prefix is inserted after its indentation.
fn caret_after_insert(relative: usize, indent_end: usize, prefix_len: usize) -> usize {
    if relative >= indent_end {
        relative + prefix_len
    } else {
        relative
    }
}

/// Maps a caret offset inside a target line when a prefix is removed from after its indentation.
fn caret_after_remove(relative: usize, indent_end: usize, prefix_len: usize) -> usize {
    let marker_end = indent_end + prefix_len;
    if relative <= indent_end {
        relative
    } else if relative >= marker_end {
        relative - prefix_len
    } else {
        indent_end
    }
}

fn apply_block_prefix(source: &str, start: usize, end: usize, prefix: &str) -> FormatEdit {
    let (span_start, span_end, lines) = block_target(source, start, end);
    let candidates = prefix_candidates(&lines);
    let all_prefixed = !candidates.is_empty()
        && candidates
            .iter()
            .all(|&index| lines[index][leading_indent_len(lines[index])..].starts_with(prefix));
    let new_lines: Vec<String> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if !candidates.contains(&index) {
                return (*line).to_owned();
            }
            let indent = leading_indent_len(line);
            let mut next = String::with_capacity(line.len() + prefix.len());
            next.push_str(&line[..indent]);
            if all_prefixed {
                next.push_str(&line[indent + prefix.len()..]);
            } else {
                next.push_str(prefix);
                next.push_str(&line[indent..]);
            }
            next
        })
        .collect();
    let replacement = new_lines.join("\n");
    let selection = if start == end {
        let relative = start - span_start;
        let indent_end = leading_indent_len(lines[0]);
        let shifted = if all_prefixed {
            caret_after_remove(relative, indent_end, prefix.len())
        } else {
            caret_after_insert(relative, indent_end, prefix.len())
        };
        span_start + shifted..span_start + shifted
    } else {
        span_start..span_start + replacement.len()
    };
    FormatEdit {
        range: span_start..span_end,
        replacement,
        selection,
    }
}

/// Ordered list: every numbered target line toggles its marker off (preserving indentation);
/// otherwise sequential 1-based markers are inserted after each line's leading indentation.
fn apply_ordered_list(source: &str, start: usize, end: usize) -> FormatEdit {
    let (span_start, span_end, lines) = block_target(source, start, end);
    let markers: Vec<Option<(usize, usize)>> =
        lines.iter().map(|line| ordered_marker(line)).collect();
    let candidates = prefix_candidates(&lines);
    let all_ordered =
        !candidates.is_empty() && candidates.iter().all(|&index| markers[index].is_some());
    let mut new_lines: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    if all_ordered {
        for &index in &candidates {
            let (indent_end, marker_end) = markers[index].expect("matched ordered marker");
            let line = lines[index];
            let mut next = String::with_capacity(line.len() - (marker_end - indent_end));
            next.push_str(&line[..indent_end]);
            next.push_str(&line[marker_end..]);
            new_lines[index] = next;
        }
    } else {
        for (number, &index) in (1usize..).zip(candidates.iter()) {
            let line = lines[index];
            let indent = leading_indent_len(line);
            let mut next = String::with_capacity(line.len() + 4);
            next.push_str(&line[..indent]);
            next.push_str(&format!("{number}. "));
            next.push_str(&line[indent..]);
            new_lines[index] = next;
        }
    }
    let replacement = new_lines.join("\n");
    let selection = if start == end {
        let relative = start - span_start;
        let shifted = if all_ordered {
            let (indent_end, marker_end) = markers[0].expect("matched ordered marker");
            caret_after_remove(relative, indent_end, marker_end - indent_end)
        } else {
            let indent_end = leading_indent_len(lines[0]);
            caret_after_insert(relative, indent_end, "1. ".len())
        };
        span_start + shifted..span_start + shifted
    } else {
        span_start..span_start + replacement.len()
    };
    FormatEdit {
        range: span_start..span_end,
        replacement,
        selection,
    }
}

fn floor_char_boundary(source: &str, offset: usize) -> usize {
    let mut index = offset.min(source.len());
    while index > 0 && !source.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn line_spans(source: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut start = 0usize;
    for (index, byte) in source.bytes().enumerate() {
        if byte == b'\n' {
            spans.push(start..index);
            start = index + 1;
        }
    }
    spans.push(start..source.len());
    spans
}

fn line_index(spans: &[Range<usize>], offset: usize) -> usize {
    spans
        .iter()
        .position(|span| offset >= span.start && offset <= span.end)
        .unwrap_or_else(|| spans.len().saturating_sub(1))
}

/// Parses an ordered-list marker line, returning `(indent_len, marker_end)`: the marker spans
/// from `indent_len` through the space after `N.` (leading indentation is preserved on removal).
fn ordered_marker(line: &str) -> Option<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t') {
        index += 1;
    }
    let indent_end = index;
    let digits_start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == digits_start
        || index + 1 >= bytes.len()
        || bytes[index] != b'.'
        || bytes[index + 1] != b' '
    {
        return None;
    }
    Some((indent_end, index + 2))
}

static ICON_BOLD: Icon = Icon {
    name: "am-format-bold",
    view: 24.0,
    body: r#"<path d="M8 5h5.2a3.4 3.4 0 0 1 0 6.8H8zM8 11.8h5.8a3.6 3.6 0 0 1 0 7.2H8z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#,
};

static ICON_ITALIC: Icon = Icon {
    name: "am-format-italic",
    view: 24.0,
    body: r#"<path d="M10 5h6M8 19h6M14.5 5l-5 14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

static ICON_STRIKETHROUGH: Icon = Icon {
    name: "am-format-strike",
    view: 24.0,
    body: r#"<path d="M6.5 8.2C7.5 5.8 10.5 5 13 5.6s3.5 2.8 1.8 4.2M17.5 15.8c-1 2.4-4 3.2-6.5 2.6s-3.5-2.8-1.8-4.2M4 12h16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

static ICON_INLINE_CODE: Icon = Icon {
    name: "am-format-code",
    view: 24.0,
    body: r#"<path d="M9 8l-4 4 4 4M15 8l4 4-4 4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

static ICON_LINK: Icon = Icon {
    name: "am-format-link",
    view: 24.0,
    body: r#"<path d="M10.2 13.8a4 4 0 0 0 5.7 0l2.8-2.8a4 4 0 0 0-5.7-5.7l-1.5 1.5M13.8 10.2a4 4 0 0 0-5.7 0l-2.8 2.8a4 4 0 0 0 5.7 5.7l1.5-1.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

static ICON_HEADING: Icon = Icon {
    name: "am-format-heading",
    view: 24.0,
    body: r#"<path d="M6 5.5v13M18 5.5v13M6 12h12" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn rg(start: usize, end: usize) -> Range<usize> {
        start..end
    }

    fn edited(
        source: &str,
        selection: Range<usize>,
        action: FormatAction,
    ) -> (String, Range<usize>) {
        let edit = apply(source, selection, action);
        let mut result = String::with_capacity(
            source.len() - (edit.range.end - edit.range.start) + edit.replacement.len(),
        );
        result.push_str(&source[..edit.range.start]);
        result.push_str(&edit.replacement);
        result.push_str(&source[edit.range.end..]);
        assert!(
            result.is_char_boundary(edit.selection.start)
                && result.is_char_boundary(edit.selection.end)
                && edit.selection.start <= edit.selection.end
                && edit.selection.end <= result.len(),
            "resulting selection {:?} is valid for {result:?}",
            edit.selection
        );
        (result, edit.selection)
    }

    #[test]
    fn apply_clamps_offsets_to_utf8_char_boundaries() {
        // "éß" occupies bytes 0..2 and 2..4; offsets inside either scalar clamp down.
        let (result, selection) = edited("éß", 1..3, FormatAction::Bold);
        assert_eq!(result, "**é**ß");
        assert_eq!(selection, 2..4);
        let (result, selection) = edited("éß", rg(3, 1), FormatAction::Bold);
        assert_eq!(
            result, "**é**ß",
            "reversed selections are ordered before clamping"
        );
        assert_eq!(selection, 2..4);
        let (result, selection) = edited("éß", 1..1, FormatAction::Bold);
        assert_eq!(
            result, "****éß",
            "offsets inside one scalar clamp to an empty selection"
        );
        assert_eq!(selection, 2..2);
        let (result, selection) = edited("éß", 99..100, FormatAction::Bold);
        assert_eq!(
            result, "éß****",
            "offsets past the end clamp to the source length"
        );
        assert_eq!(selection, 6..6);
    }

    #[test]
    fn block_actions_preserve_leading_indentation_and_crlf() {
        let source = "  aa\r\n\tbb\r\n";
        for (action, expected) in [
            (FormatAction::Heading, "  ## aa\r\n\t## bb\r\n"),
            (FormatAction::Quote, "  > aa\r\n\t> bb\r\n"),
            (FormatAction::BulletList, "  - aa\r\n\t- bb\r\n"),
            (FormatAction::TaskList, "  - [ ] aa\r\n\t- [ ] bb\r\n"),
            (FormatAction::OrderedList, "  1. aa\r\n\t2. bb\r\n"),
        ] {
            let (result, _) = edited(source, 0..source.len(), action);
            assert_eq!(
                result, expected,
                "{action:?} adds its prefix after indentation"
            );
            let (restored, _) = edited(&result, 0..result.len(), action);
            assert_eq!(
                restored, source,
                "{action:?} toggles off while preserving indentation"
            );
        }
    }

    #[test]
    fn block_actions_skip_blank_lines_in_mixed_selections() {
        let source = "aa\r\n\r\nbb\r\n";
        let (result, _) = edited(source, 0..source.len(), FormatAction::Heading);
        assert_eq!(result, "## aa\r\n\r\n## bb\r\n");
        let (result, _) = edited(source, 0..source.len(), FormatAction::OrderedList);
        assert_eq!(result, "1. aa\r\n\r\n2. bb\r\n");
        let (restored, _) = edited(&result, 0..result.len(), FormatAction::OrderedList);
        assert_eq!(restored, source);
    }

    #[test]
    fn adjacent_marker_toggles_remove_the_pair_around_the_selection() {
        // CommonMark pairs the opening `*` with the middle `*` as the emphasis around `a`; the
        // trailing `*` is an unrelated literal. Toggling italic off removes only that pair.
        let (result, selection) = edited("*a*b*", 1..2, FormatAction::Italic);
        assert_eq!(result, "ab*");
        assert_eq!(selection, 0..1);
        // The `**foo**` pair wraps the selection; the trailing `**` is an unmatched literal.
        let (result, selection) = edited("**foo**bar**", 2..5, FormatAction::Bold);
        assert_eq!(result, "foobar**");
        assert_eq!(selection, 0..3);
    }

    #[test]
    fn mismatched_and_triple_asterisk_runs_pair_by_marker_layer() {
        // Bold `**foo**` has no italic layer: italic wraps it into `***foo***` instead of
        // stripping one asterisk from each strong delimiter.
        let (result, selection) = edited("**foo**", 2..5, FormatAction::Italic);
        assert_eq!(result, "***foo***");
        assert_eq!(selection, 3..6);
        let (result, selection) = edited("**foo**", 0..7, FormatAction::Italic);
        assert_eq!(result, "***foo***");
        assert_eq!(selection, 1..8);
        // Triple runs carry both layers, so bold removes `**` leaving italic and vice versa.
        let (result, selection) = edited("***foo***", 3..6, FormatAction::Bold);
        assert_eq!(result, "*foo*");
        assert_eq!(selection, 1..4);
        let (result, selection) = edited("***foo***", 3..6, FormatAction::Italic);
        assert_eq!(result, "**foo**");
        assert_eq!(selection, 2..5);
    }
}
