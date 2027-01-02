//! Top-level view dispatch and the document preview screen: 书房 top bar (back / 阅读 / 大纲) over
//! a scrollable paper card that shows Rune kit's built-in Markdown rendering of the document
//! source, plus chrome-free reading mode and its floating 退出阅读 button.

use std::rc::Rc;

use rune::{
    Color, Cx, El, GrowthSpec, Icon, KeyEvent, Orientation, ScrollSpec, Shadow, Span, TextStyle,
    Tx, col, icon, rich, row, text,
};
use rune_kit::syntax::Highlighter;
use rune_kit::{Markdown, MissingImage, TextArea};

use crate::app::{Screen, State};
use crate::blocks::{Block, BlockKind, CodeBlock, FoldBlock, TabsBlock};
use crate::frame::{
    FAB_HEIGHT, FLOATING_BOTTOM_GAP, FLOATING_MARGIN_X, FORMAT_BAR_HEIGHT, NOTICE_LEFT_GAP,
    ROUND_BUTTON_SIZE, ScreenFrame, TOPBAR_PT, TOPBAR_PX,
};
use crate::instant::{self, EditableBlock, InstantBlockKind};
use crate::library;
use crate::root::FolderState;
use crate::session::SaveStatus;
use crate::sheet::{SheetHeight, StudySheet};
use crate::strings;
use crate::theme::StudyTheme;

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

