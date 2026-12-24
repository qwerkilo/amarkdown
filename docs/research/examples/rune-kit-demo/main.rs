//! Compile-and-render probe for the AMarkdown kit APIs:
//! 书房 light/dark Kit, Markdown with a custom info-string fence renderer, TextArea document
//! editing, a FAB composed from `row()`, and a 248pt slash-command Popover anchored above it.
#![forbid(unsafe_code)]

use std::time::Duration;

use rune::color::hex;
use rune::{
    AppSpec, Cx, El, Icon, Key, KeyEvent, ScrollSpec, Shadow, TextStyle, TextEdit, Tx, col, icon,
    row, text,
};
use rune_kit::{
    FenceContext, Kit, Markdown, MarkdownStyle, MissingImage, Placement, Popover, Radius, TextArea,
    root,
};

static ICON_PENCIL: Icon = Icon {
    name: "am-pencil",
    view: 16.0,
    body: r#"<path d="M2.5 13.5l.6-3 8-8 2.4 2.4-8 8-3 .6Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static ICON_EYE: Icon = Icon {
    name: "am-eye",
    view: 16.0,
    body: r#"<path d="M1 8s2.5-4.5 7-4.5S15 8 15 8s-2.5 4.5-7 4.5S1 8 1 8Z" stroke="currentColor"/><circle cx="8" cy="8" r="2" stroke="currentColor"/>"#,
};
static ICON_SLASH: Icon = Icon {
    name: "am-slash",
    view: 16.0,
    body: r#"<path d="M10.5 2.5l-5 11" stroke="currentColor" stroke-linecap="round"/>"#,
};
static ICON_TABS: Icon = Icon {
    name: "am-tabs",
    view: 16.0,
    body: r#"<path d="M2.5 4.5h11v7h-11zM2.5 7h11" stroke="currentColor" stroke-linejoin="round"/>"#,
};

const DOC: &str = "# 山间小记\n\n清晨的雾还没散，石板路上只有我一个人。\n\n```tabs\n旅行|清单|花费\n\n## 旅行\n山海之间，走走停停。\n\n## 清单\n- 雨伞\n- 相机\n\n## 花费\n大约 320 元。\n```\n\n```rust\nfn main() {\n    println!(\"你好，书房\");\n}\n```\n";

fn c(s: &str) -> rune::Color {
    hex(s).expect("valid hex")
}

/// 书房 (study) palette: variant C light/dark tokens mapped onto `Kit`'s semantic palette.
fn study_kit(dark: bool) -> Kit {
    let mut k = Kit::neutral(dark);
    let (canvas, paper, ink, muted, border, accent, accent_bg, code_bg, hl) = if dark {
        ("#0c120f", "#111914", "#e9f1eb", "#93a49b", "#22312a", "#45c092", "#173329", "#0a100d", "#17362b")
    } else {
        ("#edf0eb", "#fbfcf9", "#14201b", "#69766f", "#dde4dc", "#0e6b4f", "#e1eee7", "#10231c", "#1c3d30")
    };
    k.dark = dark;
    k.c.page = c(canvas);
    k.c.bg_deep = c(canvas);
    k.c.layer_01 = c(paper);
    k.c.bg_base = c(paper);
    k.c.surface_raised = c(paper);
    k.c.layer_02 = c(accent_bg);
    k.c.layer_03 = c(hl);
    k.c.text_base = c(ink);
    k.c.text_strong = c(ink);
    k.c.text_muted = c(muted);
    k.c.border_base = c(border);
    k.c.border_muted = c(border);
    k.c.bg_accent = c(accent);
    k.c.text_accent = c(accent);
    k.c.icon_accent = c(accent);
    k.c.border_focus = c(accent);
    k.c.submit_fg = c(paper);
    k.c.submit_icon = c(paper);
    k.radius = Radius { xs: 6.0, sm: 10.0, md: 14.0, lg: 18.0, xl: 20.0 };
    // code block fill for MarkdownStyle::from_kit -> `.code_block(code_bg, border)` below
    let _ = code_bg;
    k
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Preview,
    Edit,
}

