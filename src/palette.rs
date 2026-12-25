//! Slash command palette content: the twelve fixed commands in two groups (upstream custom blocks
//! and standard Markdown), their templates and the scrollable 书房 bubble body.

use rune::{El, Icon, ScrollSpec, TextStyle, Tx, col, icon, row, text};

use crate::app::State;
use crate::strings;
use crate::theme::StudyTheme;

/// One of the fixed slash palette commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashCommand {
    Tabs,
    Fold,
    Code,
    Image,
    UnorderedList,
    OrderedList,
    TaskList,
    Quote,
    Table,
    Divider,
    Math,
    Mermaid,
}

/// All palette commands in display order: upstream four first, then standard Markdown eight.
pub const COMMANDS: [SlashCommand; 12] = [
    SlashCommand::Tabs,
    SlashCommand::Fold,
    SlashCommand::Code,
    SlashCommand::Image,
    SlashCommand::UnorderedList,
    SlashCommand::OrderedList,
    SlashCommand::TaskList,
    SlashCommand::Quote,
    SlashCommand::Table,
    SlashCommand::Divider,
    SlashCommand::Math,
    SlashCommand::Mermaid,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommandGroup {
    Upstream,
    Markdown,
}

impl CommandGroup {
    fn label(self) -> &'static str {
        match self {
            CommandGroup::Upstream => strings::PALETTE_GROUP_UPSTREAM,
            CommandGroup::Markdown => strings::PALETTE_GROUP_MARKDOWN,
        }
    }

    fn slug(self) -> &'static str {
        match self {
            CommandGroup::Upstream => "upstream",
            CommandGroup::Markdown => "markdown",
        }
    }
}

/// Metadata for one command; the single source of truth behind every accessor.
#[derive(Clone, Copy)]
struct CommandMeta {
    key: &'static str,
    name: &'static str,
    help: &'static str,
    syntax: &'static str,
    snippet: Option<&'static str>,
    icon: &'static Icon,
    group: CommandGroup,
}

impl SlashCommand {
    fn meta(self) -> CommandMeta {
        match self {
            SlashCommand::Tabs => CommandMeta {
                key: "tabs",
                name: strings::PALETTE_TABS_NAME,
                help: strings::PALETTE_TABS_DESC,
                syntax: strings::PALETTE_TABS_SYNTAX,
                snippet: Some(strings::SNIPPET_TABS),
                icon: &ICON_TABS,
                group: CommandGroup::Upstream,
            },
            SlashCommand::Fold => CommandMeta {
                key: "fold",
                name: strings::PALETTE_FOLD_NAME,
                help: strings::PALETTE_FOLD_DESC,
                syntax: strings::PALETTE_FOLD_SYNTAX,
                snippet: Some(strings::SNIPPET_FOLD),
                icon: &ICON_FOLD,
                group: CommandGroup::Upstream,
            },
            SlashCommand::Code => CommandMeta {
                key: "code",
                name: strings::PALETTE_CODE_NAME,
                help: strings::PALETTE_CODE_DESC,
                syntax: strings::PALETTE_CODE_SYNTAX,
                snippet: Some(strings::SNIPPET_CODE),
                icon: &ICON_CODE,
                group: CommandGroup::Upstream,
            },
            SlashCommand::Image => CommandMeta {
                key: "image",
                name: strings::PALETTE_IMAGE_NAME,
                help: strings::PALETTE_IMAGE_DESC,
                syntax: strings::PALETTE_IMAGE_SYNTAX,
                snippet: None,
                icon: &ICON_IMAGE,
                group: CommandGroup::Upstream,
            },
            SlashCommand::UnorderedList => CommandMeta {
                key: "unordered-list",
                name: strings::PALETTE_UNORDERED_LIST_NAME,
                help: strings::PALETTE_UNORDERED_LIST_DESC,
                syntax: strings::PALETTE_UNORDERED_LIST_SYNTAX,
                snippet: Some(strings::SNIPPET_UNORDERED_LIST),
                icon: &ICON_UNORDERED_LIST,
                group: CommandGroup::Markdown,
            },
            SlashCommand::OrderedList => CommandMeta {
                key: "ordered-list",
                name: strings::PALETTE_ORDERED_LIST_NAME,
                help: strings::PALETTE_ORDERED_LIST_DESC,
                syntax: strings::PALETTE_ORDERED_LIST_SYNTAX,
                snippet: Some(strings::SNIPPET_ORDERED_LIST),
                icon: &ICON_ORDERED_LIST,
                group: CommandGroup::Markdown,
            },
            SlashCommand::TaskList => CommandMeta {
                key: "task-list",
                name: strings::PALETTE_TASK_LIST_NAME,
                help: strings::PALETTE_TASK_LIST_DESC,
                syntax: strings::PALETTE_TASK_LIST_SYNTAX,
                snippet: Some(strings::SNIPPET_TASK_LIST),
                icon: &ICON_TASK_LIST,
                group: CommandGroup::Markdown,
            },
            SlashCommand::Quote => CommandMeta {
                key: "quote",
                name: strings::PALETTE_QUOTE_NAME,
                help: strings::PALETTE_QUOTE_DESC,
                syntax: strings::PALETTE_QUOTE_SYNTAX,
                snippet: Some(strings::SNIPPET_QUOTE),
                icon: &ICON_QUOTE,
                group: CommandGroup::Markdown,
            },
            SlashCommand::Table => CommandMeta {
                key: "table",
                name: strings::PALETTE_TABLE_NAME,
                help: strings::PALETTE_TABLE_DESC,
                syntax: strings::PALETTE_TABLE_SYNTAX,
                snippet: Some(strings::SNIPPET_TABLE),
                icon: &ICON_TABLE,
                group: CommandGroup::Markdown,
            },
            SlashCommand::Divider => CommandMeta {
                key: "divider",
                name: strings::PALETTE_DIVIDER_NAME,
                help: strings::PALETTE_DIVIDER_DESC,
                syntax: strings::PALETTE_DIVIDER_SYNTAX,
                snippet: Some(strings::SNIPPET_DIVIDER),
                icon: &ICON_DIVIDER,
                group: CommandGroup::Markdown,
            },
            SlashCommand::Math => CommandMeta {
                key: "math",
                name: strings::PALETTE_MATH_NAME,
                help: strings::PALETTE_MATH_DESC,
                syntax: strings::PALETTE_MATH_SYNTAX,
                snippet: Some(strings::SNIPPET_MATH),
                icon: &ICON_MATH,
                group: CommandGroup::Markdown,
            },
            SlashCommand::Mermaid => CommandMeta {
                key: "mermaid",
                name: strings::PALETTE_MERMAID_NAME,
                help: strings::PALETTE_MERMAID_DESC,
                syntax: strings::PALETTE_MERMAID_SYNTAX,
                snippet: Some(strings::SNIPPET_MERMAID),
                icon: &ICON_MERMAID,
                group: CommandGroup::Markdown,
            },
        }
    }