/// 1.8px line icon: document outline (bulleted list).
pub static ICON_OUTLINE: Icon = Icon {
    name: "am-outline",
    view: 24.0,
    body: r#"<circle cx="5" cy="7" r="1.3" fill="currentColor"/><circle cx="5" cy="12" r="1.3" fill="currentColor"/><circle cx="5" cy="17" r="1.3" fill="currentColor"/><path d="M9.5 7h9M9.5 12h9M9.5 17h9" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: magnifier (find).
pub static ICON_SEARCH: Icon = Icon {
    name: "am-search",
    view: 24.0,
    body: r#"<circle cx="10.5" cy="10.5" r="5.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M15 15l4.5 4.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: close (X).
pub static ICON_CLOSE: Icon = Icon {
    name: "am-close",
    view: 24.0,
    body: r#"<path d="M6.5 6.5l11 11M17.5 6.5l-11 11" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: chevron pointing left (find previous).
pub static ICON_CHEVRON_LEFT: Icon = Icon {
    name: "am-chevron-left",
    view: 24.0,
    body: r#"<path d="M15 6l-6 6 6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: chevron pointing right (collapsed fold block / find next).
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

/// 1.8px line icon: code brackets with a slash (the preview top bar's 「源码」 button).
pub static ICON_SOURCE: Icon = Icon {
    name: "am-source",
    view: 24.0,
    body: r#"<path d="M8.5 7.5 4 12l4.5 4.5M15.5 7.5 20 12l-4.5 4.5M13.5 5.5l-3 13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: pencil (the preview screen's 「编辑」 FAB).
pub static ICON_PENCIL: Icon = Icon {
    name: "am-pencil",
    view: 24.0,
    body: r#"<path d="M4 20l1-4.5L16.5 4a2.1 2.1 0 0 1 3 3L8 18.5 4 20Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M14.5 6 18 9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: eye (the edit screen's 「预览」 FAB).
pub static ICON_EYE: Icon = Icon {
    name: "am-eye",
    view: 24.0,
    body: r#"<path d="M2.5 12s3.5-6 9.5-6 9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="2.6" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

/// 1.8px line icon: open book (the preview top bar's 「阅读」 button).
pub static ICON_READ: Icon = Icon {
    name: "am-read",
    view: 24.0,
    body: r#"<path d="M12 6.5C10 5 7 4.8 4 5.5v12c3-.7 6-.5 8 1 2-1.5 5-1.7 8-1v-12c-3-.7-6-.5-8 1Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M12 6.5v12" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

/// 1.8px line icon: settings gear (the library header's round 「设置」 button).
pub static ICON_SETTINGS: Icon = Icon {
    name: "am-settings",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="3.1" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2.8v2.3M12 18.9v2.3M2.8 12h2.3M18.9 12h2.3M5.5 5.5l1.6 1.6M16.9 16.9l1.6 1.6M18.5 5.5l-1.6 1.6M7.1 16.9l-1.6 1.6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: sun (the preview/edit top bar's round 「主题」 button).
pub static ICON_THEME: Icon = Icon {
    name: "am-theme",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2.4v2.3M12 19.3v2.3M2.4 12h2.3M19.3 12h2.3M5.2 5.2l1.6 1.6M17.2 17.2l1.6 1.6M18.8 5.2l-1.6 1.6M6.8 17.2l-1.6 1.6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

/// 1.8px line icon: check mark (manual 「保存」 action).
pub static ICON_SAVE: Icon = Icon {
    name: "am-save",
    view: 24.0,
    body: r#"<path d="M5 12.5 9.5 17 19 7.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: share nodes (the preview/edit top bar's round 「分享」 button).
pub static ICON_SHARE: Icon = Icon {
    name: "am-share",
    view: 24.0,
    body: r#"<circle cx="6" cy="12" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="17" cy="6" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="17" cy="18" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M8 11l7-4M8 13l7 4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let theme = StudyTheme::resolve(&s.settings, cx.system_dark());
    if s.library.folder_state() != FolderState::Ready && !s.has_external_document() {
        return library::folder_gate(s, cx, &theme);
    }
    match (s.surface.screen(), s.session.doc()) {
        (Screen::Preview, Some(_)) => preview(s, cx, &theme),
        (Screen::Edit, Some(_)) => crate::editor::edit(s, cx, &theme),
        _ => library::view(s, cx, &theme),
    }
}

fn preview(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let frame = ScreenFrame::read(cx);
    let [top, right, _, left] = frame.safe_area;
    let bottom_inset = frame.bottom_inset;
    let reading = s.surface.is_reading();

    let doc = render_preview_document(s, theme, &frame, reading);

    // Pinned after the scrolling content in the retained tree: Rune's retained/memo pass stays
    // stable when focus leaves custom blocks for the Source editor with up to seven top-bar
    // controls, while explicit tab_index values keep Tab/Shift+Tab in visual order.
    let topbar = row()
        .key("topbar")
        .role("navigation")
        .label(strings::DOC_NAV)
        .pin(Some(left), Some(top), Some(right), None)
        .items_center()
        .justify_between()
        .px(TOPBAR_PX)
        .pt(TOPBAR_PT)
        .child(
            round_button(theme, "nav-back", strings::BACK, &ICON_BACK, 20.0)
                .tab_index(1)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.back_to_library(tx);
                    tx.scroll_to_instant_f64("library-scroll", 0.0, s.library.scroll() as f64);
                }),
        )
        .child(
            row()
                .key("nav-actions")
                .items_center()
                .gap(6.0)
                .child(
                    round_button(theme, "nav-source", strings::SOURCE, &ICON_SOURCE, 18.0)
                        .tab_index(2)
                        .on_press(|s: &mut State, tx: &mut Tx| {
                            s.enter_edit(tx);
                            tx.focus_when_shown("source-editor", false);
                        }),
                )
                .child(
                    round_button(theme, "nav-reading", strings::READING, &ICON_READ, 18.0)
                        .tab_index(3)
                        .on_press(|s: &mut State, tx: &mut Tx| s.enter_reading(tx)),
                )
                .child(
                    round_button(theme, "preview-find", strings::FIND, &ICON_SEARCH, 18.0)
                        .tab_index(4)
                        .on_press(|s: &mut State, tx: &mut Tx| s.open_find(tx)),
                )
                .child(
                    round_button(theme, "nav-outline", strings::OUTLINE, &ICON_OUTLINE, 18.0)
                        .tab_index(5)
                        .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_outline()),
                )
                .child(
                    round_button(theme, "preview-theme", strings::THEME, &ICON_THEME, 18.0)
                        .tab_index(6)
                        .help(strings::SETTINGS_THEME_HELP)
                        .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_theme_selector()),
                )
                .child(
                    round_button(theme, "preview-share", strings::SHARE, &ICON_SHARE, 18.0)
                        .tab_index(7)
                        .help(strings::SHARE_HELP)
                        .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_share_sheet()),
                ),
        );

    let card_width = (frame.available_width() - 2.0 * 20.0).max(1.0);
    let motion_plan = crate::theme_motion::plan(
        theme.featured_motion,
        &s.settings.theme_motion,
        crate::theme_motion::MotionContext {
            rendered_surface: true,
            system_reduced_motion: cx.system_reduced_motion(),
            large_document: s.index.theme_motion_large_document(),
            typing_paused: s.index.theme_motion_typing_paused(),
            focused: s.index.theme_motion_focused(),
            visible: s.index.theme_motion_visible(),
        },
    );
    let decor =
        crate::theme_motion::preview_decor(theme, motion_plan, card_width, &s.theme_motion_assets);
    let mut card = col()
        .key("preview-card")
        .w_full()
        .min_w(0.0)
        .fill(p.paper)
        .radius(18.0)
        .border(1.0, p.border)
        .padding(18.0);
    if let Some(decor) = decor {
        card = card.child(decor);
    }
    let card = card.child(doc);

    let meta_row = preview_meta_row(s, theme);
    let content = preview_content(s, theme, reading, meta_row, card);

    let floating = preview_floating(theme, bottom_inset, reading);
    let mut palette_layers: Vec<El> = Vec::new();
    let preview_actions =
        preview_actions(s, theme, &frame, reading, bottom_inset, &mut palette_layers);

    let mut body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left);
    if !reading {
        body = body.child(
            col()
                .key("topbar-spacer")
                .w_full()
                .h(TOPBAR_PT + ROUND_BUTTON_SIZE),
        );
        if s.index.find_panel_open() {
            body = body.child(
                col()
                    .key("preview-find-slot")
                    .w_full()
                    .px(20.0)
                    .pb(8.0)
                    .child(crate::editor::find_panel(s, theme)),
            );
        }
    }
    body = body.child(content);
    if !reading {
        body = body.child(topbar);
    }
    if let Some(actions) = preview_actions {
        body = body.child(actions);
    }
    if let Some(floating) = floating {
        body = body.child(floating);
    }
    if let Some(notice) = preview_notice(s, theme, &frame, reading) {
        body = body.child(notice);
    }

    crate::sheet::app_root(s, theme, cx, body, |layer, cx| {
        layer.extend(palette_layers);
        outline_sheet(s, theme, cx, layer);
        share_sheet(s, theme, cx, layer);
        crate::library::theme_overlays(s, theme, cx, layer);
    })
}

fn preview_content(s: &State, theme: &StudyTheme, reading: bool, meta_row: El, card: El) -> El {
    let mut content = col()
        .key("preview-scroll")
        .role("main")
        .label(strings::PREVIEW_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(20.0)
        .pt(8.0)
        .pb(24.0);
    if !reading {
        content = content.child(meta_row);
        if let Some(banner) = crate::editor::image_error_banner(s, theme) {
            content = content.child(col().w_full().pb(8.0).child(banner));
        }
    }
    content.child(card)
}

fn preview_actions(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    reading: bool,
    bottom_inset: f32,
    palette_layers: &mut Vec<El>,
) -> Option<El> {
    if reading || s.instant.active().is_none() {
        return None;
    }
    let slash = crate::editor::slash_trigger(s, theme, frame, None, palette_layers);
    Some(
        row()
            .key("preview-actions")
            .pin(
                None,
                None,
                Some(FLOATING_MARGIN_X),
                Some(bottom_inset + FLOATING_BOTTOM_GAP),
            )
            .child(slash),
    )
}

fn preview_notice(s: &State, theme: &StudyTheme, frame: &ScreenFrame, reading: bool) -> Option<El> {
    if reading {
        return None;
    }
    document_notice(s, theme, frame)
}

fn preview_meta_row(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let (category, sub_info) = match s.session.doc() {
        Some(doc) => (
            library::folder_group(&doc.rel_path),
            strings::preview_meta(
                &doc.rel_path,
                doc.source.len(),
                s.index.document_stats().words,
            ),
        ),
        None => (strings::ROOT_GROUP.to_owned(), String::new()),
    };
    row()
        .key("preview-meta")
        .w_full()
        .items_center()
        .gap(8.0)
        .pb(8.0)
        .child(
            row()
                .key("preview-category-pill")
                .radius(999.0)
                .fill(p.accent_surface)
                .px(10.0)
                .py(4.0)
                .child(
                    text(category)
                        .key("preview-category-text")
                        .font(TextStyle::new(11.5, 600.0).lh(16.0))
                        .color(p.accent),
                ),
        )
        .child(
            text(sub_info)
                .key("preview-meta-info")
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(11.0, 400.0).lh(15.0))
                .color(p.muted)
                .truncate(),
        )
        .child(
            save_action_button(theme, "preview-save", strings::SAVE).on_press(
                |s: &mut State, tx: &mut Tx| {
                    s.save_document(tx);
                },
            ),
        )
        .child(save_status(s, theme))
}

fn preview_floating(theme: &StudyTheme, bottom_inset: f32, reading: bool) -> Option<El> {
    if !reading {
        return None;
    }
    Some(
        row()
            .key("reading-exit-slot")
            .pin(
                None,
                None,
                Some(FLOATING_MARGIN_X),
                Some(bottom_inset + FLOATING_BOTTOM_GAP),
            )
            .child(
                fab_button(theme, "reading-exit", strings::READING_EXIT, &ICON_CLOSE)
                    .on_press(|s: &mut State, _tx: &mut Tx| s.surface.exit_reading()),
            ),
    )
}

/// The 书房 primary FAB: accent pill with a line icon and text, pinned bottom-right above the
/// safe area / keyboard inset, with an elevation shadow.
pub(crate) fn fab_button(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .h(FAB_HEIGHT)
        .px(20.0)
        .gap(8.0)
        .items_center()
        .radius(999.0)
        .fill(p.accent)
        .box_shadow(Shadow {
            x: 0.0,
            y: 6.0,
            blur: 18.0,
            spread: 0.0,
            color: Color::BLACK.alpha(0.22),
            inset: false,
        })
        .child(icon(glyph, 18.0).color(p.on_accent))
        .child(
            text(label)
                .font(TextStyle::new(14.0, 700.0).lh(20.0))
                .color(p.on_accent),
        )
}

/// Autosave status line (dot + status copy, plus a 「重试」 action after a failed write).
pub(crate) fn save_status(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let status = s.session.status();
    let label = status.label();
    let dot_color = match status {
        SaveStatus::Saved => p.accent,
        SaveStatus::Saving => p.muted,
        SaveStatus::Failed => p.ink,
        SaveStatus::Unsaved => p.accent,
    };
    let mut widget = row()
        .key("save-status")
        .role("status")
        .label(label)
        .items_center()
        .gap(5.0)
        .child(
            row()
                .key("save-dot")
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(dot_color),
        )
        .child(
            text(label)
                .key("save-status-text")
                .font(TextStyle::new(11.0, 500.0).lh(15.0))
                .color(p.muted),
        );
    if status == SaveStatus::Failed && s.session.is_dirty() {
        widget = widget.child(
            row()
                .key("save-retry")
                .role("button")
                .label(strings::RETRY_SAVE)
                .focusable(true)
                .press_on_return()
                .px(8.0)
                .py(3.0)
                .radius(999.0)
                .fill(p.accent_surface)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    if let Some(due) = s.session.retry(tx.clock()) {
                        tx.wake_at(due);
                    }
                })
                .child(
                    text(strings::RETRY)
                        .font(TextStyle::new(11.0, 700.0).lh(15.0))
                        .color(p.accent),
                ),
        );
    }
    widget
}

/// Renders the document for reading mode through the whole-chunk block pipeline unchanged:
/// standard Markdown chunks stay selectable and no editing wrappers or inline editors appear.
fn render_reading_blocks(s: &State, theme: &StudyTheme) -> El {
    let blocks = s.index.blocks();
    if let [
        Block {
            kind: BlockKind::Markdown { start, text },
            ..
        },
    ] = blocks
    {
        return markdown_chunk(text, s, theme, "preview-markdown", Some(*start));
    }
    let mut children = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate() {
        children.push(render_block_view_item(s, theme, block, index, false));
    }
    col().key("preview-document").w_full().children(children)
}

fn render_block_view_item(
    s: &State,
    theme: &StudyTheme,
    block: &Block,
    index: usize,
    allow_source_entry: bool,
) -> El {
    let source = allow_source_entry.then(|| block.range.clone());
    match &block.kind {
        BlockKind::Markdown { start, text } => markdown_chunk(
            text,
            s,
            theme,
            format!("preview-markdown-{index}"),
            Some(*start),
        ),
        BlockKind::Toc => toc_block(s, theme, index, false),
        BlockKind::Tabs { id, tabs } => tabs_block(s, theme, *id, tabs, source),
        BlockKind::Fold { id, fold } => fold_block(s, theme, *id, fold, source),
        BlockKind::Code { id, code } => code_block(s, theme, *id, code, source),
    }
}

/// One render slot in the dynamic (legacy fallback) instant-preview document order.
enum DynamicPreviewSlot<'a> {
    Standard(EditableBlock),
    Active,
    Custom(&'a Block),
}

/// Everything an inactive standard block's memoized element tree depends on.
#[derive(Hash)]
struct StandardBlockVersion<'a> {
    text: &'a str,
    kind: InstantBlockKind,
    definitions: &'a str,
    keys: &'a [(usize, String)],
    palette: [Color; 13],
    syntax: rune_kit::syntax::SyntaxTheme,
    font_scale_bits: u32,
    wrap_code: bool,
    math_version: u64,
    toc_signature: u64,
}

fn ranges_overlap(a: &std::ops::Range<usize>, b: &std::ops::Range<usize>) -> bool {
    if a.start == a.end {
        b.start <= a.start && a.start < b.end
    } else {
        a.start < b.end && b.start < a.end
    }
}

fn active_in_chunk(active: &std::ops::Range<usize>, chunk: &std::ops::Range<usize>) -> bool {
    ranges_overlap(active, chunk) || (chunk.is_empty() && active.start == chunk.start)
}

fn push_markdown_slots<'a>(
    source: &str,
    chunk: std::ops::Range<usize>,
    active: Option<&std::ops::Range<usize>>,
    slots: &mut Vec<DynamicPreviewSlot<'a>>,
) -> bool {
    let push_range = |range: std::ops::Range<usize>, slots: &mut Vec<DynamicPreviewSlot<'a>>| {
        if range.start >= range.end || range.end > source.len() {
            return;
        }
        let slice = &source[range.clone()];
        for block in instant::scan_markdown_blocks(slice, range.start) {
            slots.push(DynamicPreviewSlot::Standard(block));
        }
    };
    let Some(active) = active.filter(|active| active_in_chunk(active, &chunk)) else {
        push_range(chunk, slots);
        return false;
    };
    let left_end = active.start.clamp(chunk.start, chunk.end);
    if left_end > chunk.start {
        push_range(chunk.start..left_end, slots);
    }
    slots.push(DynamicPreviewSlot::Active);
    let right_start = active.end.clamp(chunk.start, chunk.end);
    if chunk.end > right_start {
        push_range(right_start..chunk.end, slots);
    }
    true
}

fn collect_dynamic_preview_slots<'a>(
    s: &'a State,
    source: &str,
    active: Option<&std::ops::Range<usize>>,
) -> Vec<DynamicPreviewSlot<'a>> {
    let mut slots = Vec::new();
    let mut active_added = false;
    for block in s.index.blocks() {
        let candidate = if active_added { None } else { active };
        active_added |= push_block_slots(block, source, candidate, &mut slots);
    }
    if active_added || !(slots.is_empty() && source.trim().is_empty()) {
        return slots;
    }
    slots.push(DynamicPreviewSlot::Standard(EditableBlock {
        range: 0..source.len(),
        kind: InstantBlockKind::Paragraph,
    }));
    slots
}