struct State {
    edit: TextEdit,
    mode: Mode,
    slash_open: bool,
    dirty: bool,
    saved: String,
    status: &'static str,
}

impl Default for State {
    fn default() -> Self {
        Self {
            edit: TextEdit::new(DOC),
            mode: Mode::Preview,
            slash_open: false,
            dirty: false,
            saved: DOC.to_owned(),
            status: "已保存",
        }
    }
}

impl State {
    fn toggle(&mut self) {
        self.mode = match self.mode {
            Mode::Preview => Mode::Edit,
            Mode::Edit => Mode::Preview,
        };
        self.slash_open = false;
    }

    /// Slash-command insertion: insert a block at the caret (replacing any selection).
    fn insert_block(&mut self, block: &str) {
        self.edit.insert(block);
        self.mode = Mode::Edit;
        self.slash_open = false;
        self.dirty = true;
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = study_kit(cx.system_dark());
    let code_bg = if k.dark { c("#0a100d") } else { c("#10231c") };
    let md_style = MarkdownStyle::from_kit(&k)
        .code_block(code_bg, k.c.border_muted)
        .code_block_radius(14.0)
        .body_font(TextStyle::new(15.0, 400.0).lh(26.7))
        .heading_font(1, TextStyle::new(30.0, 800.0).lh(38.0))
        .heading_margin(1, 4.0, 10.0)
        .link(k.c.text_accent);

    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let mut layer: Vec<El> = Vec::new();

    let mut body = col()
        .w_full()
        .h_full()
        .fill(k.c.page)
        .pt(top + 12.0)
        .pr(right + 16.0)
        .pb(bottom + 16.0)
        .pl(left + 16.0)
        .gap(10.0);

    // Header: big title + autosave state text.
    let header = col()
        .w_full()
        .gap(4.0)
        .child(text("山间小记").font(TextStyle::new(30.0, 800.0).lh(38.0)).color(k.c.text_base))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(text("旅行").font(TextStyle::new(12.0, 600.0).lh(16.0)).color(k.c.text_accent).px(10.0).py(3.0).radius(999.0).fill(k.c.layer_02))
                .child(text("1.2 KB").font(TextStyle::new(12.0, 400.0).lh(16.0)).color(k.c.text_muted))
                .child(text(s.status).font(TextStyle::new(12.0, 400.0).lh(16.0)).color(k.c.text_muted)),
        );

