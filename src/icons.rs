//! Shared 1.8px line icons used by both the selection format toolbar and the slash palette.

use rune::Icon;

/// Unordered list icon: bullets with lines.
pub(crate) static ICON_UNORDERED_LIST: Icon = Icon {
    name: "am-icon-unordered-list",
    view: 24.0,
    body: r#"<circle cx="5" cy="7" r="1.5" fill="currentColor"/><circle cx="5" cy="12" r="1.5" fill="currentColor"/><circle cx="5" cy="17" r="1.5" fill="currentColor"/><path d="M9.5 7h9.5M9.5 12h9.5M9.5 17h9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// Ordered list icon: sequential numbers with lines.
pub(crate) static ICON_ORDERED_LIST: Icon = Icon {
    name: "am-icon-ordered-list",
    view: 24.0,
    body: r#"<path d="M4 7h2M5 6v3M4 15h2M5 14v3M10 7.5h9M10 12h9M10 16.5h9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Task list icon: checkbox with a check mark and lines.
pub(crate) static ICON_TASK_LIST: Icon = Icon {
    name: "am-icon-task-list",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="6" height="6" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M5.7 8l1.6 1.6L10 6.8M14 8h6M4 16h4M11 15h9M11 18h6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Quote icon: opening quotation marks.
pub(crate) static ICON_QUOTE: Icon = Icon {
    name: "am-icon-quote",
    view: 24.0,
    body: r#"<path d="M6 7h5v5H8.5c0 2.4-.8 3.8-2 4.8M13.5 7h4.5v5h-2.5c0 2.4-.8 3.8-2 4.8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Math icon: sigma.
pub(crate) static ICON_MATH: Icon = Icon {
    name: "am-icon-math",
    view: 24.0,
    body: r#"<path d="M17 6.5H7.5l5 5.5-5 5.5H17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