fn push_block_slots<'a>(
    block: &'a Block,
    source: &str,
    active: Option<&std::ops::Range<usize>>,
    slots: &mut Vec<DynamicPreviewSlot<'a>>,
) -> bool {
    match &block.kind {
        BlockKind::Markdown { start, text } => {
            push_markdown_slots(source, *start..*start + text.len(), active, slots)
        }
        BlockKind::Toc => {
            if active.is_some_and(|active| active_in_chunk(active, &block.range)) {
                slots.push(DynamicPreviewSlot::Active);
                true
            } else {
                slots.push(DynamicPreviewSlot::Standard(EditableBlock {
                    range: block.range.clone(),
                    kind: InstantBlockKind::Toc,
                }));
                false
            }
        }
        _ => {
            slots.push(DynamicPreviewSlot::Custom(block));
            false
        }
    }
}

fn standard_preview_block(
    s: &State,
    theme: &StudyTheme,
    source: &str,
    block: &EditableBlock,
    ordinal: usize,
    definitions: &str,
) -> El {
    let block_text = source.get(block.range.clone()).unwrap_or("");
    let keys = s
        .index
        .outline_block_keys_in(block.range.start, block.range.end);
    let memo_key = instant::rendered_block_key(ordinal);
    let toc_signature = if block.kind == InstantBlockKind::Toc {
        s.index.outline_signature()
    } else {
        0
    };
    let version = StandardBlockVersion {
        text: block_text,
        kind: block.kind,
        definitions,
        keys: &keys,
        palette: theme.palette.token_colors(),
        syntax: theme.syntax,
        font_scale_bits: theme.font_scale.to_bits(),
        wrap_code: s.settings.wrap_code,
        math_version: rune_kit::math::version(&memo_key),
        toc_signature,
    };
    let build_keys = keys.clone();
    let collect_key = memo_key.clone();
    rune::memo(memo_key, version, move || {
        rune_kit::math::collect(&collect_key, || {
            instant_block_item_source(s, theme, source, block, ordinal, definitions, build_keys)
        })
    })
}

fn render_dynamic_preview_slots(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    source: &str,
    definitions: &str,
    slots: Vec<DynamicPreviewSlot<'_>>,
) -> Vec<El> {
    let mut children = Vec::with_capacity(slots.len());
    let mut ordinal = 0usize;
    for slot in slots {
        match slot {
            DynamicPreviewSlot::Standard(block) => {
                children.push(standard_preview_block(
                    s,
                    theme,
                    source,
                    &block,
                    ordinal,
                    definitions,
                ));
                ordinal += 1;
            }
            DynamicPreviewSlot::Active => {
                children.push(active_block_item(s, theme, frame, ordinal, definitions));
                ordinal += 1;
            }
            DynamicPreviewSlot::Custom(block) => {
                children.push(render_block_view_item(s, theme, block, ordinal, true));
            }
        }
    }
    children
}

/// Renders one cached preview slot (standard rendered block, active inline editor, or custom
/// block) by its stable root key so virtual rows and outline/scroll targets keep matching keys.
fn preview_slot_inner(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    index: usize,
    source: &str,
    definitions: &str,
) -> El {
    let Some(slot) = s.index.preview_slot(index) else {
        return col();
    };
    match slot {
        instant::PreviewSlot::Standard { ordinal, block, .. } => {
            let active = s.instant.active_range();
            if active.as_ref() == Some(&block.range) {
                active_block_item(s, theme, frame, *ordinal, definitions)
            } else {
                standard_preview_block(s, theme, source, block, *ordinal, definitions)
            }
        }
        instant::PreviewSlot::Custom {
            ordinal,
            block_index,
            ..
        } => {
            let Some(block) = s.index.blocks().get(*block_index) else {
                return col();
            };
            render_block_view_item(s, theme, block, *ordinal, true)
        }
    }
}

/// Renders the instant-preview document: for ordinary documents the cached preview slots render
/// as clickable blocks; long documents (> [`instant::PREVIEW_VIRTUAL_THRESHOLD`] slots) use Rune's
/// `virtual_rows` so only the visible blocks plus overscan build and lay out. Reading mode keeps
/// the whole-chunk read-only rendering path.
fn render_preview_document(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    reading: bool,
) -> El {
    if reading {
        return render_reading_blocks(s, theme);
    }
    let source = s.session.source();
    let active_range = s.instant.active_range();
    if !s.index.preview_active_matches_slot(active_range.as_ref()) {
        let slots = collect_dynamic_preview_slots(s, source, active_range.as_ref());
        let definitions = instant::document_reference_definitions(source, s.index.blocks());
        let children = render_dynamic_preview_slots(s, theme, frame, source, &definitions, slots);
        return col().key("preview-document").w_full().children(children);
    }
    if s.index.preview_is_virtualized() {
        let row_theme = theme.clone();
        let row_frame = *frame;
        let count = s.index.preview_slot_count();
        let rows = col()
            .key("preview-document")
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_overscan(0.75, 0.5)
            .virtual_rows_key_with(
                count,
                88.0,
                |s: &State, index, emit| {
                    let active = s.instant.active_range();
                    emit(s.index.preview_row_key(index, active.as_ref()));
                },
                move |s: &State, index| {
                    preview_slot_inner(
                        s,
                        &row_theme,
                        &row_frame,
                        index,
                        s.session.source(),
                        s.index.preview_definitions(),
                    )
                },
            );
        return rows;
    }
    let children: Vec<El> = (0..s.index.preview_slot_count())
        .map(|index| {
            preview_slot_inner(
                s,
                theme,
                frame,
                index,
                source,
                s.index.preview_definitions(),
            )
        })
        .collect();
    col().key("preview-document").w_full().children(children)
}

