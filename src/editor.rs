//! 书房 document edit screen: document name + autosave status top bar, a white source card with
//! the static `/` hint and monospace `TextArea`, and the bottom-right 「预览」 FAB.

use rune::{Color, Cx, El, Icon, KeyEvent, Shadow, TextStyle, Tx, col, icon, row, text};
use rune_kit::{Placement, Popover, PopoverMetrics, TextArea, TextInput};

use crate::app::State;
use crate::palette;
use crate::strings;
use crate::theme::{self, StudyTheme};
use crate::view::{
    ICON_BACK, ICON_CHEVRON_LEFT, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_EYE, ICON_OUTLINE,
    ICON_SEARCH, ICON_SHARE, fab_button, outline_sheet, round_button, save_status, share_sheet,
};

/// Fixed vertical budget of the edit screen stacked above/below the source card: the top bar
/// (12 + 38 + 8), formatting toolbar (4 + 38 + 4), content padding (4 top + 96 bottom FAB
/// clearance), hint bar (9 + 16 + 9), its 1pt rule, and the card's 2pt border.
const EDIT_TOPBAR_HEIGHT: f32 = 58.0;
const FORMAT_BAR_HEIGHT: f32 = 46.0;
const EDIT_CONTENT_VERTICAL: f32 = 100.0;
const EDIT_HINT_HEIGHT: f32 = 34.0;
const EDIT_HINT_RULE_HEIGHT: f32 = 1.0;
const EDITOR_CARD_BORDER: f32 = 2.0;
/// Extra vertical space the transient copy/share notice adds above the format toolbar.
const DOCUMENT_NOTICE_EXTRA_HEIGHT: f32 = 46.0;
/// Extra vertical space the inline find panel adds above the source card when open: the content
/// gap (8pt) plus the panel's outer height (8pt py top/bottom + two 28pt single-line input rows
/// + 6pt row gap).
const FIND_PANEL_EXTRA_HEIGHT: f32 = 8.0 + 16.0 + 28.0 + 6.0 + 28.0;
/// Vertical space reserved around the slash palette bubble: 20pt FAB bottom inset + 54pt FAB +
/// 12pt gutter + 12pt top margin. The bubble scrolls inside whatever height remains.
const PALETTE_VERTICAL_RESERVE: f32 = 20.0 + 54.0 + 12.0 + 12.0;

