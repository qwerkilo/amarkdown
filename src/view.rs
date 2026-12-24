//! Top-level view dispatch and the document preview screen: 书房 top bar (back / more) over a
//! scrollable paper card that shows Rune kit's built-in Markdown rendering of the document
//! source.

use rune::{Color, Cx, El, Icon, ScrollSpec, Shadow, TextStyle, Tx, col, icon, row, text};
use rune_kit::{Markdown, MissingImage, root};

use crate::app::{SaveStatus, Screen, State};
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
    match (s.screen, s.doc.as_ref()) {
        (Screen::Preview, Some(_)) => preview(s, cx),
        (Screen::Edit, Some(_)) => crate::editor::edit(s, cx),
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
    let bottom_inset = bottom.max(cx.keyboard_inset());

    let images = s.images.clone();
    let doc = Markdown::new(s.source().to_owned())
        .key("preview-markdown")
        .style(md_style)
        .selectable(true)
        .missing_image(MissingImage::AltText)
        .images(move |src: &str| images.get(src))
        .build(&k);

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
        .pb(96.0)
        .child(
            row()
                .key("preview-meta")
                .w_full()
                .items_center()
                .justify_end()
                .pb(8.0)
                .child(save_status(s, p)),
        )
        .child(card);

    let edit_fab = fab_button(p, "edit-fab", strings::EDIT, &ICON_PENCIL, bottom_inset).on_press(
        |s: &mut State, tx: &mut Tx| {
            s.enter_edit();
            tx.focus_when_shown("source-editor", false);
        },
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
    p: StudyPalette,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    bottom_inset: f32,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .pin(None, None, Some(16.0), Some(bottom_inset + 20.0))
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
pub(crate) fn save_status(s: &State, p: StudyPalette) -> El {
    let status = s.autosave.status;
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
    if status == SaveStatus::Failed && s.is_dirty() {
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
                    s.retry_save(tx);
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
