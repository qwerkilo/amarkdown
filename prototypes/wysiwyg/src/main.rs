//! Throwaway gate prototype for ticket 02 (full inline WYSIWYG in Rune).
//!
//! Three modes are built into one standalone Rune app:
//!   1. `Inline` — raw Markdown source kept in a single `TextArea`, with markers concealed via
//!      `El::conceal` and inline styles painted via `El::spans` + rich paragraph `Block`s. This is
//!      the closest native Rune editing surface to hidden-marker WYSIWYG.
//!   2. `Preview` — Rune kit's built-in read-only `Markdown` component, wrapped in a hit-testing
//!      diagnostic that asks `tx.text_at_in` for the clicked rendered text offset.
//!   3. `Fallback` — the locked fallback behaviour: every top-level block stays rendered by
//!      `Markdown`; clicking a block opens an inline `TextArea` holding that block's Markdown
//!      source with a live re-rendered preview below it, without jumping to full-page source.
//!
//! This is a disposable probe, not production code. It has no tests outside its own crate and
//! production `src/`/`tests/` are untouched.

#![forbid(unsafe_code)]

use rune::color::hex;
use rune::{
    AppSpec, Block, Color, Cx, El, RichStyle, ScrollSpec, Span, TextEdit, TextHit, TextStyle, Tx,
    col, row, text,
};
use rune_kit::syntax::SyntaxTheme;
use rune_kit::{Kit, Markdown, MarkdownStyle, MissingImage, TextArea};

#[cfg(test)]
mod proto_tests;

pub const DEMO_DOC: &str = "# 山间小记\n\n清晨的**雾**还没散，石板路上只有我一个人。\n\n- [ ] 带雨伞\n- [x] 相机\n\n> 山路很静，适合慢慢走。\n\n```rust\nfn main() {\n    println!(\"你好，书房\");\n}\n```\n\n| 项目 | 花费 |\n| --- | --- |\n| 交通 | 120 |\n| 住宿 | 200 |\n\n数学：$E = mc^2$\n\n$$\n\\int_0^1 x^2 dx = 1/3\n$$\n\n![山景](missing.png)\n\n[TOC]\n";

pub const DEBOUNCE: f64 = 0.6;

fn c(hex_color: &str) -> Color {
    hex(hex_color).expect("valid palette hex")
}

/// One semantic palette for the prototype; maps onto Kit tokens like the app's Study theme.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub canvas: Color,
    pub paper: Color,
    pub ink: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub accent_surface: Color,
    pub on_accent: Color,
    pub code_bg: Color,
    pub code_ink: Color,
    pub code_muted: Color,
    pub code_highlight: Color,
    pub diff_removed: Color,
}

