//! The selected visual style, variant C 「书房」 (Study): light sage canvas, white paper cards,
//! one deep-green accent and dark ink-green code panels.
//!
//! Rune kit components read every colour from semantic `Kit` tokens, so the app only maps the
//! Study palette onto `Kit` and derives `MarkdownStyle` from it.

use rune::color::hex;
use rune::{Color, TextStyle};
use rune_kit::syntax::SyntaxTheme;
use rune_kit::{Kit, MarkdownStyle, Radius, TextAreaMetrics};

fn c(hex_color: &str) -> Color {
    hex(hex_color).expect("study palette colour is valid hex")
}

/// The Study palette's raw colours (design doc: 色板（明 / 暗）).
#[derive(Clone, Copy, Debug)]
pub struct StudyPalette {
    /// Canvas behind the paper.
    pub canvas: Color,
    /// White paper cards.
    pub paper: Color,
    /// Body ink.
    pub ink: Color,
    /// Secondary text.
    pub muted: Color,
    /// Hairline card border.
    pub border: Color,
    /// The single deep-green accent.
    pub accent: Color,
    /// Tinted accent surface (pills, inline code, badges).
    pub accent_surface: Color,
    /// Text/icon ink on top of the accent.
    pub on_accent: Color,
    /// Dark code panel background.
    pub code_bg: Color,
    /// Code panel body ink.
    pub code_ink: Color,
    /// Code panel quiet ink.
    pub code_muted: Color,
    /// Highlighted code line / chip background.
    pub code_highlight: Color,
}

impl StudyPalette {
    /// Light palette (the default for the interface).
    pub fn light() -> Self {
        Self {
            canvas: c("#edf0eb"),
            paper: c("#fbfcf9"),
            ink: c("#14201b"),
            muted: c("#69766f"),
            border: c("#dde4dc"),
            accent: c("#0e6b4f"),
            accent_surface: c("#e1eee7"),
            on_accent: c("#ffffff"),
            code_bg: c("#10231c"),
            code_ink: c("#e6f1ea"),
            code_muted: c("#8fae9f"),
            code_highlight: c("#1c3d30"),
        }
    }

    /// Dark palette; wired to system dark mode by the theme ticket.
    pub fn dark() -> Self {
        Self {
            canvas: c("#0c120f"),
            paper: c("#111914"),
            ink: c("#e9f1eb"),
            muted: c("#93a49b"),
            border: c("#22312a"),
            accent: c("#45c092"),
            accent_surface: c("#173329"),
            on_accent: c("#06150f"),
            code_bg: c("#0a100d"),
            code_ink: c("#dfece3"),
            code_muted: c("#7e9588"),
            code_highlight: c("#17362b"),
        }
    }

    pub fn for_theme(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

/// Builds Rune kit's semantic tokens with the Study palette applied.
pub fn study_kit(dark: bool) -> Kit {
    let p = StudyPalette::for_theme(dark);
    let mut k = Kit::neutral(dark);
    k.dark = dark;
    k.c.page = p.canvas;
    k.c.bg_deep = p.canvas;
    k.c.layer_01 = p.paper;
    k.c.bg_base = p.paper;
    k.c.surface_raised = p.paper;
    k.c.layer_02 = p.accent_surface;
    k.c.layer_03 = p.code_highlight;
    k.c.text_base = p.ink;
    k.c.text_strong = p.ink;
    k.c.text_muted = p.muted;
    k.c.border_base = p.border;
    k.c.border_muted = p.border;
    k.c.bg_accent = p.accent;
    k.c.text_accent = p.accent;
    k.c.icon_accent = p.accent;
    k.c.border_focus = p.accent;
    k.c.submit_fg = p.on_accent;
    k.c.submit_icon = p.on_accent;
    k.radius = Radius {
        xs: 6.0,
        sm: 10.0,
        md: 14.0,
        lg: 18.0,
        xl: 20.0,
    };
    k
}

/// Source editor text padding inside the paper card (also reserved in the height budget).
pub const EDITOR_TEXT_PADDING: f32 = 12.0;

/// 书房 source editor tokens: the Study palette with a monospace `TextArea` metric so the
/// Markdown source is clearly legible on the paper card.
pub fn editor_kit(dark: bool) -> Kit {
    let mut k = study_kit(dark);
    k.metrics.text_area = Some(TextAreaMetrics {
        style: TextStyle::new(13.5, 400.0).lh(24.0).mono(),
        padding: EDITOR_TEXT_PADDING,
    });
    k
}

/// The 书房 Markdown look: 15pt body with airy line height, 30/800 titles, deep-green link
/// ink, dark ink-green code/diff panels (with a dark-legible syntax palette) and tinted pills.
pub fn markdown_style(k: &Kit, dark: bool) -> MarkdownStyle {
    let p = StudyPalette::for_theme(dark);
    // Code panels stay dark in both themes, so token colours come from the dark Study kit.
    let syntax = SyntaxTheme::from_kit(&study_kit(true));
    let diff_removed = if dark { c("#33201d") } else { c("#3a2320") };
    MarkdownStyle::from_kit(k)
        .syntax_theme(syntax)
        .body_font(TextStyle::new(15.0, 400.0).lh(26.7))
        .heading_font(1, TextStyle::new(30.0, 800.0).lh(36.0))
        .heading_font(2, TextStyle::new(20.0, 700.0).lh(28.0))
        .heading_font(3, TextStyle::new(17.0, 700.0).lh(24.0))
        .heading_margin(1, 4.0, 10.0)
        .heading_margin(2, 20.0, 8.0)
        .heading_margin(3, 16.0, 6.0)
        .paragraph_margin(0.0, 14.0)
        .link(p.accent)
        .strong_weight(700.0)
        .inline_code_bg(p.accent_surface)
        .inline_code_text(p.ink)
        .quote(p.accent, 3.0, 12.0, p.muted)
        .code_block(p.code_bg, p.code_highlight)
        .code_block_radius(14.0)
        .code_block_padding(12.0, 12.0)
        .code_block_text(p.code_ink)
        .diff(p.code_highlight, diff_removed)
        .diff_text(p.code_ink, p.code_ink)
        .diff_hunk(p.code_muted)
        .diagram_max_width(296.0)
}