pub fn edit(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let k = theme.editor_kit.clone();
    let p = theme.palette;
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_inset = bottom.max(cx.keyboard_inset());
    let window = cx.window_size();
    // Height left for the TextArea inside the bounded source card: window minus safe areas and
    // the fixed chrome, minus the open find panel so the editor/card reflow instead of clipping.
    let find_panel_extra = if s.find.panel_open() {
        FIND_PANEL_EXTRA_HEIGHT
    } else {
        0.0
    };
    let notice_extra = if s.document_notice.is_some() {
        DOCUMENT_NOTICE_EXTRA_HEIGHT
    } else {
        0.0
    };
    let line_height = theme.editor_line_height();
    let source_max_h = (window.1
        - top
        - bottom_inset
        - EDIT_TOPBAR_HEIGHT
        - FORMAT_BAR_HEIGHT
        - EDIT_CONTENT_VERTICAL
        - EDIT_HINT_HEIGHT
        - EDIT_HINT_RULE_HEIGHT
        - EDITOR_CARD_BORDER
        - 2.0 * theme::EDITOR_TEXT_PADDING
        - find_panel_extra
        - notice_extra)
        .max(line_height);
    // Keep the auto-grow minimum rows inside the available height so short viewports (for
    // example with the find panel open or a larger document font) reflow instead of overflowing
    // the card.
    let editor_min_rows = ((source_max_h / line_height).floor() as usize).clamp(1, 16);

    let back = round_button(theme, "edit-back", strings::BACK, &ICON_BACK, 20.0).on_press(
        |s: &mut State, tx: &mut Tx| {
            s.back_to_library();
            tx.scroll_to_instant_f64("library-scroll", 0.0, s.library.scroll() as f64);
        },
    );

    let info = col()
        .key("edit-doc-info")
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(2.0)
        .child(
            text(
                s.session
                    .doc()
                    .map(|doc| doc.name.clone())
                    .unwrap_or_default(),
            )
            .key("edit-doc-name")
            .font(TextStyle::new(13.0, 700.0).lh(18.0))
            .color(p.ink)
            .truncate(),
        )
        .child(save_status(s, theme));

    let topbar = row()
        .key("edit-topbar")
        .role("navigation")
        .label(strings::DOC_NAV)
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(14.0)
        .pt(12.0)
        .pb(8.0)
        .child(back)
        .child(info)
        .child(
            round_button(theme, "edit-find", strings::FIND, &ICON_SEARCH, 18.0)
                .on_press(|s: &mut State, tx: &mut Tx| s.open_find(tx)),
        )
        .child(
            round_button(theme, "edit-outline", strings::OUTLINE, &ICON_OUTLINE, 18.0)
                .on_press(|s: &mut State, _tx: &mut Tx| s.open_outline()),
        )
        .child(
            round_button(theme, "edit-share", strings::SHARE, &ICON_SHARE, 18.0)
                .help(strings::SHARE_HELP)
                .on_press(|s: &mut State, _tx: &mut Tx| s.open_share_sheet()),
        );

    let hint = row()
        .key("editor-hint")
        .w_full()
        .items_center()
        .gap(7.0)
        .px(14.0)
        .py(9.0)
        .child(
            text(strings::EDIT_HINT_SLASH)
                .key("editor-hint-slash")
                .font(TextStyle::new(11.0, 600.0).lh(15.0).mono())
                .color(p.ink),
        )
        .child(
            text(strings::EDIT_HINT)
                .key("editor-hint-text")
                .font(TextStyle::new(11.5, 400.0).lh(16.0))
                .color(p.muted),
        );

    let source = TextArea::new(s.session.editor())
        .label(strings::EDITOR_LABEL)
        .rows(editor_min_rows)
        .auto_grow(editor_min_rows, 50_000)
        .max_height(source_max_h)
        .width(None)
        .plain()
        .return_inserts_newline(true)
        .reveal_caret_on_focus(true)
        .on_edit(|s: &mut State| s.session.editor_mut())
        .on_change(|s: &mut State, tx: &mut Tx| s.on_editor_change(tx))
        .on_input_paste(
            |s: &mut State, content: &rune::ClipboardContent, tx: &mut Tx| {
                s.on_editor_paste(content, tx)
            },
        )
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| s.on_editor_key_preview(ev, tx))
        .build(&k)
        .key("source-editor");

    let card = col()
        .key("editor-card")
        .role("region")
        .label(strings::EDIT_CARD)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(p.paper)
        .radius(18.0)
        .border(1.0, p.border)
        .clip_rounded(18.0)
        .child(hint)
        .child(row().key("editor-hint-rule").w_full().h(1.0).fill(p.border))
        .child(source);

    let error_banner = s.image_session.error().map(|message| {
        row()
            .key("image-error")
            .role("alert")
            .label(message)
            .w_full()
            .items_center()
            .px(12.0)
            .py(9.0)
            .radius(12.0)
            .fill(p.accent_surface)
            .border(1.0, p.accent)
            .child(
                text(message)
                    .key("image-error-text")
                    .grow(1.0)
                    .min_w(0.0)
                    .font(TextStyle::new(12.0, 600.0).lh(17.0))
                    .color(p.ink)
                    .wrap(),
            )
    });

    let mut content = col()
        .key("edit-scroll")
        .role("main")
        .label(strings::EDIT_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(12.0)
        .pt(4.0)
        .pb(96.0);
    if s.find.panel_open() {
        content = content.gap(8.0).child(find_panel(s, theme));
    }
    if let Some(banner) = error_banner {
        content = content.gap(8.0).child(banner);
    }
    let content = content.child(card);

    let preview_fab = fab_button(theme, "preview-fab", strings::PREVIEW, &ICON_EYE)
        .on_press(|s: &mut State, _tx: &mut Tx| s.show_preview());

    let mut palette_kit = theme.kit.clone();
    palette_kit.popover_escape = true;
    palette_kit.radius.md = 18.0;
    palette_kit.metrics.popover = Some(PopoverMetrics {
        border_color: Some(p.border),
        ..PopoverMetrics::kit(&palette_kit)
    });
    let mut layer: Vec<El> = crate::library::base_layers(s, theme, cx);
    let slash_button = row()
        .key("slash-button")
        .role("button")
        .label(strings::PALETTE_OPEN)
        .focusable(true)
        .press_on_return()
        .size(46.0, 46.0)
        .center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .box_shadow(Shadow {
            x: 0.0,
            y: 4.0,
            blur: 12.0,
            spread: 0.0,
            color: Color::BLACK.alpha(0.18),
            inset: false,
        })
        .child(
            text(strings::EDIT_HINT_SLASH)
                .key("slash-button-glyph")
                .font(TextStyle::new(19.0, 500.0).lh(24.0).mono())
                .color(p.ink),
        )
        .on_press(|s: &mut State| s.open_palette());
    let palette_max_h = (window.1 - top - bottom_inset - PALETTE_VERTICAL_RESERVE).max(160.0);
    let slash_trigger = Popover::new("slash-palette")
        .trigger(slash_button)
        .anchor_key("preview-fab")
        .open(s.palette_open)
        .placement(Placement::TopEnd)
        .gutter(12.0)
        .width(248.0)
        .padding(0.0)
        .label(strings::PALETTE_TITLE)
        .close_on_escape(true)
        .focus_return(false)
        .surface_fill(p.paper)
        .shadows(vec![Shadow {
            x: 0.0,
            y: 8.0,
            blur: 24.0,
            spread: 0.0,
            color: Color::BLACK.alpha(0.18),
            inset: false,
        }])
        .child(palette::body(theme, palette_max_h))
        .on_close(|s: &mut State| s.close_palette())
        .build(&palette_kit, &mut layer);
    let actions = row()
        .key("edit-actions")
        .pin(None, None, Some(16.0), Some(bottom_inset + 20.0))
        .items_center()
        .gap(12.0)
        .child(slash_trigger)
        .child(preview_fab);

    let mut body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left)
        .child(topbar);
    if let Some(notice) = crate::view::document_notice(s, theme) {
        body = body.child(row().w_full().px(12.0).pt(6.0).child(notice));
    }
    let body = body
        .child(format_toolbar(theme))
        .child(content)
        .child(actions);

    outline_sheet(s, theme, &mut layer);
    share_sheet(
        s,
        theme,
        window,
        [top, right, bottom, left],
        bottom_inset,
        &mut layer,
    );
    rune_kit::root(body, layer)
}

