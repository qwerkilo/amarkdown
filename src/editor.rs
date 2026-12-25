//! 书房 document edit screen: document name + autosave status top bar, a white source card with
//! the static `/` hint and monospace `TextArea`, and the bottom-right 「预览」 FAB.

use rune::{Color, Cx, El, KeyEvent, Shadow, TextStyle, Tx, col, row, text};
use rune_kit::{Placement, Popover, PopoverMetrics, TextArea};

use crate::app::State;
use crate::palette;
use crate::strings;
use crate::theme::{self, StudyTheme};
use crate::view::{
    ICON_BACK, ICON_EYE, ICON_OUTLINE, ICON_SEARCH, fab_button, outline_sheet, round_button,
    save_status,
};

pub fn edit(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let k = theme.editor_kit.clone();
    let p = theme.palette;
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_inset = bottom.max(cx.keyboard_inset());
    // Height left for the TextArea inside the bounded source card: window minus safe areas,
    // top bar (12 + 38 + 8), content padding (4 top + 96 bottom FAB clearance), hint bar
    // (9 + 16 + 9), its 1pt rule, the 2pt card border and the TextArea's own padding.
    let source_max_h = (cx.window_size().1
        - top
        - bottom_inset
        - 58.0
        - 100.0
        - 34.0
        - 1.0
        - 2.0
        - 2.0 * theme::EDITOR_TEXT_PADDING)
        .max(80.0);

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
        .child(round_button(
            theme,
            "edit-find",
            strings::FIND,
            &ICON_SEARCH,
            18.0,
        ))
        .child(
            round_button(
                theme,
                "edit-outline",
                strings::OUTLINE,
                &ICON_OUTLINE,
                18.0,
            )
            .on_press(|s: &mut State, _tx: &mut Tx| s.open_outline()),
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
        .rows(16)
        .auto_grow(16, 50_000)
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
    let mut layer: Vec<El> = Vec::new();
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
        .child(palette::body(theme))
        .on_close(|s: &mut State| s.close_palette())
        .build(&palette_kit, &mut layer);
    let actions = row()
        .key("edit-actions")
        .pin(None, None, Some(16.0), Some(bottom_inset + 20.0))
        .items_center()
        .gap(12.0)
        .child(slash_trigger)
        .child(preview_fab);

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
        .child(actions);

    outline_sheet(s, theme, &mut layer);
    rune_kit::root(body, layer)
}