    let content = match s.mode {
        Mode::Preview => {
            // A custom fence renderer is a plain Fn(&str, &FenceContext) -> Option<El>; it cannot
            // borrow app state, so capture the colours it needs from the Kit right here.
            let (tab_on_ink, tab_off_ink, tab_on_fill, tab_off_fill) =
                (k.c.submit_fg, k.c.text_accent, k.c.bg_accent, k.c.layer_02);
            let body_font = TextStyle::new(15.0, 400.0).lh(26.7);
            let tab_font = TextStyle::new(13.0, 600.0).lh(18.0);
            let doc = Markdown::new(DOC)
                .style(md_style)
                .selectable(true)
                .missing_image(MissingImage::AltText)
                // CRITICAL: custom info-string fence (```tabs) is a first-class hook.
                .fence_renderer("tabs", move |src: &str, ctx: &FenceContext<'_>| {
                    let mut lines = src.lines();
                    let labels: Vec<&str> = lines
                        .next()
                        .unwrap_or("")
                        .split('|')
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .collect();
                    if labels.is_empty() {
                        return None;
                    }
                    let _ = (ctx.index, ctx.available_width, ctx.open, ctx.streaming);
                    let tabs = row().key("study-tabs").w_full().gap(8.0).children(
                        labels.iter().enumerate().map(|(i, label)| {
                            let on = i == 0;
                            text((*label).to_owned())
                                .key(format!("tab-{i}"))
                                .font(tab_font)
                                .color(if on { tab_on_ink } else { tab_off_ink })
                                .px(14.0)
                                .py(6.0)
                                .radius(999.0)
                                .fill(if on { tab_on_fill } else { tab_off_fill })
                        }),
                    );
                    let body = lines.collect::<Vec<_>>().join("\n");
                    Some(
                        col()
                            .key("study-tabs-block")
                            .w_full()
                            .gap(10.0)
                            .child(tabs)
                            .child(text(body).font(body_font).color(ctx.ink).wrap()),
                    )
                })
                .build(&k);
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(col().w_full().fill(k.c.bg_base).radius(18.0).border(1.0, k.c.border_base).padding(16.0).child(doc))
        }
        Mode::Edit => col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .fill(k.c.bg_base)
            .radius(18.0)
            .border(1.0, k.c.border_base)
            .padding(8.0)
            .child(
                TextArea::new(&s.edit)
                    .label("Markdown 源码")
                    .rows(14)
                    .width(None)
                    .auto_grow(12, 20_000)
                    .return_inserts_newline(true)
                    .scroll_bar(true)
                    .on_edit(|s: &mut State| &mut s.edit)
                    .on_change(|s: &mut State, tx: &mut Tx| {
                        s.dirty = true;
                        s.status = "保存中…";
                        tx.wake_after(Duration::from_millis(600));
                    })
                    .on_key_preview(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
                        if ev.key == Key::Escape && s.slash_open {
                            s.slash_open = false;
                            return true;
                        }
                        false
                    })
                    .build(&k),
            ),
    };

    // Slash button + 56pt FAB composed from El, pinned bottom-right inside the window.
    let fab_fill = k.c.bg_accent;
    let fab_ink = k.c.submit_fg;
    let (fab_icon, fab_label) = match s.mode {
        Mode::Preview => (&ICON_PENCIL, "编辑"),
        Mode::Edit => (&ICON_EYE, "预览"),
    };
    let fab = row()
        .key("fab")
        .role("button")
        .label(fab_label)
        .focusable(true)
        .press_on_return()
        .h(56.0)
        .px(20.0)
        .gap(8.0)
        .items_center()
        .radius(28.0)
        .fill(fab_fill)
        .box_shadow(Shadow { y: 4.0, blur: 14.0, color: rune::Color::BLACK.alpha(0.28), ..Shadow::default() })
        .child(icon(fab_icon, 18.0).color(fab_ink))
        .child(text(fab_label).font(TextStyle::new(15.0, 600.0).lh(20.0)).color(fab_ink))
        .on_press(|s: &mut State| s.toggle());

    let slash_btn = row()
        .key("slash-btn")
        .role("button")
        .label("插入块")
        .focusable(true)
        .press_on_return()
        .size(44.0, 44.0)
        .center()
        .radius(22.0)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_base)
        .box_shadow(Shadow { y: 2.0, blur: 8.0, color: rune::Color::BLACK.alpha(0.18), ..Shadow::default() })
        .child(icon(&ICON_SLASH, 18.0).color(k.c.text_accent))
        .on_press(|s: &mut State| s.slash_open = !s.slash_open);

    let slash_trigger = Popover::new("slash")
        .trigger(slash_btn)
        .open(s.slash_open)
        .placement(Placement::TopEnd)
        .gutter(12.0)
        .width(248.0)
        .padding(8.0)
        .on_close(|s: &mut State| s.slash_open = false)
        .child(slash_item(&k, "tabs", "内容标签", "```tabs", &ICON_TABS, |s| {
            s.insert_block("```tabs\n标签一|标签二\n\n内容\n```\n")
        }))
        .child(slash_item(&k, "fold", "折叠块", "```fold", &ICON_TABS, |s| {
            s.insert_block("```fold 标题\n隐藏的内容\n```\n")
        }))
        .child(slash_item(&k, "rust", "增强代码块", "```rust", &ICON_PENCIL, |s| {
            s.insert_block("```rust title=demo.rs\nfn main() {}\n```\n")
        }))
        .child(slash_item(&k, "image", "插入图片", "```image", &ICON_EYE, |s| {
            s.insert_block("![alt](data:image/jpeg;base64,)")
        }))
        .build(&k, &mut layer);

    let corner = row()
        .key("corner")
        .pin(None, None, Some(right + 16.0), Some(bottom + 16.0))
        .gap(12.0)
        .items_center()
        .child(slash_trigger)
        .child(fab);

    // The page fills the window; FAB row is out-of-flow; overlays mount via root().
    body = body
        .child(header)
        .child(content)
        .child(corner)
        .child(if s.mode == Mode::Edit {
            text("/ 打开斜杠命令").font(TextStyle::new(12.0, 400.0).lh(16.0)).color(k.c.text_muted)
        } else {
            row().h(0.0)
        });

    let _ = (&k, &mut layer);
    root(body, layer)
}

