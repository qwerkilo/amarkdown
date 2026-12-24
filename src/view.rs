//! Top-level view dispatch and the document preview screen: 书房 top bar (back / more) over a
//! scrollable paper card that shows Rune kit's built-in Markdown rendering of the document
//! source.

use rune::{Cx, El, Icon, Orientation, ScrollSpec, TextStyle, Tx, col, icon, row, text};
use rune_kit::{Kit, Markdown, MarkdownStyle, MissingImage, root};

use crate::app::{Screen, State};
use crate::blocks::{Block, BlockKind, FoldBlock, TabsBlock};
use crate::library;
use crate::strings;
use crate::theme::{self, StudyPalette};

/// 1.8px line icon: back chevron.
pub static ICON_BACK: Icon = Icon {
    name: "am-back",
    view: 24.0,
    body: r#"<path d="M14.5 5.5 8 12l6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: more (three dots).
pub static ICON_MORE: Icon = Icon {
    name: "am-more",
    view: 24.0,
    body: r#"<circle cx="5" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="19" cy="12" r="1.6" fill="currentColor"/>"#,
};

/// 1.8px line icon: chevron pointing right (collapsed fold block).
pub static ICON_CHEVRON_RIGHT: Icon = Icon {
    name: "am-chevron-right",
    view: 24.0,
    body: r#"<path d="M9 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: chevron pointing down (expanded fold block).
pub static ICON_CHEVRON_DOWN: Icon = Icon {
    name: "am-chevron-down",
    view: 24.0,
    body: r#"<path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    match (s.screen, s.doc.as_ref()) {
        (Screen::Preview, Some(_)) => preview(s, cx),
        _ => library::view(s, cx),
    }
}

fn preview(s: &State, cx: &mut Cx<State>) -> El {
    // Ticket 01 pins the selected light 书房 look; system dark mode is wired in the theme ticket.
    let dark = false;
    let k = theme::study_kit(dark);
    let p = StudyPalette::for_theme(dark);
    let md_style = theme::markdown_style(&k, dark);

    let [top, right, bottom, left] = cx.safe_area();

    let doc = render_blocks(s, &k, p, &md_style);

    let topbar = row()
        .key("topbar")
        .role("navigation")
        .label(strings::DOC_NAV)
        .w_full()
        .items_center()
        .justify_between()
        .px(14.0)
        .pt(12.0)
        .child(
            round_button(p, "nav-back", strings::BACK, &ICON_BACK, 20.0).on_press(
                |s: &mut State, tx: &mut Tx| {
                    s.back_to_library();
                    tx.scroll_to_instant_f64("library-scroll", 0.0, s.library_scroll as f64);
                },
            ),
        )
        .child(round_button(p, "nav-more", strings::MORE, &ICON_MORE, 18.0));

    let card = col()
        .key("preview-card")
        .w_full()
        .fill(p.paper)
        .radius(18.0)
        .border(1.0, p.border)
        .padding(18.0)
        .child(doc);

    let content = col()
        .key("preview-scroll")
        .role("main")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(20.0)
        .pt(8.0)
        .pb(32.0)
        .child(card);

    let body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .child(topbar)
        .child(content);

    let layer: Vec<El> = Vec::new();
    root(body, layer)
}

/// Renders the document through the block pipeline. Standard Markdown chunks keep using Rune
/// kit's built-in `Markdown` component; recognised custom fences become isolated Rune elements.
fn render_blocks(s: &State, k: &Kit, p: StudyPalette, md_style: &MarkdownStyle) -> El {
    let blocks = crate::blocks::parse(s.source());
    if let [
        Block {
            kind: BlockKind::Markdown(text),
        },
    ] = blocks.as_slice()
    {
        return markdown_chunk(text, s, k, md_style, "preview-markdown");
    }
    col()
        .key("preview-document")
        .w_full()
        .children(
            blocks
                .iter()
                .enumerate()
                .map(|(index, block)| match &block.kind {
                    BlockKind::Markdown(text) => {
                        markdown_chunk(text, s, k, md_style, format!("preview-markdown-{index}"))
                    }
                    BlockKind::Tabs { id, tabs } => tabs_block(s, k, p, md_style, *id, tabs),
                    BlockKind::Fold { id, fold } => fold_block(s, k, p, md_style, *id, fold),
                }),
        )
}

/// One standard Markdown chunk rendered by the built-in component with selectable text,
/// embedded data-URL images and the missing-image fallback.
fn markdown_chunk(
    text: &str,
    s: &State,
    k: &Kit,
    md_style: &MarkdownStyle,
    key: impl Into<String>,
) -> El {
    let images = s.images.clone();
    Markdown::new(text.to_owned())
        .key(key)
        .style(md_style.clone())
        .selectable(true)
        .missing_image(MissingImage::AltText)
        .images(move |src: &str| images.get(src))
        .build(k)
}

/// A `tabs` block in 书房 style: horizontal pill strip over a white bordered panel that holds
/// the selected section rendered as standard Markdown. Selection is per-block UI state in
/// `State`; tapping a pill never mutates the document source.
fn tabs_block(
    s: &State,
    k: &Kit,
    p: StudyPalette,
    md_style: &MarkdownStyle,
    id: usize,
    tabs: &TabsBlock,
) -> El {
    let selected = s.active_tab(id).min(tabs.sections.len().saturating_sub(1));
    let strip = row()
        .key(format!("tabs-tablist-{id}"))
        .role("tablist")
        .label(strings::TABLIST)
        .orientation(Orientation::Horizontal)
        .w_full()
        .gap(8.0)
        .items_center()
        .scroll_x()
        .children(tabs.sections.iter().enumerate().map(|(index, section)| {
            let active = index == selected;
            row()
                .key(format!("tabs-tab-{id}-{index}"))
                .role("tab")
                .label(section.title.clone())
                .focusable(true)
                .press_on_return()
                .focus_selected(active)
                .radius(999.0)
                .px(15.0)
                .py(8.0)
                .fill(if active { p.accent } else { p.accent_surface })
                .child(
                    text(section.title.clone())
                        .font(TextStyle::new(12.5, 700.0).lh(18.0))
                        .color(if active { p.on_accent } else { p.accent }),
                )
                .on_press(move |s: &mut State| s.select_tab(id, index))
        }));
    let body = tabs
        .sections
        .get(selected)
        .map(|section| markdown_chunk(&section.body, s, k, md_style, format!("tabs-body-{id}")))
        .unwrap_or_else(|| col().key(format!("tabs-body-{id}")));
    let panel = col()
        .key(format!("tabs-panel-{id}"))
        .role("tabpanel")
        .label(strings::TAB_PANEL)
        .w_full()
        .fill(p.paper)
        .border(1.0, p.border)
        .radius(16.0)
        .px(16.0)
        .py(12.0)
        .child(body);
    col()
        .key(format!("tabs-block-{id}"))
        .w_full()
        .pt(4.0)
        .pb(16.0)
        .gap(10.0)
        .child(strip)
        .child(panel)
}

/// Maximum number of Unicode scalar values kept in a collapsed fold summary before appending
/// `…`. The Rune text element is also single-line `.truncate()`d, so narrower layouts ellipsize
/// even earlier; this deterministic cap keeps the summary text itself bounded and testable.
const FOLD_SUMMARY_MAX_CHARS: usize = 24;

/// Collapsed fold summary: the first body line, cut to [`FOLD_SUMMARY_MAX_CHARS`] and suffixed
/// with `…` when overlong.
fn fold_summary_text(summary: &str) -> String {
    if summary.chars().count() <= FOLD_SUMMARY_MAX_CHARS {
        return summary.to_owned();
    }
    let mut cut: String = summary.chars().take(FOLD_SUMMARY_MAX_CHARS).collect();
    let trimmed = cut.trim_end().len();
    cut.truncate(trimmed);
    cut.push('…');
    cut
}

/// A `fold` block in 书房 style: white paper rounded card with a hairline border, an accent icon
/// square with a state chevron and a single-line summary row (button role, `expanded` state).
/// Tapping the row toggles this block's UI state only; expanded bodies show the full fence body
/// (including its first line) rendered as standard Markdown via the shared chunk renderer.
fn fold_block(
    s: &State,
    k: &Kit,
    p: StudyPalette,
    md_style: &MarkdownStyle,
    id: usize,
    fold: &FoldBlock,
) -> El {
    let open = s.fold_expanded(id);
    let summary = fold_summary_text(&fold.summary);
    let toggle = row()
        .key(format!("fold-toggle-{id}"))
        .role("button")
        .label(fold.summary.clone())
        .help(strings::FOLD_TOGGLE_HELP)
        .expanded(open)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(14.0)
        .py(12.0)
        .child(
            row()
                .key(format!("fold-icon-{id}"))
                .size(28.0, 28.0)
                .center()
                .radius(8.0)
                .fill(p.accent_surface)
                .child(
                    icon(
                        if open {
                            &ICON_CHEVRON_DOWN
                        } else {
                            &ICON_CHEVRON_RIGHT
                        },
                        16.0,
                    )
                    .key(if open {
                        format!("fold-chevron-down-{id}")
                    } else {
                        format!("fold-chevron-right-{id}")
                    })
                    .color(p.accent),
                ),
        )
        .child(
            text(summary)
                .key(format!("fold-summary-{id}"))
                .font(TextStyle::new(13.5, if open { 600.0 } else { 500.0 }).lh(20.0))
                .color(p.ink)
                .grow(1.0)
                .min_w(0.0)
                .nowrap()
                .truncate(),
        )
        .on_press(move |s: &mut State| s.toggle_fold(id));
    let mut card = col()
        .key(format!("fold-block-{id}"))
        .w_full()
        .fill(p.paper)
        .border(1.0, p.border)
        .radius(16.0)
        .child(toggle);
    if open {
        card = card.child(
            col()
                .key(format!("fold-body-{id}"))
                .role("region")
                .label(strings::FOLD)
                .w_full()
                .px(14.0)
                .pb(13.0)
                .pl(52.0)
                .child(markdown_chunk(
                    &fold.body,
                    s,
                    k,
                    md_style,
                    format!("fold-markdown-{id}"),
                )),
        );
    }
    col()
        .key(format!("fold-wrapper-{id}"))
        .w_full()
        .pt(4.0)
        .pb(14.0)
        .child(card)
}

/// A 38pt round paper button with a 1px hairline border, as in the 书房 prototype. Inert controls
/// still carry their accessible role, name and keyboard activation.
pub(crate) fn round_button(
    p: StudyPalette,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    size: f32,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(38.0, 38.0)
        .center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(icon(glyph, size).color(p.ink))
}