/// Renders one inactive standard block into its clickable article; wrapped by
/// [`rune::memo`] with a stable root key so unchanged inactive blocks are reused instead of
/// rebuilt on every keystroke in another block.
fn instant_block_item_source(
    s: &State,
    theme: &StudyTheme,
    source: &str,
    block: &EditableBlock,
    ordinal: usize,
    definitions: &str,
    keys: Vec<(usize, String)>,
) -> El {
    let block_text = source.get(block.range.clone()).unwrap_or("");
    let scale = theme.font_scale;
    let inner = if block.kind == InstantBlockKind::Toc {
        toc_block(s, theme, ordinal, true)
    } else if block_text.trim().is_empty() {
        text(strings::BLOCK_EMPTY_HINT)
            .key(format!("preview-empty-hint-{ordinal}"))
            .w_full()
            .font(TextStyle::new(13.0 * scale, 500.0).lh(20.0 * scale))
            .color(theme.palette.muted)
    } else {
        let (render_text, prefix_len) = if definitions.is_empty() {
            (block_text.to_owned(), 0)
        } else {
            let prefix_len = definitions.len() + 2;
            (format!("{definitions}\n\n{block_text}"), prefix_len)
        };
        let keys = keys
            .into_iter()
            .map(|(offset, key)| (offset + prefix_len, key))
            .collect();
        markdown_rendered(
            &render_text,
            s,
            theme,
            format!("preview-markdown-{ordinal}"),
            keys,
            Some(ordinal),
            true,
        )
    };
    let kind = block.kind;
    col()
        .role("article")
        .label(strings::edit_block_label(ordinal + 1, kind.label()))
        .help(strings::BLOCK_EDIT_HELP)
        .focusable(true)
        .press_on_return()
        .w_full()
        .min_w(0.0)
        .py(4.0)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.activate_instant_block_by_ordinal(tx, ordinal);
            tx.focus_when_shown("block-editor", false);
        })
        .child(inner)
}

fn active_block_item(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    ordinal: usize,
    definitions: &str,
) -> El {
    let p = theme.palette;
    let kind = s
        .instant
        .active()
        .map(|active| active.kind)
        .unwrap_or(InstantBlockKind::Paragraph);
    let label = strings::editing_block_label(ordinal + 1, kind.label());
    let editor_text = s.instant.editor().text.clone();
    let max_h = (frame.available_height(120.0 + FORMAT_BAR_HEIGHT) * 0.42).clamp(72.0, 280.0);
    let k = theme.editor_kit.clone();
    let editor = TextArea::new(s.instant.editor())
        .label(strings::BLOCK_EDITOR_LABEL)
        .rows(2)
        .auto_grow(2, 12)
        .max_height(max_h)
        .width(None)
        .plain()
        .return_inserts_newline(true)
        .reveal_caret_on_focus(true)
        .on_edit(|s: &mut State| s.instant.editor_mut())
        .on_change(|s: &mut State, tx: &mut Tx| s.on_block_editor_change(tx))
        .on_input_paste(
            |s: &mut State, content: &rune::ClipboardContent, tx: &mut Tx| {
                s.on_editor_paste(content, tx)
            },
        )
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
            s.on_block_editor_key_preview(ev, tx)
        })
        .build(&k)
        .key("block-editor");
    let live_text = if definitions.is_empty() {
        editor_text.clone()
    } else {
        format!("{definitions}\n\n{editor_text}")
    };
    let live = if kind == InstantBlockKind::Toc && editor_text.trim() == "[TOC]" {
        toc_block(s, theme, ordinal, false)
    } else {
        markdown_rendered(
            &live_text,
            s,
            theme,
            "block-live-markdown",
            Vec::new(),
            None,
            true,
        )
    };
    let done = row()
        .key("block-done")
        .role("button")
        .label(strings::BLOCK_DONE)
        .focusable(true)
        .press_on_return()
        .px(10.0)
        .py(4.0)
        .radius(999.0)
        .fill(p.accent_surface)
        .on_press(|s: &mut State, tx: &mut Tx| s.close_instant_block(tx))
        .child(
            text(strings::BLOCK_DONE)
                .font(TextStyle::new(11.5, 700.0).lh(16.0))
                .color(p.accent),
        );
    let header = row()
        .key("block-active-header")
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .child(
            text(label.clone())
                .key("block-active-label")
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(12.0, 700.0).lh(17.0))
                .color(p.accent)
                .wrap(),
        )
        .child(done);
    col()
        .key(instant::ACTIVE_BLOCK_KEY)
        .role("group")
        .label(label)
        .w_full()
        .min_w(0.0)
        .gap(6.0)
        .padding(10.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.accent)
        .child(header)
        .child(crate::editor::format_toolbar(theme))
        .child(editor)
        .child(
            text(strings::BLOCK_LIVE_PREVIEW_HINT)
                .key("block-live-hint")
                .font(TextStyle::new(10.5, 600.0).lh(14.0))
                .color(p.muted),
        )
        .child(
            col()
                .key("block-live-preview")
                .role("group")
                .label(strings::BLOCK_LIVE_PREVIEW)
                .w_full()
                .min_w(0.0)
                .child(live),
        )
}

/// Shared visual metrics for outline-sheet and `[TOC]` heading rows: indentation grows 14pt per
/// heading level from a per-surface base inset, with one typography table for both lists.
struct HeadingRowMetrics {
    indent: f32,
    size: f32,
    weight: f32,
}

fn heading_row_metrics(level: usize, base_indent: f32, scale: f32) -> HeadingRowMetrics {
    let level = level.clamp(1, 6);
    let (size, weight) = match level {
        1 => (14.5, 700.0),
        2 => (13.5, 600.0),
        _ => (13.0, 500.0),
    };
    HeadingRowMetrics {
        indent: base_indent + 14.0 * (level - 1) as f32,
        size: size * scale,
        weight,
    }
}

#[allow(clippy::too_many_arguments)]
fn heading_row_button(
    theme: &StudyTheme,
    key: String,
    dot_key: String,
    text_key: String,
    text_value: String,
    level: usize,
    base_indent: f32,
    dot_size: f32,
    py: f32,
    radius: f32,
    scale: f32,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let p = theme.palette;
    let metrics = heading_row_metrics(level, base_indent, scale);
    row()
        .key(key)
        .role("button")
        .label(text_value.clone())
        .help(strings::TOC_JUMP_HELP)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .gap(8.0)
        .pl(metrics.indent)
        .pr(8.0)
        .py(py)
        .radius(radius)
        .fill(p.paper)
        .child(
            row()
                .key(dot_key)
                .size(dot_size, dot_size)
                .radius(dot_size / 2.0)
                .fill(p.accent),
        )
        .child(
            text(text_value)
                .key(text_key)
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(metrics.size, metrics.weight).lh(20.0 * scale))
                .color(p.ink)
                .wrap(),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| on_press(s, tx))
}

struct TocNode {
    entry_index: usize,
    children: Vec<usize>,
}

/// Builds the nested `[TOC]` tree from heading levels: each entry's parent is the nearest
/// preceding heading with a strictly smaller level; skipped levels (h1 -> h3) attach directly
/// to the nearest shallower heading instead of inventing empty intermediate items.
fn build_toc_tree(entries: &[crate::outline::OutlineEntry]) -> (Vec<TocNode>, Vec<usize>) {
    let mut nodes: Vec<TocNode> = Vec::new();
    let mut roots = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for (entry_index, entry) in entries.iter().enumerate() {
        let level = entry.level.clamp(1, 6);
        while stack
            .last()
            .is_some_and(|&(open_level, _)| open_level >= level)
        {
            stack.pop();
        }
        let node_index = nodes.len();
        nodes.push(TocNode {
            entry_index,
            children: Vec::new(),
        });
        if let Some(&(_, parent)) = stack.last() {
            nodes[parent].children.push(node_index);
        } else {
            roots.push(node_index);
        }
        stack.push((level, node_index));
    }
    (nodes, roots)
}

