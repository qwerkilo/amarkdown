//! Slash command palette content: the four fixed commands, their standard fenced snippets and
//! the 书房 bubble body.

use rune::{El, Icon, TextStyle, Tx, col, icon, row, text};

use crate::app::State;
use crate::strings;
use crate::theme::StudyPalette;

/// Standard `tabs` fence with two sections: a closed fence with a trailing newline.
pub const SNIPPET_TABS: &str = "\n\n```tabs\n## 标签一\n- 内容一\n\n## 标签二\n- 内容二\n```\n";
/// Standard `fold` fence with a non-empty summary line.
pub const SNIPPET_FOLD: &str = "\n\n```fold\n补充备注…\n```\n";
/// Standard enhanced code fence with a title and a highlighted line.
pub const SNIPPET_CODE: &str =
    "\n\n```rust title=\"demo.rs\" {1}\nfn main() {\n    println!(\"hi\");\n}\n```\n";

/// One of the fixed slash palette commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashCommand {
    Tabs,
    Fold,
    Code,
    Image,
}

/// All palette commands in display order.
pub const COMMANDS: [SlashCommand; 4] = [
    SlashCommand::Tabs,
    SlashCommand::Fold,
    SlashCommand::Code,
    SlashCommand::Image,
];

impl SlashCommand {
    /// Short key used for element keys.
    pub fn key(self) -> &'static str {
        match self {
            SlashCommand::Tabs => "tabs",
            SlashCommand::Fold => "fold",
            SlashCommand::Code => "code",
            SlashCommand::Image => "image",
        }
    }

    /// zh-CN display name.
    pub fn name(self) -> &'static str {
        match self {
            SlashCommand::Tabs => strings::PALETTE_TABS_NAME,
            SlashCommand::Fold => strings::PALETTE_FOLD_NAME,
            SlashCommand::Code => strings::PALETTE_CODE_NAME,
            SlashCommand::Image => strings::PALETTE_IMAGE_NAME,
        }
    }

    /// zh-CN helper text for accessibility.
    pub fn help(self) -> &'static str {
        match self {
            SlashCommand::Tabs => strings::PALETTE_TABS_DESC,
            SlashCommand::Fold => strings::PALETTE_FOLD_DESC,
            SlashCommand::Code => strings::PALETTE_CODE_DESC,
            SlashCommand::Image => strings::PALETTE_IMAGE_DESC,
        }
    }

    /// Literal syntax token shown on the right and written in the fence info string.
    pub fn syntax(self) -> &'static str {
        match self {
            SlashCommand::Tabs => "tabs",
            SlashCommand::Fold => "fold",
            SlashCommand::Code => "rust",
            SlashCommand::Image => "image",
        }
    }

    /// Standard fenced snippet inserted by this command; `None` for the image picker command.
    pub fn snippet(self) -> Option<&'static str> {
        match self {
            SlashCommand::Tabs => Some(SNIPPET_TABS),
            SlashCommand::Fold => Some(SNIPPET_FOLD),
            SlashCommand::Code => Some(SNIPPET_CODE),
            SlashCommand::Image => None,
        }
    }

    /// 1.8px line icon for the command's tinted square.
    pub fn icon(self) -> &'static Icon {
        match self {
            SlashCommand::Tabs => &ICON_TABS,
            SlashCommand::Fold => &ICON_FOLD,
            SlashCommand::Code => &ICON_CODE,
            SlashCommand::Image => &ICON_IMAGE,
        }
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

/// Builds the palette bubble's inner body: a small muted title followed by the four fixed
/// command rows (icon square, name, right-aligned mono syntax hint).
pub fn body(p: StudyPalette) -> El {
    let mut list = col().key("palette-body").w_full().padding(6.0).child(
        text(strings::PALETTE_TITLE)
            .key("palette-title")
            .px(10.0)
            .pt(6.0)
            .pb(4.0)
            .font(TextStyle::new(11.0, 600.0).lh(15.0))
            .color(p.muted),
    );
    for command in COMMANDS {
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
    list
}
