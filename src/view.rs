//! Top-level view dispatch and the document preview screen: 书房 top bar (back / more) over a
//! scrollable paper card that shows Rune kit's built-in Markdown rendering of the document
//! source.

use std::rc::Rc;

use rune::{
    Color, Cx, El, Icon, Orientation, ScrollSpec, Shadow, Span, TextStyle, Tx, col, icon, rich,
    row, text,
};
use rune_kit::syntax::Highlighter;
use rune_kit::{Markdown, MissingImage, root};

use crate::app::{Screen, State};
use crate::blocks::{Block, BlockKind, CodeBlock, FoldBlock, TabsBlock};
use crate::library;
use crate::root::FolderState;
use crate::session::SaveStatus;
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

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let theme = StudyTheme::for_theme(cx.system_dark());
    if s.library.folder_state() != FolderState::Ready {
        return library::folder_gate(s, cx, &theme);
    }
    match (s.screen, s.session.doc()) {
        (Screen::Preview, Some(_)) => preview(s, cx, &theme),
        (Screen::Edit, Some(_)) => crate::editor::edit(s, cx, &theme),
        _ => library::view(s, cx, &theme),
    }
}

fn preview(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_inset = bottom.max(cx.keyboard_inset());

    let doc = render_blocks(s, theme);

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
            round_button(theme, "nav-back", strings::BACK, &ICON_BACK, 20.0).on_press(
                |s: &mut State, tx: &mut Tx| {
                    s.back_to_library();
                    tx.scroll_to_instant_f64("library-scroll", 0.0, s.library.scroll() as f64);
                },
            ),
        )
        .child(round_button(
            theme,
            "nav-more",
            strings::MORE,
            &ICON_MORE,
            18.0,
        ));

    let card = col()
        .key("preview-card")
        .w_full()
        .fill(p.paper)
        .radius(18.0)
        .border(1.0, p.border)
        .padding(18.0)
        .child(doc);

    let (category, sub_info) = match s.session.doc() {
        Some(doc) => (
            library::folder_group(&doc.rel_path),
            strings::preview_meta(&doc.rel_path, doc.source.len()),
        ),
        None => (strings::ROOT_GROUP.to_owned(), String::new()),
    };
    let meta_row = row()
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
        .child(save_status(s, theme));

    let content = col()
        .key("preview-scroll")
        .role("main")
        .label(strings::PREVIEW_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(20.0)
        .pt(8.0)
        .pb(96.0)
        .child(meta_row)
        .child(card);

    let edit_fab = row()
        .key("edit-fab-slot")
        .pin(None, None, Some(16.0), Some(bottom_inset + 20.0))
        .child(
            fab_button(theme, "edit-fab", strings::EDIT, &ICON_PENCIL).on_press(
                |s: &mut State, tx: &mut Tx| {
                    s.enter_edit();
                    tx.focus_when_shown("source-editor", false);
                },
            ),
        );

    let body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left)
        .child(topbar)
        .child(content)
        .child(edit_fab);

    let layer: Vec<El> = Vec::new();
    root(body, layer)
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
        .h(54.0)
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

/// Renders the document through the block pipeline. Standard Markdown chunks keep using Rune
/// kit's built-in `Markdown` component; recognised custom fences become isolated Rune elements.
fn render_blocks(s: &State, theme: &StudyTheme) -> El {
    let blocks = s.blocks.blocks();
    if let [
        Block {
            kind: BlockKind::Markdown(text),
        },
    ] = blocks
    {
        return markdown_chunk(text, s, theme, "preview-markdown");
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
                        markdown_chunk(text, s, theme, format!("preview-markdown-{index}"))
                    }
                    BlockKind::Tabs { id, tabs } => tabs_block(s, theme, *id, tabs),
                    BlockKind::Fold { id, fold } => fold_block(s, theme, *id, fold),
                    BlockKind::Code { id, code } => code_block(s, theme, *id, code),
                }),
        )
}

/// One standard Markdown chunk rendered by the built-in component with selectable text,
/// embedded data-URL images and the missing-image fallback. Ready pictures are framed full
/// content width with a 20pt radius and 1pt theme hairline border via Rune's image hook.
fn markdown_chunk(text: &str, s: &State, theme: &StudyTheme, key: impl Into<String>) -> El {
    let p = theme.palette;
    let images = s.images.clone();
    Markdown::new(text.to_owned())
        .key(key)
        .style(theme.markdown.clone())
        .selectable(true)
        .missing_image(MissingImage::AltText)
        .images(move |src: &str| images.get(src))
        .image_frame(move |el, _frame| {
            el.radius(20.0)
                .border(1.0, p.border)
                .max_w(4000.0)
                .clip_rounded(20.0)
        })
        .build(&theme.kit)
}