fn slash_item(
    k: &Kit,
    key: &str,
    name: &str,
    syntax: &str,
    glyph: &'static Icon,
    f: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(format!("slash-{key}"))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .press_on_return()
        .w_full()
        .padding(8.0)
        .gap(10.0)
        .items_center()
        .radius(k.radius.sm)
        .child(
            row()
                .size(32.0, 32.0)
                .center()
                .radius(k.radius.sm)
                .fill(k.c.layer_02)
                .child(icon(glyph, 16.0).color(k.c.text_accent)),
        )
        .child(text(name.to_owned()).font(k.ty.body_medium).color(k.c.text_base).grow(1.0))
        .child(text(syntax.to_owned()).font(k.ty.mono).color(k.c.text_muted))
        .on_press(f)
}

/// Autosave debounce: `on_change` calls `tx.wake_after(600ms)`; `poll` commits once quiet.
fn poll(s: &mut State, _t: f64, _tx: &mut Tx) -> bool {
    // Real app: compare `s.edit.text` with the last flushed snapshot and write via SAF bridge
    // once the 600 ms deadline has passed; here only clears the dirty flag for the probe.
    if s.dirty {
        s.dirty = false;
        s.status = "已保存";
        return true;
    }
    false
}

fn main() {
    rune::run(AppSpec::<State> {
        poll: Some(poll),
        ..AppSpec::new("AMarkdown", (360.0, 800.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn renders_both_schemes_fab_and_slash_popover() {
        for dark in [false, true] {
            let env = Env { system_dark: dark, scale: 2.0 };
            let mut rt = Runtime::new(State::default(), view, (360.0, 800.0), env);
            rt.frame(0.0);
            assert!(rt.find("fab").is_some(), "fab mounted");
            assert!(rt.find("slash-btn").is_some(), "slash button mounted");
            assert!(rt.find("slash-content").is_none(), "popover closed initially");

            // Tap the FAB: Preview -> Edit.
            let (fx, fy) = rt.find("fab").unwrap();
            rt.pointer_down(fx, fy);
            rt.pointer_up(fx, fy);
            for _ in 0..4 { rt.frame(1.0 / 60.0); }
            assert!(matches!(rt.state.mode, Mode::Edit), "FAB toggled to edit");

            // Tap the / button: opens the 248pt anchored popover.
            let (sx, sy) = rt.find("slash-btn").unwrap();
            rt.pointer_down(sx, sy);
            rt.pointer_up(sx, sy);
            for _ in 0..4 { rt.frame(1.0 / 60.0); }
            assert!(rt.state.slash_open, "slash popover state open");
            assert!(rt.find("slash-content").is_some(), "popover panel mounted");
            assert!(rt.find("slash-tabs").is_some(), "first slash item mounted");
        }
    }
}