fn toc_list(
    s: &State,
    theme: &StudyTheme,
    block_index: usize,
    nodes: &[TocNode],
    node_indices: &[usize],
    root: bool,
) -> El {
    let mut list = col().w_full().gap(2.0);
    if root {
        list = list
            .key(format!("toc-block-{block_index}"))
            .role("list")
            .label(strings::TOC_LIST)
            .py(4.0);
    } else {
        list = list
            .key(format!(
                "toc-{block_index}-sublist-{}",
                nodes[node_indices[0]].entry_index
            ))
            .role("list");
    }
    for &node_index in node_indices {
        let node = &nodes[node_index];
        let entry_index = node.entry_index;
        let entry = &s.index.outline_entries()[entry_index];
        let button = heading_row_button(
            theme,
            format!("toc-{block_index}-item-{entry_index}"),
            format!("toc-{block_index}-dot-{entry_index}"),
            format!("toc-{block_index}-text-{entry_index}"),
            entry.text.clone(),
            entry.level,
            10.0,
            5.0,
            5.0,
            10.0,
            theme.font_scale,
            move |s: &mut State, tx: &mut Tx| s.jump_to_heading(entry_index, tx),
        );
        let mut item = col()
            .key(format!("toc-{block_index}-listitem-{entry_index}"))
            .role("listitem")
            .w_full()
            .gap(2.0)
            .child(button);
        if !node.children.is_empty() {
            item = item.child(toc_list(
                s,
                theme,
                block_index,
                nodes,
                &node.children,
                false,
            ));
        }
        list = list.child(item);
    }
    list
}

/// A standalone `[TOC]` paragraph rendered in 书房 style as a genuinely nested, clickable
/// outline list (nested `list`/`listitem` containers by heading level). Entries jump to their
/// heading block; a document without headings renders an empty zero-height list. In the editable
/// instant preview (`editable`), a visible edit entry opens the block's inline `[TOC]` source
/// editor without replacing the per-heading jump buttons; reading mode omits the edit entry.
fn toc_block(s: &State, theme: &StudyTheme, block_index: usize, editable: bool) -> El {
    let list = toc_block_list(s, theme, block_index);
    if editable {
        toc_editable_block(theme, block_index, list)
    } else {
        list
    }
}

fn toc_block_list(s: &State, theme: &StudyTheme, block_index: usize) -> El {
    let entries = s.index.outline_entries();
    if entries.is_empty() {
        col()
            .key(format!("toc-block-{block_index}"))
            .role("list")
            .label(strings::TOC_LIST)
            .w_full()
    } else {
        let (nodes, roots) = build_toc_tree(entries);
        toc_list(s, theme, block_index, &nodes, &roots, true)
    }
}

fn toc_editable_block(theme: &StudyTheme, block_index: usize, list: El) -> El {
    let p = theme.palette;
    let scale = theme.font_scale;
    let edit = row()
        .key(format!("toc-edit-{block_index}"))
        .role("button")
        .label(strings::TOC_EDIT)
        .help(strings::TOC_EDIT_HELP)
        .focusable(true)
        .press_on_return()
        .px(9.0 * scale)
        .py(2.0 * scale)
        .radius(999.0)
        .fill(p.accent_surface)
        .child(
            text(strings::TOC_EDIT)
                .font(TextStyle::new(11.0 * scale, 700.0).lh(15.0 * scale))
                .color(p.accent),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.activate_instant_block_by_ordinal(tx, block_index);
            tx.focus_when_shown("block-editor", false);
        });
    col()
        .key(format!("toc-wrapper-{block_index}"))
        .w_full()
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .key(format!("toc-header-{block_index}"))
                .w_full()
                .justify_end()
                .child(edit),
        )
        .child(list)
}

/// One standard Markdown chunk rendered by the built-in component with selectable text,
/// embedded data-URL images and the missing-image fallback. Ready pictures are framed full
/// content width with a 20pt radius and 1pt theme hairline border via Rune's image hook.
/// Top-level preview chunks receive stable `block_keys` for their outline headings so outline
/// sheet and `[TOC]` clicks can scroll them into view.
fn markdown_chunk(
    text: &str,
    s: &State,
    theme: &StudyTheme,
    key: impl Into<String>,
    anchors: Option<usize>,
) -> El {
    let keys = anchors
        .map(|start| s.index.outline_block_keys_in(start, start + text.len()))
        .unwrap_or_default();
    markdown_rendered(text, s, theme, key, keys, None, true)
}

#[allow(clippy::too_many_arguments)]
fn markdown_rendered(
    text: &str,
    s: &State,
    theme: &StudyTheme,
    key: impl Into<String>,
    keys: Vec<(usize, String)>,
    activation_ordinal: Option<usize>,
    selectable: bool,
) -> El {
    let p = theme.palette;
    let images = s.images.clone();
    let wrap = s.settings.wrap_code;
    let mut markdown = Markdown::new(text.to_owned())
        .key(key)
        .style(theme.markdown.clone())
        .selectable(selectable)
        // Do not add `.windowed(true)` here: Rune 0fd8df2 reproducibly overflows the stack in
        // the instant-writing split/undo test; long previews use the outer virtual_rows list.
        .scroll_wide(false)
        .wrap_code(wrap)
        .missing_image(MissingImage::AltText)
        .images(move |src: &str| images.get(src))
        .image_frame(move |el, _frame| {
            el.radius(20.0)
                .border(1.0, p.border)
                .max_w(4000.0)
                .clip_rounded(20.0)
        });
    if !wrap {
        // Keep tables, quotes and diff fences on the default constrained-width path. Only
        // built-in fenced code blocks get a horizontal scroller: wrap each code card in a
        // fixed-width frame whose content width is measured from its longest source line.
        let scale = theme.font_scale;
        let palette = p;
        let code_font = TextStyle::new(crate::theme::CODE_FONT_SIZE * scale, 400.0)
            .lh(crate::theme::CODE_LINE_HEIGHT * scale)
            .mono();
        markdown = markdown
            .code_frame(move |card, frame| {
                let max_line_w = frame
                    .source
                    .split('\n')
                    .map(|line| rune::text::measure(line, &[], code_font, None).0)
                    .fold(0.0f32, f32::max);
                let content_w = (max_line_w.ceil() + 2.0).max(1.0);
                let mut inner = card
                    .role("")
                    .w(content_w)
                    .px(0.0)
                    .py(0.0)
                    .radius(0.0)
                    .clip_rounded(0.0)
                    .fill(Color::TRANSPARENT)
                    .border(0.0, Color::TRANSPARENT);
                if let Some(ordinal) = activation_ordinal {
                    inner = inner.on_press(move |s: &mut State, tx: &mut Tx| {
                        s.activate_instant_block_by_ordinal(tx, ordinal);
                        tx.focus_when_shown("block-editor", false);
                    });
                }
                col()
                    .role("code")
                    .w_full()
                    .min_w(0.0)
                    .radius(crate::theme::CODE_BLOCK_RADIUS)
                    .clip_rounded(crate::theme::CODE_BLOCK_RADIUS)
                    .fill(palette.code_bg)
                    .border(crate::theme::CODE_BLOCK_BORDER, palette.code_highlight)
                    .px(crate::theme::CODE_BLOCK_PADDING)
                    .py(crate::theme::CODE_BLOCK_PADDING)
                    .child(
                        col()
                            .key("scroll")
                            .w_full()
                            .min_w(0.0)
                            .scroll_x()
                            .child(inner),
                    )
            })
            .code_frame_key(scale.to_bits());
    }
    if !keys.is_empty() {
        markdown = markdown.block_keys(keys);
    }
    markdown.build(&theme.kit).w_full().min_w(0.0)
}