    /// Short key used for element keys.
    pub fn key(self) -> &'static str {
        self.meta().key
    }

    /// zh-CN display name.
    pub fn name(self) -> &'static str {
        self.meta().name
    }

    /// zh-CN helper text for accessibility.
    pub fn help(self) -> &'static str {
        self.meta().help
    }

    /// Literal syntax token shown on the right.
    pub fn syntax(self) -> &'static str {
        self.meta().syntax
    }

    /// Standard snippet inserted by this command; `None` for the image picker command.
    pub fn snippet(self) -> Option<&'static str> {
        self.meta().snippet
    }

    /// 1.8px line icon for the command's tinted square.
    pub fn icon(self) -> &'static Icon {
        self.meta().icon
    }

    fn group(self) -> CommandGroup {
        self.meta().group
    }
}

/// Tabs icon: two stacked rounded panels.
static ICON_TABS: Icon = Icon {
    name: "am-slash-tabs",
    view: 24.0,
    body: r#"<rect x="4" y="4" width="16" height="6" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="4" y="14" width="16" height="6" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

/// Fold icon: rounded panel with a downward chevron.
static ICON_FOLD: Icon = Icon {
    name: "am-slash-fold",
    view: 24.0,
    body: r#"<rect x="4" y="4" width="16" height="16" rx="3" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M8 10l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Enhanced code icon: angle brackets.
static ICON_CODE: Icon = Icon {
    name: "am-slash-code",
    view: 24.0,
    body: r#"<path d="M8 7l-4 5 4 5M16 7l4 5-4 5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 书房 palette icon: framed picture with a sun and mountain ridge.
static ICON_IMAGE: Icon = Icon {
    name: "am-slash-image",
    view: 24.0,
    body: r#"<rect x="3.5" y="5" width="17" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="8.5" cy="10" r="1.4" fill="currentColor"/><path d="M5.5 17l4.2-4.2 2.8 2.6 2.4-2.2 3.6 3.8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Unordered list icon: bullets with lines.
static ICON_UNORDERED_LIST: Icon = Icon {
    name: "am-slash-unordered-list",
    view: 24.0,
    body: r#"<circle cx="5" cy="7" r="1.5" fill="currentColor"/><circle cx="5" cy="12" r="1.5" fill="currentColor"/><circle cx="5" cy="17" r="1.5" fill="currentColor"/><path d="M9.5 7h9.5M9.5 12h9.5M9.5 17h9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// Ordered list icon: sequential numbers with lines.
static ICON_ORDERED_LIST: Icon = Icon {
    name: "am-slash-ordered-list",
    view: 24.0,
    body: r#"<path d="M4 7h2M5 6v3M4 15h2M5 14v3M10 7.5h9M10 12h9M10 16.5h9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Task list icon: checkbox with a check mark and lines.
static ICON_TASK_LIST: Icon = Icon {
    name: "am-slash-task-list",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="6" height="6" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M5.7 8l1.6 1.6L10 6.8M14 8h6M4 16h4M11 15h9M11 18h6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Quote icon: opening quotation marks.
static ICON_QUOTE: Icon = Icon {
    name: "am-slash-quote",
    view: 24.0,
    body: r#"<path d="M6 7h5v5H8.5c0 2.4-.8 3.8-2 4.8M13.5 7h4.5v5h-2.5c0 2.4-.8 3.8-2 4.8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Table icon: framed grid.
static ICON_TABLE: Icon = Icon {
    name: "am-slash-table",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="16" height="14" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M4 10h16M4 14.5h16M10.5 5v14" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

/// Divider icon: horizontal rule between short text strokes.
static ICON_DIVIDER: Icon = Icon {
    name: "am-slash-divider",
    view: 24.0,
    body: r#"<path d="M4 12h16M8 7h8M8 17h8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// Math icon: sigma.
static ICON_MATH: Icon = Icon {
    name: "am-slash-math",
    view: 24.0,
    body: r#"<path d="M17 6.5H7.5l5 5.5-5 5.5H17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Mermaid icon: connected diagram nodes.
static ICON_MERMAID: Icon = Icon {
    name: "am-slash-mermaid",
    view: 24.0,
    body: r#"<rect x="3.5" y="4" width="7" height="5" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="13.5" y="15" width="7" height="5" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M7 9v3.5h10V15M12 12.5 15 15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Builds the palette bubble's scrollable inner body: a small muted title, group headers for
/// 上游块 and 标准 Markdown, a hairline divider between them, and the twelve command rows
/// (icon square, name, right-aligned mono syntax hint). `max_height` caps the vertical viewport
/// so the palette stays above the FAB and software keyboard on short viewports.
pub fn body(theme: &StudyTheme, max_height: f32) -> El {
    let p = theme.palette;
    let mut list = col().key("palette-body").w_full().padding(6.0).child(
        text(strings::PALETTE_TITLE)
            .key("palette-title")
            .px(10.0)
            .pt(6.0)
            .pb(4.0)
            .font(TextStyle::new(11.0, 600.0).lh(15.0))
            .color(p.muted),
    );
    let mut current_group: Option<CommandGroup> = None;
    for command in COMMANDS {
        let group = command.group();
        if current_group != Some(group) {
            if current_group.is_some() {
                list = list.child(
                    col().w_full().pt(4.0).pb(2.0).child(
                        row()
                            .key("palette-group-divider")
                            .w_full()
                            .h(1.0)
                            .fill(p.border),
                    ),
                );
            }
            list = list.child(
                text(group.label())
                    .key(format!("palette-group-{}", group.slug()))
                    .px(10.0)
                    .pt(6.0)
                    .pb(2.0)
                    .font(TextStyle::new(11.0, 600.0).lh(15.0))
                    .color(p.muted),
            );
            current_group = Some(group);
        }
        let key = command.key();
        list = list.child(
            row()
                .key(format!("palette-item-{key}"))
                .role("button")
                .label(command.name())
                .help(command.help())
                .focusable(true)
                .press_on_return()
                .w_full()
                .items_center()
                .gap(10.0)
                .px(8.0)
                .py(8.0)
                .radius(12.0)
                .child(
                    row()
                        .key(format!("palette-icon-{key}"))
                        .size(32.0, 32.0)
                        .center()
                        .radius(10.0)
                        .fill(p.accent_surface)
                        .child(icon(command.icon(), 16.0).color(p.accent)),
                )
                .child(
                    text(command.name())
                        .key(format!("palette-name-{key}"))
                        .font(TextStyle::new(13.5, 600.0).lh(20.0))
                        .color(p.ink)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    text(command.syntax())
                        .key(format!("palette-syntax-{key}"))
                        .font(TextStyle::new(10.0, 500.0).lh(14.0).mono())
                        .color(p.muted),
                )
                .on_press(move |s: &mut State, tx: &mut Tx| s.insert_command(command, tx)),
        );
    }
    col()
        .key("palette-scroll")
        .w_full()
        .max_h(max_height)
        .scroll(ScrollSpec::default())
        .child(list)
}
