//! 书房 document edit screen: document name + autosave status top bar, a white source card with
//! the static `/` hint and monospace `TextArea`, and the bottom-right 「预览」 FAB.

use rune::{Color, Cx, El, Icon, KeyEvent, Shadow, TextStyle, Tx, col, icon, row, text};
use rune_kit::{Placement, Popover, PopoverMetrics, TextArea, TextInput};

use crate::app::State;
use crate::frame::{
    EDIT_CONTENT_GAP, EDIT_CONTENT_VERTICAL, EDIT_HINT_HEIGHT, EDIT_HINT_LINE_HEIGHT,
    EDIT_HINT_PAD_Y, EDIT_HINT_RULE_HEIGHT, EDIT_SCROLL_PT, EDIT_TOPBAR_HEIGHT, EDIT_TOPBAR_PB,
    EDITOR_CARD_BORDER, EDITOR_CARD_BORDER_WIDTH, FAB_CLEARANCE, FIND_PANEL_EXTRA_HEIGHT,
    FIND_PANEL_PAD_Y, FIND_PANEL_ROW_GAP, FIND_PANEL_ROW_HEIGHT, FLOATING_BOTTOM_GAP,
    FLOATING_MARGIN_X, FORMAT_BAR_HEIGHT, FORMAT_BAR_PAD_Y, FORMAT_BUTTON_SIZE, PALETTE_GUTTER,
    PALETTE_VERTICAL_RESERVE, ScreenFrame, TOPBAR_PT, TOPBAR_PX,
};
use crate::palette;
use crate::strings;
use crate::theme::{self, StudyTheme};
use crate::view::{
    ICON_BACK, ICON_CHEVRON_LEFT, ICON_CHEVRON_RIGHT, ICON_CLOSE, ICON_EYE, ICON_OUTLINE,
    ICON_SAVE, ICON_SEARCH, ICON_SHARE, ICON_THEME, fab_button, outline_sheet, round_button,
    save_status, share_sheet,
};

