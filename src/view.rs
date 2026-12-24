//! Top-level view dispatch and the document preview screen: 书房 top bar (back / more) over a
//! scrollable paper card that shows Rune kit's built-in Markdown rendering of the document
//! source.

use rune::{Cx, El, Icon, ScrollSpec, Tx, col, icon, row};
use rune_kit::{Markdown, MissingImage, root};

use crate::app::{Screen, State};
use crate::library;
use crate::root::FolderState;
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

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    if s.folder_state() != FolderState::Ready {
        return library::folder_gate(s, cx);
    }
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