/// The outline overlay sheet: a 书房 paper card over a dimmed scrim with the 「大纲」 title, the
/// document statistics summary, and a scrollable list of heading entries indented by level.
/// Choosing an entry closes the sheet and jumps to the heading in preview or editor; close
/// button / Escape / scrim tap dismiss it and return focus to the trigger.
pub(crate) fn outline_sheet(
    s: &State,
    theme: &StudyTheme,
    cx: &mut Cx<State>,
    layer: &mut Vec<El>,
) {
    if !s.surface.outline_open() {
        return;
    }
    let p = theme.palette;
    let trigger = if s.surface.screen() == Screen::Edit {
        "edit-outline"
    } else {
        "nav-outline"
    };
    let entries = s.index.outline_entries();
    let mut list = col()
        .key("outline-list")
        .role("list")
        .label(strings::OUTLINE_LIST)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(2.0);
    if entries.is_empty() {
        list = list.child(
            col()
                .key("outline-empty")
                .role("status")
                .label(strings::OUTLINE_EMPTY)
                .w_full()
                .items_center()
                .py(18.0)
                .child(
                    text(strings::OUTLINE_EMPTY)
                        .font(TextStyle::new(13.0, 500.0).lh(20.0))
                        .color(p.muted),
                ),
        );
    } else {
        for (index, entry) in entries.iter().enumerate() {
            list = list.child(heading_row_button(
                theme,
                format!("outline-entry-{index}"),
                format!("outline-dot-{index}"),
                format!("outline-text-{index}"),
                entry.text.clone(),
                entry.level,
                12.0,
                6.0,
                7.0,
                10.0,
                1.0,
                move |s: &mut State, tx: &mut Tx| s.activate_outline_entry(index, tx),
            ));
        }
    }
    let body = col()
        .key("outline-sheet-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(stats_summary(s, theme))
        .child(list);
    StudySheet::new("outline-sheet", strings::OUTLINE, trigger)
        .height(SheetHeight::Fixed(480.0))
        .with_header()
        .body(body)
        .on_close(|s: &mut State| s.surface.close_outline())
        .show(theme, cx, layer);
}

/// Four-cell document statistics summary shown at the top of the outline sheet: 字数 /
/// 字符数（含空白）/ 字符数（不含空白）/ 段落数, each with a visible label and value and a combined
/// accessible name.
fn stats_summary(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let stats = s.index.document_stats();
    let cell = |key: &'static str, label: &'static str, value: usize| {
        let value_text = value.to_string();
        col()
            .key(format!("outline-stat-{key}"))
            .role("group")
            .label(strings::stat_entry(label, &value_text))
            .grow(1.0)
            .min_w(0.0)
            .fill(p.accent_surface)
            .radius(12.0)
            .px(10.0)
            .py(8.0)
            .gap(2.0)
            .child(
                text(label)
                    .key(format!("outline-stat-{key}-label"))
                    .font(TextStyle::new(10.5, 500.0).lh(14.0))
                    .color(p.muted)
                    .wrap(),
            )
            .child(
                text(value_text)
                    .key(format!("outline-stat-{key}-value"))
                    .font(TextStyle::new(16.0, 700.0).lh(22.0))
                    .color(p.ink),
            )
    };
    col()
        .key("outline-stats")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .key("outline-stats-row-0")
                .w_full()
                .gap(8.0)
                .items_stretch()
                .child(cell("words", strings::STATS_WORDS, stats.words))
                .child(cell("chars", strings::STATS_CHARS, stats.chars_with_spaces)),
        )
        .child(
            row()
                .key("outline-stats-row-1")
                .w_full()
                .gap(8.0)
                .items_stretch()
                .child(cell(
                    "chars-no-spaces",
                    strings::STATS_CHARS_NO_SPACES,
                    stats.chars_no_spaces,
                ))
                .child(cell(
                    "paragraphs",
                    strings::STATS_PARAGRAPHS,
                    stats.paragraphs,
                )),
        )
}

/// Compact accessible 「源码」 button opening the full-page Source editor at one custom block's
/// source range. The visible label stays 「源码」 while the accessible name identifies the block.
fn source_entry_button(
    theme: &StudyTheme,
    id: usize,
    kind: &str,
    source_kind: instant::CustomSourceKind,
) -> El {
    let p = theme.palette;
    let scale = theme.font_scale;
    let label = strings::custom_source_label(id + 1, kind);
    row()
        .key(instant::custom_source_button_key(id))
        .role("button")
        .label(label)
        .help(strings::CUSTOM_SOURCE_HELP)
        .focusable(true)
        .press_on_return()
        .px(9.0 * scale)
        .py(2.0 * scale)
        .radius(999.0)
        .fill(p.accent_surface)
        .child(
            text(strings::SOURCE)
                .font(TextStyle::new(11.0 * scale, 700.0).lh(15.0 * scale))
                .color(p.accent),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.enter_custom_block_source(tx, id, source_kind)
        })
}

/// An enhanced code block in 书房 style: a deep ink-green rounded card with a header band
/// (filename when `title=` was given, plus a language tag pill) over a monospace code body.
/// Lines covered by `{…}` paint a full-width `#1c3d30` row behind their text; lines are rich
/// text coloured by Rune's built-in syntax highlighter with the same dark Study syntax theme as
/// the built-in Markdown code blocks. A language without a dedicated lexer stays plain ink.
/// `max-lines=N` clips the body to the first N code lines behind an accessible 展开/收起 toggle
/// whose per-block state lives in the block view; `max-lines=none` and omitted caps show all.
fn code_block(
    s: &State,
    theme: &StudyTheme,
    id: usize,
    code: &CodeBlock,
    source: Option<std::ops::Range<usize>>,
) -> El {
    let p = theme.palette;
    let wrap = s.settings.wrap_code;
    let expanded = s.index.code_expanded(id);
    let all_spans = code_spans(theme, code);
    let header = code_header(theme, id, code, source);
    let line_rows = code_line_rows(theme, id, code, &all_spans, wrap, expanded);
    let body = code_body(id, line_rows, wrap);
    let mut card = col()
        .key(format!("code-block-{id}"))
        .role("code")
        .label(strings::code_block_label(
            &code.language,
            code.title.as_deref(),
        ))
        .w_full()
        .fill(p.code_bg)
        .radius(16.0)
        .clip_rounded(16.0)
        .border(1.0, p.code_highlight)
        .child(header)
        .child(body);
    if code.clip_at().is_some() {
        card = card.child(code_toggle(theme, id, expanded));
    }

    col()
        .key(format!("code-group-{id}"))
        .role("group")
        .label(code.language.clone())
        .w_full()
        .pt(4.0)
        .pb(16.0)
        .child(card)
}

fn code_spans(theme: &StudyTheme, code: &CodeBlock) -> Rc<[Span]> {
    let known_lang = rune_highlights::Lang::from_name(&code.language).is_some();
    if known_lang && !code.code.is_empty() {
        Highlighter::builtin().shared_spans(Some(&code.language), &code.code, &theme.syntax, 0)
    } else {
        Rc::from([])
    }
}

fn code_header(
    theme: &StudyTheme,
    id: usize,
    code: &CodeBlock,
    source: Option<std::ops::Range<usize>>,
) -> El {
    let p = theme.palette;
    let scale = theme.font_scale;
    let title_font = TextStyle::new(12.5 * scale, 600.0).lh(18.0 * scale);
    let tag_font = TextStyle::new(11.0 * scale, 600.0).lh(14.0 * scale);
    let mut header = row()
        .key(format!("code-header-{id}"))
        .w_full()
        .items_center()
        .justify_between()
        .px(14.0)
        .pt(10.0)
        .pb(8.0);
    if let Some(title) = &code.title {
        header = header.child(
            text(title.clone())
                .key(format!("code-title-{id}"))
                .font(title_font)
                .color(p.code_ink)
                .grow(1.0)
                .wrap(),
        );
    } else if source.is_some() {
        // Keep the untitled header's language tag left-aligned when no source button exists
        // (reading mode/no-source paths); the spacer is only needed to right-align the tools
        // row beside an added 源码 button.
        header = header.child(row().grow(1.0));
    }
    let mut tools = row()
        .key(format!("code-tools-{id}"))
        .items_center()
        .gap(8.0)
        .child(
            row()
                .key(format!("code-lang-{id}"))
                .label(code.language.clone())
                .items_center()
                .px(8.0)
                .py(2.0)
                .radius(999.0)
                .border(1.0, p.code_highlight)
                .child(
                    text(code.language.clone())
                        .font(tag_font)
                        .color(p.code_muted),
                ),
        );
    if source.is_some() {
        tools = tools.child(source_entry_button(
            theme,
            id,
            strings::BLOCK_CODE,
            instant::CustomSourceKind::Code,
        ));
    }
    header.child(tools)
}