pub fn edit(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let k = theme.editor_kit.clone();
    let p = theme.palette;
    let frame = ScreenFrame::read(cx);
    let [top, right, _, left] = frame.safe_area;
    let bottom_inset = frame.bottom_inset;
    // Height left for the TextArea inside the bounded source card: window minus safe areas and
    // the fixed chrome, minus the open find panel so the editor/card reflow instead of clipping.
    let find_panel_extra = if s.index.find_panel_open() {
        FIND_PANEL_EXTRA_HEIGHT
    } else {
        0.0
    };
    let line_height = theme.editor_line_height();
    let chrome_reserve = EDIT_TOPBAR_HEIGHT
        + FORMAT_BAR_HEIGHT
        + EDIT_CONTENT_VERTICAL
        + EDIT_HINT_HEIGHT
        + EDIT_HINT_RULE_HEIGHT
        + EDITOR_CARD_BORDER
        + 2.0 * theme::EDITOR_TEXT_PADDING
        + find_panel_extra;
    let source_max_h = frame.available_height(chrome_reserve).max(line_height);
    // Keep the auto-grow minimum rows inside the available height so short viewports (for
    // example with the find panel open or a larger document font) reflow instead of overflowing
    // the card.
    let editor_min_rows = ((source_max_h / line_height).floor() as usize).clamp(1, 16);

    let back = round_button(theme, "edit-back", strings::BACK, &ICON_BACK, 20.0).on_press(
        |s: &mut State, tx: &mut Tx| {
            s.back_to_library(tx);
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
        .px(TOPBAR_PX)
        .pt(TOPBAR_PT)
        .pb(EDIT_TOPBAR_PB)
        .child(back)
        .child(info)
        .child(
            round_button(theme, "edit-save", strings::SAVE, &ICON_SAVE, 18.0)
                .help(strings::SAVE_HELP)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.save_document(tx);
                }),
        )
        .child(
            round_button(theme, "edit-find", strings::FIND, &ICON_SEARCH, 18.0)
                .on_press(|s: &mut State, tx: &mut Tx| s.open_find(tx)),
        )
        .child(
            round_button(theme, "edit-outline", strings::OUTLINE, &ICON_OUTLINE, 18.0)
                .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_outline()),
        )
        .child(
            round_button(theme, "edit-theme", strings::THEME, &ICON_THEME, 18.0)
                .help(strings::SETTINGS_THEME_HELP)
                .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_theme_selector()),
        )
        .child(
            round_button(theme, "edit-share", strings::SHARE, &ICON_SHARE, 18.0)
                .help(strings::SHARE_HELP)
                .on_press(|s: &mut State, _tx: &mut Tx| s.surface.open_share_sheet()),
        );

    let hint = row()
        .key("editor-hint")
        .w_full()
        .items_center()
        .gap(7.0)
        .px(14.0)
        .py(EDIT_HINT_PAD_Y)
        .child(
            text(strings::EDIT_HINT_SLASH)
                .key("editor-hint-slash")
                .font(TextStyle::new(11.0, 600.0).lh(15.0).mono())
                .color(p.ink),
        )
        .child(
            text(strings::EDIT_HINT)
                .key("editor-hint-text")
                .font(TextStyle::new(11.5, 400.0).lh(EDIT_HINT_LINE_HEIGHT))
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
        .border(EDITOR_CARD_BORDER_WIDTH, p.border)
        .clip_rounded(18.0)
        .child(hint)
        .child(
            row()
                .key("editor-hint-rule")
                .w_full()
                .h(EDIT_HINT_RULE_HEIGHT)
                .fill(p.border),
        )
        .child(source);

    let error_banner = image_error_banner(s, theme);

    let mut content = col()
        .key("edit-scroll")
        .role("main")
        .label(strings::EDIT_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(12.0)
        .pt(EDIT_SCROLL_PT)
        .pb(FAB_CLEARANCE);
    if s.index.find_panel_open() {
        content = content.gap(EDIT_CONTENT_GAP).child(find_panel(s, theme));
    }
    if let Some(banner) = error_banner {
        content = content.gap(EDIT_CONTENT_GAP).child(banner);
    }
    let content = content.child(card);

    let preview_fab = fab_button(theme, "preview-fab", strings::PREVIEW, &ICON_EYE)
        .on_press(|s: &mut State, tx: &mut Tx| s.show_preview_action(tx));

    let mut palette_layers: Vec<El> = Vec::new();
    let slash_trigger = slash_trigger(s, theme, &frame, Some("preview-fab"), &mut palette_layers);
    let actions = row()
        .key("edit-actions")
        .pin(
            None,
            None,
            Some(FLOATING_MARGIN_X),
            Some(bottom_inset + FLOATING_BOTTOM_GAP),
        )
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
        .child(topbar)
        .child(format_toolbar(theme))
        .child(content)
        .child(actions);
    if let Some(notice) = crate::view::document_notice(s, theme, &frame) {
        body = body.child(notice);
    }

    crate::sheet::app_root(s, theme, cx, body, |layer, cx| {
        layer.extend(palette_layers);
        outline_sheet(s, theme, cx, layer);
        share_sheet(s, theme, cx, layer);
        crate::library::theme_overlays(s, theme, cx, layer);
    })
}

/// Non-blocking image-embed error banner shared by the Source editor and instant preview active
/// block surface.
pub(crate) fn image_error_banner(s: &State, theme: &StudyTheme) -> Option<El> {
    let p = theme.palette;
    s.image_session.error().map(|message| {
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
    })
}

/// Round `/` slash-palette trigger plus anchored 248pt palette popover, shared by the Source
/// editor (`anchor_key = Some("preview-fab")`) and instant preview active block. `palette_layers`
/// receives the mounted floating surface for the sheet root layer.
pub(crate) fn slash_trigger(
    s: &State,
    theme: &StudyTheme,
    frame: &ScreenFrame,
    anchor_key: Option<&'static str>,
    palette_layers: &mut Vec<El>,
) -> El {
    let p = theme.palette;
    let mut palette_kit = theme.kit.clone();
    palette_kit.popover_escape = true;
    palette_kit.radius.md = 18.0;
    palette_kit.metrics.popover = Some(PopoverMetrics {
        border_color: Some(p.border),
        ..PopoverMetrics::kit(&palette_kit)
    });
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
        .on_press(|s: &mut State| {
            if s.surface.screen() == crate::app::Screen::Preview {
                s.open_preview_slash_palette();
            } else {
                s.surface.open_palette();
            }
        });
    let palette_max_h = frame.available_height(PALETTE_VERTICAL_RESERVE).max(160.0);
    let mut builder = Popover::new("slash-palette").trigger(slash_button);
    if let Some(anchor) = anchor_key {
        builder = builder.anchor_key(anchor);
    }
    builder
        .open(s.surface.palette_open())
        .placement(Placement::TopEnd)
        .gutter(PALETTE_GUTTER)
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
        .on_close(|s: &mut State| s.surface.close_palette())
        .build(&palette_kit, palette_layers)
}

/// Selection formatting toolbar: an always-visible horizontally scrollable strip of 38pt icon
/// buttons directly below the edit top bar and inside the active block card in instant preview.
pub(crate) fn format_toolbar(theme: &StudyTheme) -> El {
    let p = theme.palette;
    let mut strip = row()
        .key("format-bar-content")
        .items_center()
        .gap(8.0)
        .px(14.0)
        .py(FORMAT_BAR_PAD_Y);
    for action in crate::format::ALL_ACTIONS {
        strip = strip.child(
            row()
                .key(format!("format-{}", action.key()))
                .role("button")
                .label(action.label())
                .help(action.help())
                .focusable(true)
                .press_on_return()
                .size(FORMAT_BUTTON_SIZE, FORMAT_BUTTON_SIZE)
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

/// Shared inline find & replace panel used by the Source editor below its top bar and by instant
/// preview below the preview top bar: query field with status, previous/next, `Aa` case switch and
/// close on row 1; replacement field with 替换 / 全部替换 on row 2.
pub(crate) fn find_panel(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let query_nonempty = !s.index.find_query_text().is_empty();
    let has_matches = s.index.find_has_matches();

    let query = TextInput::new(s.index.find_query_edit())
        .label(strings::FIND_QUERY_LABEL)
        .placeholder(strings::FIND_QUERY_PLACEHOLDER)
        .input_mode(rune::InputMode::Search)
        .autofocus()
        .plain()
        .width(None)
        .leading_icon(&ICON_SEARCH)
        .leading_icon_size(14.0)
        .on_edit(|s: &mut State| s.index.find_query_edit_mut())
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
                strings::find_match_status(
                    s.index.find_current_index(),
                    s.index.find_match_count(),
                ),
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
    let case_on = s.index.find_case_sensitive();
    let case_toggle = row()
        .key("find-case")
        .role("switch")
        .label(strings::FIND_CASE)
        .checked(case_on)
        .focusable(true)
        .press_on_return()
        .h(FIND_PANEL_ROW_HEIGHT)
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
        .on_press(|s: &mut State, tx: &mut Tx| s.toggle_find_case(tx));
    query_row = query_row
        .child(panel_button(
            theme,
            "find-prev",
            strings::FIND_PREV,
            !has_matches,
            |s, tx| s.find_prev(tx),
            PanelButtonContent::Icon(&ICON_CHEVRON_LEFT),
        ))
        .child(panel_button(
            theme,
            "find-next",
            strings::FIND_NEXT,
            !has_matches,
            |s, tx| s.find_next(tx),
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

    let replacement = TextInput::new(s.index.find_replacement_edit())
        .label(strings::FIND_REPLACE_LABEL)
        .placeholder(strings::FIND_REPLACE_PLACEHOLDER)
        .plain()
        .width(None)
        .on_edit(|s: &mut State| s.index.find_replacement_edit_mut())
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
        .py(FIND_PANEL_PAD_Y)
        .gap(FIND_PANEL_ROW_GAP)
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
            .size(FIND_PANEL_ROW_HEIGHT, FIND_PANEL_ROW_HEIGHT)
            .center()
            .radius(999.0)
            .fill(p.paper)
            .border(1.0, p.border),
        PanelButtonContent::Text => button
            .h(FIND_PANEL_ROW_HEIGHT)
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