impl Palette {
    fn light() -> Self {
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

    fn dark() -> Self {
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

    /// Extreme high-contrast palette (black/white/yellow).
    fn extreme() -> Self {
        Self {
            canvas: c("#ffffff"),
            paper: c("#ffffff"),
            ink: c("#000000"),
            muted: c("#202020"),
            border: c("#000000"),
            accent: c("#0033cc"),
            accent_surface: c("#e6edff"),
            on_accent: c("#ffffff"),
            code_bg: c("#000000"),
            code_ink: c("#ffffff"),
            code_muted: c("#d0d0d0"),
            code_highlight: c("#333333"),
            diff_removed: c("#ffd6d6"),
        }
    }

    /// Deliberately partial/low-contrast dark palette (custom themes may be saved with warnings).
    fn partial() -> Self {
        Self {
            canvas: c("#101418"),
            paper: c("#151b21"),
            ink: c("#d7dde2"),
            muted: c("#4b5560"),
            border: c("#222a30"),
            accent: c("#e07b39"),
            accent_surface: c("#2b2119"),
            on_accent: c("#1b1008"),
            code_bg: c("#05070a"),
            code_ink: c("#9ad1ff"),
            code_muted: c("#5f7f9a"),
            code_highlight: c("#263140"),
            diff_removed: c("#3a1f1f"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
    Light,
    Dark,
    Extreme,
    Partial,
}

impl ThemeKind {
    fn palette(self) -> Palette {
        match self {
            Self::Light => Palette::light(),
            Self::Dark => Palette::dark(),
            Self::Extreme => Palette::extreme(),
            Self::Partial => Palette::partial(),
        }
    }

    fn dark_flag(self) -> bool {
        matches!(self, Self::Dark | Self::Partial)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Light => "浅色",
            Self::Dark => "深色",
            Self::Extreme => "极端",
            Self::Partial => "部分低对比",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Light => "theme-light",
            Self::Dark => "theme-dark",
            Self::Extreme => "theme-extreme",
            Self::Partial => "theme-partial",
        }
    }

    fn all() -> [Self; 4] {
        [Self::Light, Self::Dark, Self::Extreme, Self::Partial]
    }
}

fn study_kit(p: Palette, dark: bool) -> Kit {
    let mut k = Kit::neutral(dark);
    k.dark = dark;
    let t = &mut k.c;
    t.page = p.canvas;
    t.bg_deep = p.canvas;
    t.bg_base = p.paper;
    t.layer_01 = p.paper;
    t.layer_02 = p.accent_surface;
    t.layer_03 = p.code_highlight;
    t.layer_04 = p.accent_surface;
    t.bg_inverse = p.ink;
    t.bg_contrast = p.ink;
    t.bg_button_neutral = p.paper;
    t.bg_icon_button_contrast = p.ink;
    t.surface_base = p.accent_surface;
    t.surface_weak = p.accent_surface;
    t.surface_hover = p.accent_surface;
    t.surface_raised = p.paper;
    t.surface_raised_base = p.paper;
    t.surface_raised_hover = p.accent_surface;
    t.surface_float = p.paper;
    t.surface_disabled = p.accent_surface;
    t.text_base = p.ink;
    t.text_strong = p.ink;
    t.text_muted = p.muted;
    t.text_faint = p.muted;
    t.text_weak = p.muted;
    t.text_inverse = p.paper;
    t.text_contrast = p.paper;
    t.text_invert_strong = p.paper;
    t.text_accent = p.accent;
    t.std_text = p.ink;
    t.icon_base = p.ink;
    t.icon_muted = p.muted;
    t.icon_faint = p.muted;
    t.icon_weaker = p.muted;
    t.icon_inverse = p.paper;
    t.icon_contrast = p.paper;
    t.icon_accent = p.accent;
    t.std_icon = p.muted;
    t.std_icon_strong = p.ink;
    t.std_icon_invert = p.paper;
    t.border_base = p.border;
    t.border_muted = p.border;
    t.border_strong = p.border;
    t.border_weak = p.border;
    t.border_hover = p.accent;
    t.border_active = p.accent;
    t.border_disabled = p.border;
    t.border_focus = p.accent;
    t.std_border = p.border;
    t.bg_accent = p.accent;
    t.submit_fg = p.on_accent;
    t.submit_icon = p.on_accent;
    t.hover = p.ink.alpha(if dark { 0.08 } else { 0.05 });
    t.pressed = p.ink.alpha(if dark { 0.14 } else { 0.09 });
    t.contrast_hover = p.paper.alpha(0.12);
    t.contrast_pressed = p.paper.alpha(0.20);
    t.knob = p.on_accent;
    t.knob_on = p.on_accent;
    k
}

fn markdown_style(k: &Kit, p: Palette) -> MarkdownStyle {
    let syntax = SyntaxTheme::from_kit(&study_kit(p, true));
    MarkdownStyle::from_kit(k)
        .syntax_theme(syntax)
        .body_font(TextStyle::new(15.0, 400.0).lh(26.7))
        .heading_font(1, TextStyle::new(30.0, 800.0).lh(36.0))
        .heading_font(2, TextStyle::new(20.0, 700.0).lh(28.0))
        .heading_font(3, TextStyle::new(17.0, 700.0).lh(24.0))
        .heading_font(4, TextStyle::new(13.0, 600.0).lh(20.0))
        .heading_font(5, TextStyle::new(13.0, 600.0).lh(20.0))
        .heading_font(6, TextStyle::new(13.0, 600.0).lh(20.0))
        .code_block_font(TextStyle::new(13.0, 400.0).lh(20.0).mono())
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
        .diff(p.code_highlight, p.diff_removed)
        .diff_text(p.code_ink, p.code_ink)
        .diff_hunk(p.code_muted)
        .diagram_max_width(296.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Inline,
    Preview,
    Fallback,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Inline => "Conceal 尝试",
            Self::Preview => "Markdown 只读",
            Self::Fallback => "块级退路",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Inline => "mode-inline",
            Self::Preview => "mode-preview",
            Self::Fallback => "mode-fallback",
        }
    }

    fn all() -> [Self; 3] {
        [Self::Inline, Self::Preview, Self::Fallback]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Saved,
    Saving,
    Failed,
}

impl SaveStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Saved => "已保存",
            Self::Saving => "保存中…",
            Self::Failed => "保存失败（草稿保留）",
        }
    }
}

/// Minimal copy of the app's EditingSession autosave semantics for the probe: one shared source
/// buffer, 600ms debounce, serialized latest-wins write, failed write retains source and status.
pub struct ProtoSession {
    pub source: String,
    pub saved: String,
    pub disk: String,
    pub due: Option<f64>,
    pub status: SaveStatus,
    pub fail_writes: bool,
    pub writes: usize,
}

impl ProtoSession {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_owned(),
            saved: source.to_owned(),
            disk: source.to_owned(),
            due: None,
            status: SaveStatus::Saved,
            fail_writes: false,
            writes: 0,
        }
    }

    pub fn edited(&mut self, now: f64) -> Option<f64> {
        if self.source == self.saved {
            self.status = SaveStatus::Saved;
            self.due = None;
            return None;
        }
        self.status = SaveStatus::Saving;
        let due = now + DEBOUNCE;
        self.due = Some(due);
        Some(due)
    }

    pub fn poll(&mut self, now: f64) -> bool {
        let Some(due) = self.due else {
            return false;
        };
        if now + 1e-6 < due {
            return false;
        }
        self.due = None;
        if self.fail_writes {
            self.status = SaveStatus::Failed;
            return true;
        }
        if self.source != self.saved {
            self.disk = self.source.clone();
            self.saved = self.source.clone();
            self.writes += 1;
        }
        self.status = SaveStatus::Saved;
        true
    }

    pub fn retry(&mut self, now: f64) -> Option<f64> {
        if self.source == self.saved {
            self.status = SaveStatus::Saved;
            self.due = None;
            return None;
        }
        self.status = SaveStatus::Saving;
        let due = now;
        self.due = Some(due);
        Some(due)
    }
}