fn code_line_rows(
    theme: &StudyTheme,
    id: usize,
    code: &CodeBlock,
    all_spans: &[Span],
    wrap: bool,
    expanded: bool,
) -> Vec<El> {
    let visible_lines = code.visible_line_count(expanded);
    let mut line_rows = Vec::new();
    if code.line_count() > 0 {
        let lines: Vec<&str> = code.code.split('\n').collect();
        let last = visible_lines.saturating_sub(1);
        let mut offset = 0usize;
        for (index, line) in lines.iter().take(visible_lines).enumerate() {
            let line_no = index + 1;
            let line_start = offset;
            let line_end = line_start + line.len();
            offset = line_end + 1;
            line_rows.push(code_line_row(
                theme,
                id,
                line_no,
                line,
                line_start,
                line_end,
                index,
                last,
                code.is_highlighted(line_no),
                all_spans,
                wrap,
            ));
        }
    }
    line_rows
}

#[allow(clippy::too_many_arguments)]
fn code_line_row(
    theme: &StudyTheme,
    id: usize,
    line_no: usize,
    line: &str,
    line_start: usize,
    line_end: usize,
    index: usize,
    last: usize,
    highlighted: bool,
    all_spans: &[Span],
    wrap: bool,
) -> El {
    let p = theme.palette;
    let scale = theme.font_scale;
    let code_font = TextStyle::new(crate::theme::CODE_FONT_SIZE * scale, 400.0)
        .lh(crate::theme::CODE_LINE_HEIGHT * scale)
        .mono();
    let mut spans = Vec::new();
    for span in all_spans {
        let start = (span.start as usize).max(line_start);
        let end = (span.end as usize).min(line_end);
        if start < end {
            let mut local = span.clone();
            local.start = (start - line_start) as u32;
            local.end = (end - line_start) as u32;
            spans.push(local);
        }
    }
    let shown = if line.is_empty() { " " } else { line };
    let mut line_text = if spans.is_empty() {
        text(shown.to_owned())
    } else {
        rich(shown.to_owned(), spans)
    }
    .key(format!("code-text-{id}-{line_no}"))
    .font(code_font)
    .color(p.code_ink);
    line_text = if wrap {
        line_text.w_full().wrap().wrap_greedy()
    } else {
        line_text.nowrap()
    };
    let (first_breaks, last_breaks) = edge_copy_breaks(index, last);
    let line_text = line_text
        .selectable(true)
        .selection_color(p.accent.alpha(0.35))
        .copy_breaks(first_breaks, last_breaks);

    let mut line_row = row()
        .key(format!("code-line-{id}-{line_no}"))
        .items_center()
        .px(14.0)
        .py(2.0);
    if wrap {
        line_row = line_row.w_full();
    }
    line_row = line_row.child(line_text);
    if highlighted {
        line_row = line_row.fill(p.code_highlight);
    }
    line_row
}

fn edge_copy_breaks(index: usize, last: usize) -> (u8, u8) {
    (
        if index == 0 { 2 } else { 1 },
        if index == last { 2 } else { 1 },
    )
}

fn code_body(id: usize, line_rows: Vec<El>, wrap: bool) -> El {
    if wrap {
        let mut lines = col().key(format!("code-body-{id}")).w_full().py(8.0);
        for line_row in line_rows {
            lines = lines.child(line_row);
        }
        lines
    } else {
        let mut lines = col().key(format!("code-lines-{id}")).items_start();
        for line_row in line_rows {
            lines = lines.child(line_row);
        }
        col()
            .key(format!("code-body-{id}"))
            .w_full()
            .min_w(0.0)
            .py(8.0)
            .scroll_x()
            .child(lines)
    }
}

fn code_toggle(theme: &StudyTheme, id: usize, expanded: bool) -> El {
    let p = theme.palette;
    let scale = theme.font_scale;
    let label = if expanded {
        strings::CODE_COLLAPSE
    } else {
        strings::CODE_EXPAND
    };
    row()
        .key(format!("code-toggle-{id}"))
        .role("button")
        .label(label)
        .expanded(expanded)
        .focusable(true)
        .press_on_return()
        .w_full()
        .justify_center()
        .px(14.0)
        .py(9.0)
        .fill(p.accent_surface)
        .on_press(move |s: &mut State| s.index.toggle_code(id))
        .child(
            text(label)
                .font(TextStyle::new(12.5 * scale, 700.0).lh(18.0 * scale))
                .color(p.accent),
        )
}

/// A content-tabs block in 书房 style: optional preamble Markdown above a horizontal pill strip
/// over a white bordered panel that holds the selected section rendered as standard Markdown.
/// Selection is per-block UI state in the block view; tapping a pill never mutates the document
/// source.
fn tabs_block(
    s: &State,
    theme: &StudyTheme,
    id: usize,
    tabs: &TabsBlock,
    source: Option<std::ops::Range<usize>>,
) -> El {
    let p = theme.palette;
    let selected = s
        .index
        .active_tab(id)
        .min(tabs.sections.len().saturating_sub(1));
    let strip = row()
        .key(format!("tabs-tablist-{id}"))
        .role("tablist")
        .label(strings::TABLIST)
        .orientation(Orientation::Horizontal)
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
                        .font(
                            TextStyle::new(12.5 * theme.font_scale, 700.0)
                                .lh(18.0 * theme.font_scale),
                        )
                        .color(if active { p.on_accent } else { p.accent }),
                )
                .on_press(move |s: &mut State| s.index.select_tab(id, index))
        }));
    let strip = tabs_strip_row(theme, id, strip, source);
    let body = tabs
        .sections
        .get(selected)
        .map(|section| markdown_chunk(&section.body, s, theme, format!("tabs-body-{id}"), None))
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
    let mut block = col()
        .key(format!("tabs-block-{id}"))
        .w_full()
        .pt(4.0)
        .pb(16.0)
        .gap(10.0);
    if !tabs.preamble.is_empty() {
        block = block.child(markdown_chunk(
            &tabs.preamble,
            s,
            theme,
            format!("tabs-preamble-{id}"),
            None,
        ));
    }
    block.child(strip).child(panel)
}

fn tabs_strip_row(
    theme: &StudyTheme,
    id: usize,
    strip: El,
    source: Option<std::ops::Range<usize>>,
) -> El {
    if source.is_some() {
        row()
            .key(format!("tabs-strip-row-{id}"))
            .w_full()
            .items_center()
            .gap(8.0)
            .child(strip.grow(1.0).min_w(0.0))
            .child(source_entry_button(
                theme,
                id,
                strings::TABLIST,
                instant::CustomSourceKind::Tabs,
            ))
    } else {
        strip.w_full()
    }
}

fn fold_header(
    theme: &StudyTheme,
    id: usize,
    toggle: El,
    source: Option<std::ops::Range<usize>>,
) -> El {
    if source.is_some() {
        row()
            .key(format!("fold-header-{id}"))
            .w_full()
            .items_center()
            .child(toggle.grow(1.0).min_w(0.0))
            .child(row().pr(12.0).child(source_entry_button(
                theme,
                id,
                strings::FOLD,
                instant::CustomSourceKind::Fold,
            )))
    } else {
        toggle.w_full()
    }
}

/// Maximum number of Unicode scalar values kept in a collapsed fold summary before appending
/// `…`. The Rune text element is also single-line `.truncate()`d, so narrower layouts ellipsize
/// even earlier; this deterministic cap keeps the summary text itself bounded and testable.
const FOLD_SUMMARY_MAX_CHARS: usize = 24;

/// Collapsed fold summary text cut to [`FOLD_SUMMARY_MAX_CHARS`] and suffixed with `…` when
/// overlong.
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

