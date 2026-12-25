//! Pure formatting transformations for the edit-screen selection toolbar.
//!
//! Every action computes one byte-range replacement plus the resulting selection against an
//! immutable source string. Ranges are clamped to UTF-8 character boundaries and stay valid for
//! empty documents, empty selections and multi-line selections (including CRLF input).

use std::ops::Range;

use rune::Icon;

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
    /// Resulting selection `(start, end)` in the edited source (collapsed for a caret).
    pub selection: (usize, usize),
}

impl FormatAction {
    /// Stable short key used for element keys and tests' metadata.
    pub fn key(self) -> &'static str {
        match self {
            FormatAction::Bold => "bold",
            FormatAction::Italic => "italic",
            FormatAction::Strikethrough => "strikethrough",
            FormatAction::InlineCode => "inline-code",
            FormatAction::InlineMath => "inline-math",
            FormatAction::Link => "link",
            FormatAction::Heading => "heading",
            FormatAction::Quote => "quote",
            FormatAction::BulletList => "bullet-list",
            FormatAction::OrderedList => "ordered-list",
            FormatAction::TaskList => "task-list",
        }
    }

    /// zh-CN accessible label.
    pub fn label(self) -> &'static str {
        match self {
            FormatAction::Bold => strings::FORMAT_BOLD,
            FormatAction::Italic => strings::FORMAT_ITALIC,
            FormatAction::Strikethrough => strings::FORMAT_STRIKETHROUGH,
            FormatAction::InlineCode => strings::FORMAT_INLINE_CODE,
            FormatAction::InlineMath => strings::FORMAT_INLINE_MATH,
            FormatAction::Link => strings::FORMAT_LINK,
            FormatAction::Heading => strings::FORMAT_HEADING,
            FormatAction::Quote => strings::FORMAT_QUOTE,
            FormatAction::BulletList => strings::FORMAT_BULLET_LIST,
            FormatAction::OrderedList => strings::FORMAT_ORDERED_LIST,
            FormatAction::TaskList => strings::FORMAT_TASK_LIST,
        }
    }

    /// zh-CN accessible help text.
    pub fn help(self) -> &'static str {
        match self {
            FormatAction::Bold => strings::FORMAT_BOLD_DESC,
            FormatAction::Italic => strings::FORMAT_ITALIC_DESC,
            FormatAction::Strikethrough => strings::FORMAT_STRIKETHROUGH_DESC,
            FormatAction::InlineCode => strings::FORMAT_INLINE_CODE_DESC,
            FormatAction::InlineMath => strings::FORMAT_INLINE_MATH_DESC,
            FormatAction::Link => strings::FORMAT_LINK_DESC,
            FormatAction::Heading => strings::FORMAT_HEADING_DESC,
            FormatAction::Quote => strings::FORMAT_QUOTE_DESC,
            FormatAction::BulletList => strings::FORMAT_BULLET_LIST_DESC,
            FormatAction::OrderedList => strings::FORMAT_ORDERED_LIST_DESC,
            FormatAction::TaskList => strings::FORMAT_TASK_LIST_DESC,
        }
    }

    /// 1.8px line icon shown in the toolbar.
    pub fn icon(self) -> &'static Icon {
        match self {
            FormatAction::Bold => &ICON_BOLD,
            FormatAction::Italic => &ICON_ITALIC,
            FormatAction::Strikethrough => &ICON_STRIKETHROUGH,
            FormatAction::InlineCode => &ICON_INLINE_CODE,
            FormatAction::InlineMath => &ICON_INLINE_MATH,
            FormatAction::Link => &ICON_LINK,
            FormatAction::Heading => &ICON_HEADING,
            FormatAction::Quote => &ICON_QUOTE,
            FormatAction::BulletList => &ICON_BULLET_LIST,
            FormatAction::OrderedList => &ICON_ORDERED_LIST,
            FormatAction::TaskList => &ICON_TASK_LIST,
        }
    }

    fn inline_marker(self) -> Option<&'static str> {
        match self {
            FormatAction::Bold => Some("**"),
            FormatAction::Italic => Some("*"),
            FormatAction::Strikethrough => Some("~~"),
            FormatAction::InlineCode => Some("`"),
            FormatAction::InlineMath => Some("$"),
            _ => None,
        }
    }

    fn block_prefix(self) -> Option<&'static str> {
        match self {
            FormatAction::Heading => Some("## "),
            FormatAction::Quote => Some("> "),
            FormatAction::BulletList => Some("- "),
            FormatAction::TaskList => Some("- [ ] "),
            _ => None,
        }
    }
}

/// Applies `action` to `source` at `selection` without mutating `source`.
pub fn apply(source: &str, selection: (usize, usize), action: FormatAction) -> FormatEdit {
    let len = source.len();
    let start = floor_char_boundary(source, selection.0.min(selection.1).min(len));
    let end = floor_char_boundary(source, selection.0.max(selection.1).min(len));

    if let Some(marker) = action.inline_marker() {
        return apply_inline(source, start, end, marker);
    }
    if action == FormatAction::Link {
        return apply_link(source, start, end);
    }
    apply_block(source, start, end, action)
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
            selection: (caret, caret),
        };
    }
    let selected = &source[start..end];
    if selected.len() >= marker_len * 2
        && selected.starts_with(marker)
        && selected.ends_with(marker)
    {
        let inner = &selected[marker_len..selected.len() - marker_len];
        return FormatEdit {
            range: start..end,
            replacement: inner.to_owned(),
            selection: (start, start + inner.len()),
        };
    }
    if start >= marker_len
        && end + marker_len <= source.len()
        && source[..start].ends_with(marker)
        && source[end..].starts_with(marker)
    {
        let range_start = start - marker_len;
        return FormatEdit {
            range: range_start..end + marker_len,
            replacement: selected.to_owned(),
            selection: (range_start, range_start + selected.len()),
        };
    }
    let mut replacement = String::with_capacity(selected.len() + marker_len * 2);
    replacement.push_str(marker);
    replacement.push_str(selected);
    replacement.push_str(marker);
    FormatEdit {
        range: start..end,
        replacement,
        selection: (start + marker_len, end + marker_len),
    }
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
        selection: (url_start, url_start + url.len()),
    }
}