pub struct State {
    pub session: ProtoSession,
    pub mode: Mode,
    pub theme: ThemeKind,
    /// Raw-Markdown single-field conceal attempt model (text mirrors `session.source` in Inline).
    pub edit: TextEdit,
    /// Active block source editor used by the Fallback mode.
    pub block_edit: TextEdit,
    pub active_block: Option<usize>,
    pub hit_log: String,
    pub math: rune_kit::math::Client,
}

impl Default for State {
    fn default() -> Self {
        let mut edit = TextEdit::new(DEMO_DOC);
        sync_edit_blocks(&mut edit);
        Self {
            session: ProtoSession::new(DEMO_DOC),
            mode: Mode::Inline,
            theme: ThemeKind::Light,
            edit,
            block_edit: TextEdit::default(),
            active_block: None,
            hit_log: "右键点击预览文字查看 TextHit（只有 rendered offset）".to_owned(),
            math: rune_kit::math::Client::default(),
        }
    }
}

impl State {
    pub fn with_doc(source: &str, mode: Mode, theme: ThemeKind) -> Self {
        let mut edit = TextEdit::new(source);
        sync_edit_blocks(&mut edit);
        let mut s = Self {
            session: ProtoSession::new(source),
            mode,
            theme,
            edit,
            block_edit: TextEdit::default(),
            active_block: None,
            hit_log: "右键点击预览文字查看 TextHit（只有 rendered offset）".to_owned(),
            math: rune_kit::math::Client::default(),
        };
        if mode == Mode::Fallback {
            s.active_block = Some(0);
            s.load_active_block();
        }
        s
    }

    fn sync_edit_from_session(&mut self) {
        if self.edit.text != self.session.source {
            self.edit.replace_text(self.session.source.clone());
            sync_edit_blocks(&mut self.edit);
        }
    }

