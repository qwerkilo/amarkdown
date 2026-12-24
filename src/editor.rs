//! 书房 document edit screen: document name + autosave status top bar, a white source card with
//! the static `/` hint and monospace `TextArea`, and the bottom-right 「预览」 FAB.

use rune::{Cx, El, TextStyle, Tx, col, row, text};
use rune_kit::TextArea;

use crate::app::State;
use crate::strings;
use crate::theme::{self, StudyPalette};
use crate::view::{ICON_BACK, ICON_EYE, ICON_MORE, fab_button, round_button, save_status};

pub fn edit(s: &State, cx: &mut Cx<State>) -> El {
    // Light 书房 look for v1; system dark mode is wired by the theme ticket.
    let dark = false;
    let k = theme::editor_kit(dark);
    let p = StudyPalette::for_theme(dark);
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

    let back = round_button(p, "edit-back", strings::BACK, &ICON_BACK, 20.0).on_press(
        |s: &mut State, tx: &mut Tx| {
            s.back_to_library();
            tx.scroll_to_instant_f64("library-scroll", 0.0, s.library_scroll as f64);
        },
    );

    let info = col()
        .key("edit-doc-info")
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(2.0)
        .child(
            text(s.doc_name().unwrap_or("").to_owned())
                .key("edit-doc-name")
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.ink)
                .truncate(),
        )
        .child(save_status(s, p));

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
            p,
            "edit-more",
            strings::MORE,
            &ICON_MORE,
            18.0,
        ));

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

    let source = TextArea::new(&s.editor)
        .label(strings::EDITOR_LABEL)
        .rows(16)
        .auto_grow(16, 50_000)
        .max_height(source_max_h)
        .width(None)
        .plain()
        .return_inserts_newline(true)
        .reveal_caret_on_focus(true)
        .on_edit(|s: &mut State| &mut s.editor)
        .on_change(|s: &mut State, tx: &mut Tx| s.on_editor_change(tx))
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

    let content = col()
        .key("edit-scroll")
        .role("main")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(12.0)
        .pt(4.0)
        .pb(96.0)
        .child(card);

    let preview_fab = fab_button(p, "preview-fab", strings::PREVIEW, &ICON_EYE, bottom_inset)
        .on_press(|s: &mut State, _tx: &mut Tx| s.show_preview());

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
        .child(preview_fab);

    let layer: Vec<El> = Vec::new();
    rune_kit::root(body, layer)
}
