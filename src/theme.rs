//! The selected visual style, variant C 「书房」 (Study): light sage canvas, white paper cards,
//! one deep-green accent and dark ink-green code panels.
//!
//! Rune kit components read every colour from semantic `Kit` tokens, so the app only maps the
//! Study palette onto `Kit` and derives `MarkdownStyle` from it.

use rune::color::hex;
use rune::{Color, TextStyle};
use rune_kit::syntax::SyntaxTheme;
use rune_kit::{Kit, MarkdownStyle, Radius, TextAreaMetrics};

use crate::settings::FontSize;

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
    /// Removed-line tint inside diff panels.
    pub diff_removed: Color,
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
            diff_removed: c("#3a2320"),
        }
    }

    /// Dark palette; follows Android's system dark appearance.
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
            diff_removed: c("#33201d"),
        }
    }

    pub fn for_theme(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

/// Builds Rune kit's semantic tokens with the Study palette applied to both appearances, so no
/// component falls back to Rune's neutral blue-grey theme tokens.
pub fn study_kit(dark: bool) -> Kit {
    let p = StudyPalette::for_theme(dark);
    let mut k = Kit::neutral(dark);
    k.dark = dark;
    let c = &mut k.c;
    // Surfaces: sage canvas, paper cards, tinted accent surfaces and dark code bands.
    c.page = p.canvas;
    c.bg_deep = p.canvas;
    c.bg_base = p.paper;
    c.layer_01 = p.paper;
    c.layer_02 = p.accent_surface;
    c.layer_03 = p.code_highlight;
    c.layer_04 = p.accent_surface;
    c.bg_inverse = p.ink;
    c.bg_contrast = p.ink;
    c.bg_button_neutral = p.paper;
    c.bg_icon_button_contrast = p.ink;
    c.surface_base = p.accent_surface;
    c.surface_weak = p.accent_surface;
    c.surface_hover = p.accent_surface;
    c.surface_raised = p.paper;
    c.surface_raised_base = p.paper;
    c.surface_raised_hover = p.accent_surface;
    c.surface_float = p.paper;
    c.surface_disabled = p.accent_surface;
    // Text.
    c.text_base = p.ink;
    c.text_strong = p.ink;
    c.text_muted = p.muted;
    c.text_faint = p.muted;
    c.text_weak = p.muted;
    c.text_inverse = p.paper;
    c.text_contrast = p.paper;
    c.text_invert_strong = p.paper;
    c.text_accent = p.accent;
    c.std_text = p.ink;
    // Icons.
    c.icon_base = p.ink;
    c.icon_muted = p.muted;
    c.icon_faint = p.muted;
    c.icon_weaker = p.muted;
    c.icon_inverse = p.paper;
    c.icon_contrast = p.paper;
    c.icon_accent = p.accent;
    c.std_icon = p.muted;
    c.std_icon_strong = p.ink;
    c.std_icon_invert = p.paper;
    // Borders and focus.
    c.border_base = p.border;
    c.border_muted = p.border;
    c.border_strong = p.border;
    c.border_weak = p.border;
    c.border_hover = p.accent;
    c.border_active = p.accent;
    c.border_disabled = p.border;
    c.border_focus = p.accent;
    c.std_border = p.border;
    // Accent and interaction overlays.
    c.bg_accent = p.accent;
    c.submit_fg = p.on_accent;
    c.submit_icon = p.on_accent;
    c.hover = p.ink.alpha(if dark { 0.08 } else { 0.05 });
    c.pressed = p.ink.alpha(if dark { 0.14 } else { 0.09 });
    c.contrast_hover = p.paper.alpha(0.12);
    c.contrast_pressed = p.paper.alpha(0.20);
    c.knob = p.on_accent;
    c.knob_on = p.on_accent;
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
/// Standard source editor font size before document font-size scaling.
pub const EDITOR_FONT_SIZE: f32 = 13.5;
/// Standard source editor line height before document font-size scaling.
pub const EDITOR_LINE_HEIGHT: f32 = 24.0;
/// Standard code-block font size before document font-size scaling.
pub const CODE_FONT_SIZE: f32 = 13.0;
/// Standard code-block line height before document font-size scaling.
pub const CODE_LINE_HEIGHT: f32 = 20.0;
/// Code-block inner padding on both axes.
pub const CODE_BLOCK_PADDING: f32 = 12.0;
/// Built-in Markdown code-block corner radius and hairline border.
pub const CODE_BLOCK_RADIUS: f32 = 14.0;
pub const CODE_BLOCK_BORDER: f32 = 0.5;

/// The resolved 书房 appearance tokens for one effective appearance and document font size,
/// shared by the library, preview, editor and slash palette. UI chrome keeps fixed sizes; only
/// preview document content and the source editor read [`StudyTheme::font_scale`].
#[derive(Clone)]
pub struct StudyTheme {
    /// The Study palette's raw colours.
    pub palette: StudyPalette,
    /// Rune kit's semantic tokens for surfaces and components.
    pub kit: Kit,
    /// Editor tokens: [`StudyTheme::kit`] with monospace `TextArea` metrics.
    pub editor_kit: Kit,
    /// The 书房 Markdown look (fonts, spacing, code panels, link/quote inks).
    pub markdown: MarkdownStyle,
    /// Syntax colours for the dark code panels, from the dark Study kit.
    pub syntax: SyntaxTheme,
    /// Document font scale (1.0 standard, 1.15 large, 1.30 extra large).
    pub font_scale: f32,
}

impl StudyTheme {
    /// Resolves every appearance token for the given effective appearance with the standard
    /// document font size.
    pub fn for_theme(dark: bool) -> Self {
        Self::for_theme_with_font_size(dark, FontSize::Standard)
    }

    /// Resolves every appearance token for the given effective appearance and document font size.
    pub fn for_theme_with_font_size(dark: bool, font_size: FontSize) -> Self {
        let palette = StudyPalette::for_theme(dark);
        let kit = study_kit(dark);
        let scale = font_size.scale();
        let mut editor_kit = kit.clone();
        editor_kit.metrics.text_area = Some(TextAreaMetrics {
            style: TextStyle::new(EDITOR_FONT_SIZE * scale, 400.0)
                .lh(EDITOR_LINE_HEIGHT * scale)
                .mono(),
            padding: EDITOR_TEXT_PADDING,
        });
        // Code panels stay dark in both themes, so the highlighter uses the dark Study kit.
        let syntax = SyntaxTheme::from_kit(&study_kit(true));
        // `SyntaxTheme` is `Copy`, so markdown and the syntax field share the same theme by value.
        let markdown = markdown_style(&kit, palette, syntax, scale);
        Self {
            palette,
            kit,
            editor_kit,
            markdown,
            syntax,
            font_scale: scale,
        }
    }

    /// The scaled source editor line height used by edit-screen height budgets.
    pub fn editor_line_height(&self) -> f32 {
        EDITOR_LINE_HEIGHT * self.font_scale
    }
}

/// The 书房 Markdown look: 15pt body with airy line height, 30/800 titles, deep-green link
/// ink, dark ink-green code/diff panels (with a dark-legible syntax palette) and tinted pills.
fn markdown_style(k: &Kit, p: StudyPalette, syntax: SyntaxTheme, scale: f32) -> MarkdownStyle {
    MarkdownStyle::from_kit(k)
        .syntax_theme(syntax)
        .body_font(TextStyle::new(15.0 * scale, 400.0).lh(26.7 * scale))
        .heading_font(1, TextStyle::new(30.0 * scale, 800.0).lh(36.0 * scale))
        .heading_font(2, TextStyle::new(20.0 * scale, 700.0).lh(28.0 * scale))
        .heading_font(3, TextStyle::new(17.0 * scale, 700.0).lh(24.0 * scale))
        .heading_font(4, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .heading_font(5, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .heading_font(6, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .code_block_font(
            TextStyle::new(CODE_FONT_SIZE * scale, 400.0)
                .lh(CODE_LINE_HEIGHT * scale)
                .mono(),
        )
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
        .code_block_radius(CODE_BLOCK_RADIUS)
        .code_block_padding(CODE_BLOCK_PADDING, CODE_BLOCK_PADDING)
        .code_block_text(p.code_ink)
        .diff(p.code_highlight, p.diff_removed)
        .diff_text(p.code_ink, p.code_ink)
        .diff_hunk(p.code_muted)
        .diagram_max_width(296.0)
}