fn apply_block(source: &str, start: usize, end: usize, action: FormatAction) -> FormatEdit {
    let spans = line_spans(source);
    let first = line_index(&spans, start);
    let mut last = line_index(&spans, end);
    if end > start && last > first && end == spans[last].start {
        last -= 1;
    }
    let target = &spans[first..=last];
    let span_start = target[0].start;
    let span_end = target[target.len() - 1].end;
    let lines: Vec<&str> = target
        .iter()
        .map(|span| &source[span.start..span.end])
        .collect();

    if let Some(prefix) = action.block_prefix() {
        let all_prefixed = lines.iter().all(|line| line.starts_with(prefix));
        let new_lines: Vec<String> = if all_prefixed {
            lines
                .iter()
                .map(|line| line.strip_prefix(prefix).unwrap_or(line).to_owned())
                .collect()
        } else {
            lines
                .iter()
                .map(|line| {
                    let mut next = String::with_capacity(prefix.len() + line.len());
                    next.push_str(prefix);
                    next.push_str(line);
                    next
                })
                .collect()
        };
        let replacement = new_lines.join("\n");
        let selection = if start == end {
            let relative = start - span_start;
            let shifted = if all_prefixed {
                relative.saturating_sub(prefix.len())
            } else {
                relative + prefix.len()
            };
            (span_start + shifted, span_start + shifted)
        } else {
            (span_start, span_start + replacement.len())
        };
        return FormatEdit {
            range: span_start..span_end,
            replacement,
            selection,
        };
    }

    // Ordered list: all lines matching `^([ \t]*)\d+\. ` toggle off; otherwise prefix sequential
    // 1-based markers at each line start (preserving any original indentation after the marker).
    let markers: Vec<Option<(usize, usize)>> =
        lines.iter().map(|line| ordered_marker(line)).collect();
    let all_ordered = markers.iter().all(Option::is_some);
    let (new_lines, selection): (Vec<String>, (usize, usize)) = if all_ordered {
        let new_lines: Vec<String> = lines
            .iter()
            .zip(markers.iter())
            .map(|(line, marker)| {
                let (indent_end, marker_end) = marker.expect("all lines matched ordered marker");
                let mut next = String::with_capacity(line.len() - (marker_end - indent_end));
                next.push_str(&line[..indent_end]);
                next.push_str(&line[marker_end..]);
                next
            })
            .collect();
        let replacement_len: usize =
            new_lines.iter().map(String::len).sum::<usize>() + new_lines.len().saturating_sub(1);
        let selection = if start == end {
            let relative = start - span_start;
            let (indent_end, marker_end) = markers[0].expect("ordered marker");
            let shifted = if relative >= marker_end {
                relative - (marker_end - indent_end)
            } else if relative >= indent_end {
                indent_end
            } else {
                relative
            };
            (span_start + shifted, span_start + shifted)
        } else {
            (span_start, span_start + replacement_len)
        };
        (new_lines, selection)
    } else {
        let new_lines: Vec<String> = lines
            .iter()
            .enumerate()
            .map(|(index, line)| format!("{}. {line}", index + 1))
            .collect();
        let replacement_len: usize =
            new_lines.iter().map(String::len).sum::<usize>() + new_lines.len().saturating_sub(1);
        let selection = if start == end {
            let relative = start - span_start;
            let prefix_len = format!("{}. ", 1).len();
            let shifted = relative + prefix_len;
            (span_start + shifted, span_start + shifted)
        } else {
            (span_start, span_start + replacement_len)
        };
        (new_lines, selection)
    };
    let replacement = new_lines.join("\n");
    let selection = if start == end {
        selection
    } else {
        (span_start, span_start + replacement.len())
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

static ICON_INLINE_MATH: Icon = Icon {
    name: "am-format-math",
    view: 24.0,
    body: r#"<path d="M17 6.5H7.5l5 5.5-5 5.5H17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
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

static ICON_QUOTE: Icon = Icon {
    name: "am-format-quote",
    view: 24.0,
    body: r#"<path d="M6 7h5v5H8.5c0 2.4-.8 3.8-2 4.8M13.5 7h4.5v5h-2.5c0 2.4-.8 3.8-2 4.8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

static ICON_BULLET_LIST: Icon = Icon {
    name: "am-format-bullet-list",
    view: 24.0,
    body: r#"<circle cx="5" cy="7" r="1.5" fill="currentColor"/><circle cx="5" cy="12" r="1.5" fill="currentColor"/><circle cx="5" cy="17" r="1.5" fill="currentColor"/><path d="M9.5 7h9.5M9.5 12h9.5M9.5 17h9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

static ICON_ORDERED_LIST: Icon = Icon {
    name: "am-format-ordered-list",
    view: 24.0,
    body: r#"<path d="M4 7h2M5 6v3M4 15h2M5 14v3M10 7.5h9M10 12h9M10 16.5h9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

static ICON_TASK_LIST: Icon = Icon {
    name: "am-format-task-list",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="6" height="6" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M5.7 8l1.6 1.6L10 6.8M14 8h6M4 16h4M11 15h9M11 18h6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