/// Selection formatting toolbar: an always-visible horizontally scrollable strip of 38pt icon
/// buttons directly below the edit top bar.
fn format_toolbar(theme: &StudyTheme) -> El {
    let p = theme.palette;
    let mut strip = row()
        .key("format-bar-content")
        .items_center()
        .gap(8.0)
        .px(14.0)
        .py(4.0);
    for action in crate::format::ALL_ACTIONS {
        strip = strip.child(
            row()
                .key(format!("format-{}", action.key()))
                .role("button")
                .label(action.label())
                .help(action.help())
                .focusable(true)
                .press_on_return()
                .size(38.0, 38.0)
                .center()
                .radius(12.0)
                .fill(p.paper)
                .border(1.0, p.border)
                .child(icon(action.icon(), 18.0).color(p.ink))
                .on_press(move |s: &mut State, tx: &mut Tx| s.apply_format(action, tx)),
        );
    }
    col()
        .key("format-bar")
        .role("toolbar")
        .label(strings::FORMAT_BAR)
        .w_full()
        .h(FORMAT_BAR_HEIGHT)
        .scroll_x()
        .scroll_edge_fade(12.0)
        .child(strip)
}

/// Inline find & replace panel below the edit top bar: query field with status, previous/next,
/// `Aa` case switch and close on row 1; replacement field with 替换 / 全部替换 on row 2.
fn find_panel(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let query_nonempty = !s.find.query_text().is_empty();
    let has_matches = !s.find.matches().is_empty();

    let query = TextInput::new(s.find.query_edit())
        .label(strings::FIND_QUERY_LABEL)
        .placeholder(strings::FIND_QUERY_PLACEHOLDER)
        .input_mode(rune::InputMode::Search)
        .autofocus()
        .plain()
        .width(None)
        .leading_icon(&ICON_SEARCH)
        .leading_icon_size(14.0)
        .on_edit(|s: &mut State| s.find.query_mut())
        .on_change(|s: &mut State, tx: &mut Tx| s.on_find_query_change(tx))
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| s.on_find_query_key(ev, tx))
        .build(&theme.kit)
        .key("find-query")
        .grow(1.0)
        .shrink()
        .min_w(0.0);

    let mut query_row = row()
        .key("find-row-query")
        .w_full()
        .items_center()
        .gap(4.0)
        .child(query);
    if query_nonempty {
        let (status_text, no_match) = if has_matches {
            (
                strings::find_match_status(s.find.current_index(), s.find.matches().len()),
                false,
            )
        } else {
            (strings::FIND_NO_MATCHES.to_owned(), true)
        };
        query_row = query_row.child(
            row()
                .key("find-status")
                .role("status")
                .label(status_text.clone())
                .px(3.0)
                .center_y()
                .child(
                    text(status_text)
                        .key("find-status-text")
                        .font(TextStyle::new(11.0, 600.0).lh(15.0))
                        .color(if no_match { p.muted } else { p.accent })
                        .nowrap(),
                ),
        );
    }
    let case_on = s.find.case_sensitive();
    let case_toggle = row()
        .key("find-case")
        .role("switch")
        .label(strings::FIND_CASE)
        .checked(case_on)
        .focusable(true)
        .press_on_return()
        .h(28.0)
        .px(7.0)
        .center()
        .radius(8.0)
        .fill(if case_on { p.accent_surface } else { p.paper })
        .border(1.0, if case_on { p.accent } else { p.border })
        .child(
            text(strings::FIND_CASE_GLYPH)
                .font(TextStyle::new(11.5, 700.0).lh(15.0))
                .color(if case_on { p.accent } else { p.ink }),
        )
        .on_press(|s: &mut State, _tx: &mut Tx| s.toggle_find_case());
    query_row = query_row
        .child(panel_button(
            theme,
            "find-prev",
            strings::FIND_PREV,
            !has_matches,
            |s, _tx| s.find_prev(),
            PanelButtonContent::Icon(&ICON_CHEVRON_LEFT),
        ))
        .child(panel_button(
            theme,
            "find-next",
            strings::FIND_NEXT,
            !has_matches,
            |s, _tx| s.find_next(),
            PanelButtonContent::Icon(&ICON_CHEVRON_RIGHT),
        ))
        .child(case_toggle)
        .child(panel_button(
            theme,
            "find-close",
            strings::FIND_CLOSE,
            false,
            |s, tx| s.close_find(tx),
            PanelButtonContent::Icon(&ICON_CLOSE),
        ));

    let replacement = TextInput::new(s.find.replacement_edit())
        .label(strings::FIND_REPLACE_LABEL)
        .placeholder(strings::FIND_REPLACE_PLACEHOLDER)
        .plain()
        .width(None)
        .on_edit(|s: &mut State| s.find.replacement_mut())
        .on_change(|_s: &mut State, _tx: &mut Tx| {})
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| s.on_find_panel_key(ev, tx))
        .build(&theme.kit)
        .key("find-replace-input")
        .grow(1.0)
        .shrink()
        .min_w(0.0);
    let replace_row = row()
        .key("find-row-replace")
        .w_full()
        .items_center()
        .gap(4.0)
        .child(replacement)
        .child(panel_button(
            theme,
            "find-replace",
            strings::FIND_REPLACE,
            !has_matches,
            |s, tx| s.replace_find_current(tx),
            PanelButtonContent::Text,
        ))
        .child(panel_button(
            theme,
            "find-replace-all",
            strings::FIND_REPLACE_ALL,
            !has_matches,
            |s, tx| s.replace_find_all(tx),
            PanelButtonContent::Text,
        ));

    col()
        .key("find-panel")
        .role("search")
        .label(strings::FIND_TITLE)
        .w_full()
        .fill(p.paper)
        .border(1.0, p.border)
        .radius(14.0)
        .px(10.0)
        .py(8.0)
        .gap(6.0)
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| s.on_find_panel_key(ev, tx))
        .child(query_row)
        .child(replace_row)
}