    pub fn set_mode(&mut self, mode: Mode, tx: &mut Tx) {
        if self.mode == Mode::Inline && mode != Mode::Inline {
            // Inline edits already flow into session.source from on_change; nothing extra needed.
        }
        self.mode = mode;
        match mode {
            Mode::Inline => self.sync_edit_from_session(),
            Mode::Preview => {}
            Mode::Fallback => {
                if self.active_block.is_none() {
                    // Leave blocks rendered until clicked, matching the fallback entry.
                } else {
                    self.load_active_block();
                }
            }
        }
        if mode == Mode::Preview {
            self.hit_log = "右键点击预览文字查看 TextHit（只有 rendered offset）".to_owned();
        }
        let _ = tx;
    }

    fn on_inline_edit(&mut self, tx: &mut Tx) {
        let text = self.edit.text.clone();
        sync_edit_blocks(&mut self.edit);
        if self.session.source != text {
            self.session.source = text;
            if let Some(due) = self.session.edited(tx.clock()) {
                tx.wake_at(due);
            }
        }
    }

    fn load_active_block(&mut self) {
        if let Some(i) = self.active_block {
            let ranges = block_ranges(&self.session.source);
            if let Some(range) = ranges.get(i) {
                let block = self.session.source[range.clone()].to_owned();
                self.block_edit = TextEdit::new(block);
                sync_edit_blocks(&mut self.block_edit);
                return;
            }
        }
        self.block_edit = TextEdit::default();
    }

    fn open_block(&mut self, index: usize) {
        self.active_block = Some(index);
        self.load_active_block();
    }