/// An enhanced code block in 书房 style: a deep ink-green rounded card with a header band
/// (filename when `title=` was given, plus a language tag pill) over a monospace code body.
/// Lines covered by `{…}` paint a full-width `#1c3d30` row behind their text; lines are rich
/// text coloured by Rune's built-in syntax highlighter with the same dark Study syntax theme as
/// the built-in Markdown code blocks. A language without a dedicated lexer stays plain ink.
/// `max-lines=N` clips the body to the first N code lines behind an accessible 展开/收起 toggle
/// whose per-block state lives in the block view; `max-lines=none` and omitted caps show all.
fn code_block(s: &State, theme: &StudyTheme, id: usize, code: &CodeBlock) -> El {
    let p = theme.palette;
    let known_lang = rune_highlights::Lang::from_name(&code.language).is_some();
    let all_spans: Rc<[Span]> = if known_lang && !code.code.is_empty() {
        Highlighter::builtin().shared_spans(Some(&code.language), &code.code, &theme.syntax, 0)
    } else {
        Rc::from([])
    };

    let title_font = TextStyle::new(12.5, 600.0).lh(18.0);
    let tag_font = TextStyle::new(11.0, 600.0).lh(14.0);
    let code_font = TextStyle::new(13.0, 400.0).lh(20.0).mono();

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
    }
    header = header.child(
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

    let mut body = col().key(format!("code-body-{id}")).w_full().py(8.0);
    let total_lines = if code.code.is_empty() {
        0
    } else {
        code.code.split('\n').count()
    };
    let clip_at = code.max_lines.filter(|&max_lines| total_lines > max_lines);
    let expanded = s.blocks.code_expanded(id);
    let visible_lines = clip_at.map_or(
        total_lines,
        |max_lines| {
            if expanded { total_lines } else { max_lines }
        },
    );
    if total_lines > 0 {
        let lines: Vec<&str> = code.code.split('\n').collect();
        let last = visible_lines.saturating_sub(1);
        let mut offset = 0usize;
        for (index, line) in lines.iter().take(visible_lines).enumerate() {
            let line_no = index + 1;
            let line_start = offset;
            let line_end = line_start + line.len();
            offset = line_end + 1;
            let highlighted = code.is_highlighted(line_no);

            let mut spans = Vec::new();
            if !all_spans.is_empty() && !line.is_empty() {
                for span in all_spans.iter() {
                    let start = (span.start as usize).max(line_start);
                    let end = (span.end as usize).min(line_end);
                    if start < end {
                        let mut local = span.clone();
                        local.start = (start - line_start) as u32;
                        local.end = (end - line_start) as u32;
                        spans.push(local);
                    }
                }
            }
            let shown = if line.is_empty() { " " } else { line };
            let line_text = if spans.is_empty() {
                text(shown.to_owned())
            } else {
                rich(shown.to_owned(), spans)
            }
            .key(format!("code-text-{id}-{line_no}"))
            .w_full()
            .font(code_font)
            .color(p.code_ink)
            .wrap()
            .wrap_greedy()
            .selectable(true)
            .selection_color(p.accent.alpha(0.35))
            .copy_breaks(
                if index == 0 { 2 } else { 1 },
                if index == last { 2 } else { 1 },
            );

            let mut line_row = row()
                .key(format!("code-line-{id}-{line_no}"))
                .w_full()
                .items_center()
                .px(14.0)
                .py(2.0)
                .child(line_text);
            if highlighted {
                line_row = line_row.fill(p.code_highlight);
            }
            body = body.child(line_row);
        }
    }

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
    if clip_at.is_some() {
        let label = if expanded {
            strings::CODE_COLLAPSE
        } else {
            strings::CODE_EXPAND
        };
        card = card.child(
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
                .on_press(move |s: &mut State| s.blocks.toggle_code(id))
                .child(
                    text(label)
                        .font(TextStyle::new(12.5, 700.0).lh(18.0))
                        .color(p.accent),
                ),
        );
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

/// A content-tabs block in 书房 style: optional preamble Markdown above a horizontal pill strip
/// over a white bordered panel that holds the selected section rendered as standard Markdown.
/// Selection is per-block UI state in the block view; tapping a pill never mutates the document
/// source.
fn tabs_block(s: &State, theme: &StudyTheme, id: usize, tabs: &TabsBlock) -> El {
    let p = theme.palette;
    let selected = s
        .blocks
        .active_tab(id)
        .min(tabs.sections.len().saturating_sub(1));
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
                .on_press(move |s: &mut State| s.blocks.select_tab(id, index))
        }));
    let body = tabs
        .sections
        .get(selected)
        .map(|section| markdown_chunk(&section.body, s, theme, format!("tabs-body-{id}")))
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
        ));
    }
    block.child(strip).child(panel)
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
fn fold_block(s: &State, theme: &StudyTheme, id: usize, fold: &FoldBlock) -> El {
    let p = theme.palette;
    let open = s.blocks.fold_expanded(id);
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
        .on_press(move |s: &mut State| s.blocks.toggle_fold(id));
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
                    theme,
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
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    size: f32,
) -> El {
    let p = theme.palette;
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