#[derive(Clone, Copy)]
enum PanelButtonContent {
    Icon(&'static Icon),
    /// Uses the button's accessible label as its visible text.
    Text,
}

/// Shared inline find-panel button: icon buttons are compact round paper controls; text buttons
/// are accent-tinted pills. Disabled buttons stay named and marked disabled but unfocusable.
fn panel_button(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    disabled: bool,
    on_press: fn(&mut State, &mut Tx),
    content: PanelButtonContent,
) -> El {
    let p = theme.palette;
    let mut button = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(!disabled)
        .disabled(disabled)
        .press_on_return();
    button = match content {
        PanelButtonContent::Icon(_) => button
            .size(28.0, 28.0)
            .center()
            .radius(999.0)
            .fill(p.paper)
            .border(1.0, p.border),
        PanelButtonContent::Text => button
            .h(28.0)
            .px(8.0)
            .center()
            .radius(8.0)
            .fill(if disabled { p.paper } else { p.accent_surface })
            .border(1.0, if disabled { p.border } else { p.accent }),
    };
    button = match content {
        PanelButtonContent::Icon(glyph) => {
            button.child(icon(glyph, 15.0).color(if disabled { p.muted } else { p.ink }))
        }
        PanelButtonContent::Text => button.child(
            text(label)
                .font(TextStyle::new(11.5, 700.0).lh(15.0))
                .color(if disabled { p.muted } else { p.accent })
                .nowrap(),
        ),
    };
    if !disabled {
        button = button.on_press(on_press);
    }
    button
}