    fn on_block_edit(&mut self, tx: &mut Tx) {
        let Some(i) = self.active_block else {
            return;
        };
        let old = self.session.source.clone();
        let ranges = block_ranges(&old);
        let Some(range) = ranges.get(i).cloned() else {
            return;
        };
        let mut updated = String::with_capacity(old.len() + self.block_edit.text.len());
        updated.push_str(&old[..range.start]);
        updated.push_str(&self.block_edit.text);
        updated.push_str(&old[range.end..]);
        if updated != self.session.source {
            self.session.source = updated;
            if let Some(due) = self.session.edited(tx.clock()) {
                tx.wake_at(due);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Minimal Markdown source decoration parser for the conceal attempt.
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct InlineElem {
    pub content: std::ops::Range<usize>,
    pub markers: Vec<std::ops::Range<usize>>,
    pub kind: InlineKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineKind {
    Bold,
    Italic,
    Code,
    Strike,
}

#[derive(Clone, Debug)]
pub struct LineInfo {
    pub start: usize,
    /// End of the line content, excluding `\n`.
    pub end: usize,
    /// End including `\n` when present.
    pub full_end: usize,
    pub block: Block,
    /// Line-level marker ranges hidden while the line is inactive.
    pub markers: Vec<std::ops::Range<usize>>,
}

#[derive(Clone, Debug, Default)]
pub struct ParsedDoc {
    pub lines: Vec<LineInfo>,
    pub inlines: Vec<InlineElem>,
    pub blocks: Vec<Block>,
}

/// Parses the subset of Markdown the conceal attempt can style natively. Everything else is
/// left as visible source text.
pub fn parse_doc(text: &str) -> ParsedDoc {
    let mut lines = Vec::new();
    let mut inlines = Vec::new();
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut pos = 0usize;
    while pos < text.len() {
        let nl = text[pos..].find('\n').map(|i| pos + i);
        let full_end = nl.map_or(text.len(), |i| i + 1);
        let mut end = nl.unwrap_or(text.len());
        if end > pos && text.as_bytes()[end - 1] == b'\r' {
            end -= 1;
        }
        let body = &text[pos..end];
        let trimmed = body.trim_start();
        let indent = body.len() - trimmed.len();
        if trimmed.starts_with("```") {
            blocks.push(Block::Paragraph);
            lines.push(LineInfo {
                start: pos,
                end,
                full_end,
                block: Block::Paragraph,
                // Fence lines are hidden entirely (including their newline) while inactive.
                markers: vec![pos..full_end],
            });
            in_code = !in_code;
            pos = full_end;
            continue;
        }
        if in_code {
            blocks.push(Block::Code);
            lines.push(LineInfo {
                start: pos,
                end,
                full_end,
                block: Block::Code,
                markers: Vec::new(),
            });
            pos = full_end;
            continue;
        }

        let mut block = Block::Paragraph;
        let mut line_markers = Vec::new();
        let mut inline_from = pos;
        let t = &text[pos + indent..end];
        if let Some((level, len)) = heading_prefix(t) {
            block = Block::Heading(level);
            line_markers.push(pos + indent..pos + indent + len);
            inline_from = pos + indent + len;
        } else if t.starts_with("> ") {
            block = Block::Quote;
            line_markers.push(pos + indent..pos + indent + 2);
            inline_from = pos + indent + 2;
        } else if (t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ "))
            && !t[2..].starts_with(['[', ' '])
        {
            block = Block::Bullet(0);
            line_markers.push(pos + indent..pos + indent + 2);
            inline_from = pos + indent + 2;
        } else if let Some(len) = ordered_prefix(t) {
            block = Block::Numbered(0);
            line_markers.push(pos + indent..pos + indent + len);
            inline_from = pos + indent + len;
        }
        blocks.push(block);
        lines.push(LineInfo {
            start: pos,
            end,
            full_end,
            block,
            markers: line_markers,
        });

        // Inline scan on this line (outside code fences). Only ASCII delimiters are probed; all
        // offsets stay UTF-8 byte offsets.
        let mut i = inline_from.max(pos);
        while i < end {
            let rest = &text[i..end];
            if rest.starts_with("**") {
                if let Some(rel) = rest[2..].find("**") {
                    let close = i + 2 + rel;
                    let content = i + 2..close;
                    if !content.is_empty() {
                        inlines.push(InlineElem {
                            content: content.clone(),
                            markers: vec![i..i + 2, close..close + 2],
                            kind: InlineKind::Bold,
                        });
                        i = close + 2;
                        continue;
                    }
                }
            } else if rest.starts_with("~~") {
                if let Some(rel) = rest[2..].find("~~") {
                    let close = i + 2 + rel;
                    let content = i + 2..close;
                    if !content.is_empty() {
                        inlines.push(InlineElem {
                            content: content.clone(),
                            markers: vec![i..i + 2, close..close + 2],
                            kind: InlineKind::Strike,
                        });
                        i = close + 2;
                        continue;
                    }
                }
            } else if rest.starts_with('`') {
                if let Some(rel) = rest[1..].find('`') {
                    let close = i + 1 + rel;
                    let content = i + 1..close;
                    if !content.is_empty() {
                        inlines.push(InlineElem {
                            content: content.clone(),
                            markers: vec![i..i + 1, close..close + 1],
                            kind: InlineKind::Code,
                        });
                        i = close + 1;
                        continue;
                    }
                }
            } else if rest.starts_with('*') && !rest.starts_with("**") {
                if let Some(rel) = rest[1..].find('*') {
                    let close = i + 1 + rel;
                    let content = i + 1..close;
                    if !content.is_empty() && !text[content.clone()].contains('\n') {
                        inlines.push(InlineElem {
                            content: content.clone(),
                            markers: vec![i..i + 1, close..close + 1],
                            kind: InlineKind::Italic,
                        });
                        i = close + 1;
                        continue;
                    }
                }
            }
            // Advance one UTF-8 char.
            let ch_len = rest.chars().next().map_or(1, char::len_utf8);
            i += ch_len;
        }
        pos = full_end;
    }
    if text.is_empty() {
        blocks.push(Block::Paragraph);
        lines.push(LineInfo {
            start: 0,
            end: 0,
            full_end: 0,
            block: Block::Paragraph,
            markers: Vec::new(),
        });
    }
    ParsedDoc {
        lines,
        inlines,
        blocks,
    }
}

fn heading_prefix(t: &str) -> Option<(u8, usize)> {
    let hashes = t.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && t.as_bytes().get(hashes) == Some(&b' ') {
        Some((hashes as u8, hashes + 1))
    } else {
        None
    }
}

fn ordered_prefix(t: &str) -> Option<usize> {
    let digits = t.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0
        && t.as_bytes().get(digits) == Some(&b'.')
        && t.as_bytes().get(digits + 1) == Some(&b' ')
    {
        Some(digits + 2)
    } else {
        None
    }
}

fn sync_edit_blocks(edit: &mut TextEdit) {
    let parsed = parse_doc(&edit.text);
    edit.set_blocks(parsed.blocks);
}

/// Ranges of top-level blocks separated by blank lines (ranges exclude surrounding blank lines).
pub fn block_ranges(source: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] == b'\n' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let mut end = i;
        while i < bytes.len() {
            if bytes[i] == b'\n' {
                // A blank line (two consecutive newlines, optionally spaces between) ends block.
                let mut j = i + 1;
                while j < bytes.len()
                    && (bytes[j] == b' ' || bytes[j] == b'\t' || bytes[j] == b'\r')
                {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'\n' {
                    end = i;
                    i = j + 1;
                    break;
                }
            }
            i += 1;
            end = i;
        }
        while end > start && (bytes[end - 1] == b'\n' || bytes[end - 1] == b'\r') {
            end -= 1;
        }
        if end > start {
            out.push(start..end);
        }
    }
    out
}

pub fn conceal_ranges(
    parsed: &ParsedDoc,
    selection: (usize, usize),
) -> Vec<std::ops::Range<usize>> {
    let (a, b) = selection;
    let mut out = Vec::new();
    for line in &parsed.lines {
        let active = a <= line.full_end && b >= line.start;
        if !active {
            out.extend(line.markers.iter().cloned());
        }
    }
    for elem in &parsed.inlines {
        let active = a <= elem.content.end && b >= elem.content.start;
        if !active {
            out.extend(elem.markers.iter().cloned());
        }
    }
    out.sort_by_key(|r| (r.start, r.end));
    out
}

pub fn inline_spans(parsed: &ParsedDoc, p: Palette) -> Vec<Span> {
    let mut spans = Vec::new();
    for elem in &parsed.inlines {
        let s = elem.content.start as u32;
        let e = elem.content.end as u32;
        let span = match elem.kind {
            InlineKind::Bold => Span::new(s as usize, e as usize).weight(700.0).color(p.ink),
            InlineKind::Italic => Span::new(s as usize, e as usize).italic().color(p.ink),
            InlineKind::Code => Span::new(s as usize, e as usize)
                .mono()
                .color(p.code_fg_for_inline())
                .bg(p.accent_surface, 2.0),
            InlineKind::Strike => Span::new(s as usize, e as usize).color(p.muted),
        };
        spans.push(span);
    }
    spans
}

impl Palette {
    fn code_fg_for_inline(&self) -> Color {
        self.ink
    }
}

// ---------------------------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------------------------

fn chip(
    key: &str,
    label: &str,
    active: bool,
    p: Palette,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.to_owned())
        .focusable(true)
        .press_on_return()
        .px(8.0)
        .py(4.0)
        .radius(999.0)
        .fill(if active { p.accent } else { p.accent_surface })
        .border(1.0, if active { p.accent } else { p.border })
        .child(
            text(label.to_owned())
                .font(TextStyle::new(10.5, 600.0).lh(14.0))
                .color(if active { p.on_accent } else { p.ink }),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| on_press(s, tx))
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = s.theme.palette();
    let dark = s.theme.dark_flag();
    let k = study_kit(p, dark);
    let md = markdown_style(&k, p);
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let window = cx.window_size();

    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .child(
            text("即时预览 WYSIWYG 原型")
                .key("proto-title")
                .font(TextStyle::new(14.0, 700.0).lh(18.0))
                .color(p.ink),
        )
        .child(
            text(s.session.status.label())
                .key("save-status")
                .font(TextStyle::new(10.5, 500.0).lh(14.0))
                .color(if s.session.status == SaveStatus::Failed {
                    p.accent
                } else {
                    p.muted
                }),
        );

    let mode_row = row()
        .key("mode-row")
        .w_full()
        .gap(6.0)
        .children(Mode::all().into_iter().map(|m| {
            chip(m.key(), m.label(), s.mode == m, p, move |s, tx| {
                s.set_mode(m, tx)
            })
        }));

    let theme_row =
        row()
            .key("theme-row")
            .w_full()
            .gap(6.0)
            .children(ThemeKind::all().into_iter().map(|t| {
                chip(t.key(), t.label(), s.theme == t, p, move |s, _tx| {
                    s.theme = t;
                })
            }));

    let (diag, content) = match s.mode {
        Mode::Inline => {
            let parsed = parse_doc(&s.edit.text);
            let sel = s.edit.range();
            let conceal = conceal_ranges(&parsed, sel);
            let spans = inline_spans(&parsed, p);
            let rich = RichStyle {
                code_fg: Some(p.code_ink),
                code_bg: p.accent_surface,
                code_block_bg: p.code_bg,
                link: p.accent,
                quote_bar: p.accent,
                marker: Some(p.muted),
            };
            let avail_h = (window.1 - top - bottom - 190.0).max(180.0);
            let editor = TextArea::new(&s.edit)
                .label("即时预览文本编辑（conceal 尝试）")
                .rows(10)
                .auto_grow(10, 50_000)
                .max_height(avail_h)
                .width(None)
                .plain()
                .return_inserts_newline(true)
                .scroll_bar(true)
                .spans(spans)
                .conceal(conceal)
                .rich_style(rich)
                .on_edit(|s: &mut State| &mut s.edit)
                .on_change(|s: &mut State, tx: &mut Tx| s.on_inline_edit(tx))
                .build(&k)
                .key("inline-editor");
            let card = col()
                .key("inline-card")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .fill(p.paper)
                .radius(18.0)
                .border(1.0, p.border)
                .padding(12.0)
                .child(editor);
            let diag = format!(
                "隐藏标记 / 显示活动标记 · 源字节 {}..{} · 仅文本级样式",
                sel.0, sel.1
            );
            (diag, card)
        }
        Mode::Preview => {
            let doc = Markdown::new(s.session.source.clone())
                .key("preview-markdown")
                .style(md)
                .selectable(true)
                .missing_image(MissingImage::AltText)
                .windowed(true)
                .build(&k)
                .w_full()
                .min_w(0.0);
            let hit_root = col()
                .key("markdown-root")
                .w_full()
                .on_secondary_press(|_s: &mut State, press, tx: &mut Tx| {
                    tx.text_at_in(
                        "markdown-root",
                        press.x,
                        press.y,
                        true,
                        |s: &mut State, hit: Option<TextHit>, _| {
                        s.hit_log = match hit {
                            Some(h) => format!(
                                "TextHit: path={} key={:?} offset={} (rendered bytes, no source offset API)",
                                h.path(),
                                h.key(),
                                h.offset()
                            ),
                            None => "TextHit: none".to_owned(),
                        };
                        },
                    );
                })
                .child(doc);
            let card = col()
                .key("preview-card")
                .w_full()
                .fill(p.paper)
                .radius(18.0)
                .border(1.0, p.border)
                .padding(16.0)
                .child(hit_root);
            let scroll = col()
                .key("preview-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(card);
            (s.hit_log.clone(), scroll)
        }
        Mode::Fallback => {
            let ranges = block_ranges(&s.session.source);
            let mut children = Vec::with_capacity(ranges.len() * 2);
            for (i, range) in ranges.iter().enumerate() {
                let block_src = s.session.source[range.clone()].to_owned();
                if s.active_block == Some(i) {
                    let editor = TextArea::new(&s.block_edit)
                        .label("块 Markdown 源码")
                        .rows(3)
                        .auto_grow(3, 16)
                        .width(None)
                        .plain()
                        .return_inserts_newline(true)
                        .on_edit(|s: &mut State| &mut s.block_edit)
                        .on_change(|s: &mut State, tx: &mut Tx| s.on_block_edit(tx))
                        .build(&k)
                        .key("block-editor");
                    let live = Markdown::new(s.block_edit.text.clone())
                        .key("block-live-preview")
                        .style(md.clone())
                        .selectable(false)
                        .missing_image(MissingImage::AltText)
                        .build(&k)
                        .w_full()
                        .min_w(0.0);
                    let active_card = col()
                        .key("block-active")
                        .w_full()
                        .gap(6.0)
                        .padding(10.0)
                        .radius(12.0)
                        .fill(p.paper)
                        .border(1.0, p.accent)
                        .child(
                            row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(format!("块 {} · 内联源码编辑", i + 1))
                                        .font(TextStyle::new(11.0, 700.0).lh(15.0))
                                        .color(p.accent),
                                )
                                .child(chip("block-done", "完成", false, p, |s, _tx| {
                                    s.active_block = None;
                                })),
                        )
                        .child(editor)
                        .child(
                            text("实时渲染预览")
                                .font(TextStyle::new(10.0, 600.0).lh(13.0))
                                .color(p.muted),
                        )
                        .child(live);
                    children.push(active_card);
                } else {
                    let rendered = Markdown::new(block_src.clone())
                        .key(format!("block-markdown-{i}"))
                        .style(md.clone())
                        .selectable(false)
                        .missing_image(MissingImage::AltText)
                        .build(&k)
                        .w_full()
                        .min_w(0.0);
                    let clickable = col()
                        .key(format!("block-{i}"))
                        .role("button")
                        .label(format!("编辑块 {}", i + 1))
                        .focusable(true)
                        .press_on_return()
                        .w_full()
                        .padding(6.0)
                        .radius(10.0)
                        .border(1.0, p.border)
                        .fill(p.paper)
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.open_block(i);
                            tx.focus_when_shown("block-editor", false);
                        })
                        .child(rendered);
                    children.push(clickable);
                }
            }
            let card = col()
                .key("fallback-document")
                .w_full()
                .gap(8.0)
                .children(children);
            let scroll = col()
                .key("fallback-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(card);
            (
                "点击任意块打开块内源码编辑器；其他块保持渲染，不跳整页源码".to_owned(),
                scroll,
            )
        }
    };

    let diag_el = text(diag)
        .key("proto-diag")
        .w_full()
        .font(TextStyle::new(10.0, 400.0).lh(13.0))
        .color(p.muted)
        .wrap();

    col()
        .key("proto-root")
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top + 10.0)
        .pr(right + 12.0)
        .pb(bottom + 10.0)
        .pl(left + 12.0)
        .gap(6.0)
        .child(header)
        .child(mode_row)
        .child(theme_row)
        .child(diag_el)
        .child(content)
}

pub fn poll(s: &mut State, t: f64, _tx: &mut Tx) -> bool {
    let mut changed = s.session.poll(t);
    changed |= s.math.changed();
    changed
}

const SCENES: &[(&str, fn(&mut State))] = &[
    ("inline-light", |s| {
        s.mode = Mode::Inline;
        s.theme = ThemeKind::Light;
    }),
    ("inline-active", |s| {
        s.mode = Mode::Inline;
        s.theme = ThemeKind::Light;
        if let Some(at) = s.edit.text.find("雾") {
            s.edit.set_caret(at);
        }
    }),
    ("inline-dark", |s| {
        s.mode = Mode::Inline;
        s.theme = ThemeKind::Dark;
    }),
    ("inline-extreme", |s| {
        s.mode = Mode::Inline;
        s.theme = ThemeKind::Extreme;
    }),
    ("inline-partial", |s| {
        s.mode = Mode::Inline;
        s.theme = ThemeKind::Partial;
    }),
    ("preview-light", |s| {
        s.mode = Mode::Preview;
        s.theme = ThemeKind::Light;
    }),
    ("preview-dark", |s| {
        s.mode = Mode::Preview;
        s.theme = ThemeKind::Dark;
    }),
    ("preview-extreme", |s| {
        s.mode = Mode::Preview;
        s.theme = ThemeKind::Extreme;
    }),
    ("preview-partial", |s| {
        s.mode = Mode::Preview;
        s.theme = ThemeKind::Partial;
    }),
    ("fallback-light", |s| {
        s.mode = Mode::Fallback;
        s.theme = ThemeKind::Light;
        s.active_block = Some(1);
        s.load_active_block();
    }),
    ("fallback-dark", |s| {
        s.mode = Mode::Fallback;
        s.theme = ThemeKind::Dark;
        s.active_block = Some(1);
        s.load_active_block();
    }),
    ("fallback-extreme", |s| {
        s.mode = Mode::Fallback;
        s.theme = ThemeKind::Extreme;
        s.active_block = Some(1);
        s.load_active_block();
    }),
    ("fallback-partial", |s| {
        s.mode = Mode::Fallback;
        s.theme = ThemeKind::Partial;
        s.active_block = Some(1);
        s.load_active_block();
    }),
];

pub fn app_spec() -> AppSpec<State> {
    let mut spec = AppSpec::new(
        "AMarkdown WYSIWYG Prototype",
        (390.0, 844.0),
        State::default,
        view,
    );
    spec.scenes = SCENES;
    spec.poll = Some(poll);
    spec.setup = Some(|s, waker| s.math.set_waker(waker));
    spec
}

pub fn app_with_state(state: State) -> rune::App<State> {
    rune::App::new(app_spec()).with_state(state)
}

fn main() {
    app_with_state(State::default()).run();
}