/// A fold block in 书房 style: white paper rounded card with a hairline border, an accent icon
/// square with a state chevron and a single-line summary row (button role, `expanded` state).
/// Tapping the row toggles this block's UI state only, starting from the parsed default
/// (`<!-- fold open -->` or collapsed); expanded bodies render the remaining lines after the
/// summary as standard Markdown via the shared chunk renderer.
fn fold_block(
    s: &State,
    theme: &StudyTheme,
    id: usize,
    fold: &FoldBlock,
    source: Option<std::ops::Range<usize>>,
) -> El {
    let p = theme.palette;
    let open = s.index.fold_expanded(id);
    let summary = fold_summary_text(&fold.summary);
    let toggle = row()
        .key(format!("fold-toggle-{id}"))
        .role("button")
        .label(fold.summary.clone())
        .help(strings::FOLD_TOGGLE_HELP)
        .expanded(open)
        .focusable(true)
        .press_on_return()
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
                .font(
                    TextStyle::new(13.5 * theme.font_scale, if open { 600.0 } else { 500.0 })
                        .lh(20.0 * theme.font_scale),
                )
                .color(p.ink)
                .grow(1.0)
                .min_w(0.0)
                .nowrap()
                .truncate(),
        )
        .on_press(move |s: &mut State| s.index.toggle_fold(id));
    let header = fold_header(theme, id, toggle, source);
    let mut card = col()
        .key(format!("fold-block-{id}"))
        .w_full()
        .fill(p.paper)
        .border(1.0, p.border)
        .radius(16.0)
        .child(header);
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
                    theme,
                    format!("fold-markdown-{id}"),
                    None,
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
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    size: f32,
) -> El {
    round_button_sized(theme, key, label, glyph, size, ROUND_BUTTON_SIZE)
}

/// Clearly labelled manual-save action shared by the preview meta row and the Source editor's
/// bottom action row. Unlike an icon-only check, the visible 「保存」 label removes the ambiguity
/// with the adjacent autosave status dot.
pub(crate) fn save_action_button(theme: &StudyTheme, key: &'static str, label: &'static str) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(strings::SAVE_HELP)
        .focusable(true)
        .press_on_return()
        .h(44.0)
        .px(12.0)
        .gap(5.0)
        .items_center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(icon(&ICON_SAVE, 14.0).color(p.accent))
        .child(
            text(label)
                .font(TextStyle::new(12.0, 700.0).lh(16.0))
                .color(p.accent),
        )
}

/// Compact labelled 「保存」 control for the Source editor's crowded top bar; keeps visible text
/// instead of an ambiguous icon while preserving the 38pt top-bar height.
pub(crate) fn save_text_button(theme: &StudyTheme, key: &'static str, label: &'static str) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(strings::SAVE_HELP)
        .focusable(true)
        .press_on_return()
        .h(ROUND_BUTTON_SIZE)
        .px(8.0)
        .items_center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(label)
                .font(TextStyle::new(12.0, 700.0).lh(16.0))
                .color(p.accent),
        )
}

/// Round paper button with an explicit outer size, used where Android 48dp touch targets are
/// required (library header/gate controls) while document top bars keep their compact 38pt size.
pub(crate) fn round_button_sized(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    icon_size: f32,
    button_size: f32,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(button_size, button_size)
        .center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(icon(glyph, icon_size).color(p.ink))
}

/// Bottom-anchored, non-blocking copy/share toast for preview/edit in normal mode. Pinned in the
/// bottom clearance band above the safe area/keyboard inset and to the left of the bottom-right
/// FAB/action buttons, so it never reserves layout height or covers the scrolling card/editor
/// typing area or those buttons.
pub(crate) fn document_notice(s: &State, theme: &StudyTheme, frame: &ScreenFrame) -> Option<El> {
    let notice = s.surface.notice()?;
    let p = theme.palette;
    let max_w = (frame.available_width() * 0.5 - 8.0).max(120.0);
    let left = frame.safe_area[3];
    Some(
        row()
            .key("document-notice")
            .role(notice.kind.role())
            .label(notice.text)
            .pin(
                Some(left + NOTICE_LEFT_GAP),
                None,
                None,
                Some(frame.bottom_inset + FLOATING_BOTTOM_GAP),
            )
            .max_w(max_w)
            .items_center()
            .px(12.0)
            .py(9.0)
            .radius(12.0)
            .fill(p.accent_surface)
            .border(1.0, p.accent)
            .child(
                text(notice.text)
                    .key("document-notice-text")
                    .font(TextStyle::new(12.5, 600.0).lh(17.0))
                    .color(p.ink)
                    .wrap(),
            ),
    )
}

fn share_action_button(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    primary: bool,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let p = theme.palette;
    let (fill, ink) = if primary {
        (p.accent, p.on_accent)
    } else {
        (p.paper, p.ink)
    };
    let mut button = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(42.0)
        .items_center()
        .justify_center()
        .px(14.0)
        .radius(12.0)
        .fill(fill)
        .child(
            text(label)
                .font(TextStyle::new(13.5, 600.0).lh(19.0))
                .color(ink),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| on_press(s, tx));
    if !primary {
        button = button.border(1.0, p.border);
    }
    button
}

/// Unsaved-changes exit prompt shown when autosave is off and the user leaves a dirty document.
/// Offers 保存 / 不保存 / 取消; scrim, Escape and 取消 keep the user on the document.
pub(crate) fn unsaved_prompt(
    s: &State,
    theme: &StudyTheme,
    cx: &mut Cx<State>,
    layer: &mut Vec<El>,
) {
    if !s.surface.unsaved_prompt_open() {
        return;
    }
    let p = theme.palette;
    let trigger = if s.surface.screen() == Screen::Edit {
        "edit-back"
    } else {
        "nav-back"
    };
    let body = col()
        .key("unsaved-prompt-body")
        .w_full()
        .gap(10.0)
        .child(
            text(strings::UNSAVED_TITLE)
                .key("unsaved-prompt-title")
                .role("heading")
                .level(2)
                .font(TextStyle::new(16.0, 700.0).lh(22.0))
                .color(p.ink),
        )
        .child(
            text(strings::UNSAVED_BODY)
                .key("unsaved-prompt-copy")
                .w_full()
                .font(TextStyle::new(12.5, 500.0).lh(18.0))
                .color(p.muted)
                .wrap(),
        )
        .child(share_action_button(
            theme,
            "unsaved-save",
            strings::SAVE,
            true,
            |s, tx| s.save_unsaved_and_leave(tx),
        ))
        .child(share_action_button(
            theme,
            "unsaved-discard",
            strings::DISCARD,
            false,
            |s, tx| s.discard_unsaved_and_leave(tx),
        ))
        .child(share_action_button(
            theme,
            "unsaved-cancel",
            strings::CANCEL,
            false,
            |s, _tx| s.surface.close_unsaved_prompt(),
        ));
    StudySheet::new("unsaved-prompt", strings::UNSAVED_TITLE, trigger)
        .height(SheetHeight::Fit)
        .body(body)
        .on_close(|s: &mut State| s.surface.close_unsaved_prompt())
        .show(theme, cx, layer);
}

/// The document share sheet: 书房 paper dialog with the file name and 复制 / 分享 / 取消 action
/// rows. Copy takes the latest in-memory source through the clipboard outcome callback; share
/// hands the file name and source to the platform seam. Scrim/Escape/取消 close it.
pub(crate) fn share_sheet(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    if !s.surface.share_sheet_open() {
        return;
    }
    let p = theme.palette;
    let trigger = if s.surface.screen() == Screen::Edit {
        "edit-share"
    } else {
        "preview-share"
    };
    let filename = s
        .session
        .doc()
        .map(|doc| doc.name.clone())
        .unwrap_or_default();
    let body = col()
        .key("share-sheet-body")
        .w_full()
        .gap(10.0)
        .child(
            text(strings::SHARE_SHEET_TITLE)
                .key("share-sheet-title")
                .role("heading")
                .level(2)
                .font(TextStyle::new(16.0, 700.0).lh(22.0))
                .color(p.ink),
        )
        .child(
            text(filename)
                .key("share-sheet-filename")
                .w_full()
                .font(TextStyle::new(12.5, 500.0).lh(18.0))
                .color(p.muted)
                .truncate(),
        )
        .child(share_action_button(
            theme,
            "share-copy",
            strings::COPY_MARKDOWN,
            true,
            |s, tx| s.copy_markdown(tx),
        ))
        .child(share_action_button(
            theme,
            "share-system",
            strings::SHARE_MARKDOWN,
            false,
            |s, tx| s.share_markdown(tx),
        ))
        .child(share_action_button(
            theme,
            "share-cancel",
            strings::CANCEL,
            false,
            |s, _tx| s.surface.close_share_sheet(),
        ));
    StudySheet::new("share-sheet", strings::SHARE_SHEET_TITLE, trigger)
        .height(SheetHeight::Fit)
        .body(body)
        .on_close(|s: &mut State| s.surface.close_share_sheet())
        .show(theme, cx, layer);
}
