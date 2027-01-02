//! 书房 study sheet: one dialog layer for the outline, share, settings, theme selector and
//! library forms, plus the shared app-root composition that mounts the persistent base layers
//! (search field and settings gear) under any screen's content and overlay layers.

use rune::{Cx, El};
use rune_kit::{Dialog, root};

use crate::app::{Screen, State};
use crate::frame::{
    LIB_HEADER_GAP, LIB_HEADER_PT, LIB_HEADER_PX, LIB_ROUND_BUTTON_SIZE, LIB_SEARCH_TOP,
    ScreenFrame,
};
use crate::root::FolderState;
use crate::strings;
use crate::theme::StudyTheme;
use crate::view as app_view;

/// How a study sheet sizes its height inside the available safe-area/keyboard budget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SheetHeight {
    /// Height follows the sheet's content.
    Fit,
    /// Fixed preferred height clamped to the available budget.
    Fixed(f32),
    /// At most this height, clamped to the available budget.
    Max(f32),
}

/// Dismissal callback stored by a study sheet.
type CloseHandler = Box<dyn Fn(&mut State)>;

/// Builder for a 书房 paper dialog above a dimmed scrim. Owns width/height sizing, scrim,
/// safe-area and keyboard padding, dismissal and focus-return wiring.
pub(crate) struct StudySheet {
    key: &'static str,
    title: String,
    trigger: String,
    height: SheetHeight,
    header: bool,
    close_button: bool,
    close_label: Option<&'static str>,
    body: Option<El>,
    on_close: Option<CloseHandler>,
}

impl StudySheet {
    /// Creates a sheet with no built-in header or close button; `trigger` receives focus when
    /// the sheet closes.
    pub(crate) fn new(
        key: &'static str,
        title: impl Into<String>,
        trigger: impl Into<String>,
    ) -> Self {
        Self {
            key,
            title: title.into(),
            trigger: trigger.into(),
            height: SheetHeight::Fit,
            header: false,
            close_button: false,
            close_label: None,
            body: None,
            on_close: None,
        }
    }

    /// Selects the height sizing mode.
    pub(crate) fn height(mut self, height: SheetHeight) -> Self {
        self.height = height;
        self
    }

    /// Shows the built-in title row with a labeled close button (outline sheet).
    pub(crate) fn with_header(mut self) -> Self {
        self.header = true;
        self.close_button = true;
        self.close_label = Some(strings::CLOSE);
        self
    }

    /// Shows the built-in title row without a close button (library menu/form/confirm dialogs).
    pub(crate) fn with_title(mut self) -> Self {
        self.header = true;
        self
    }

    /// Sets the sheet content.
    pub(crate) fn body(mut self, body: El) -> Self {
        self.body = Some(body);
        self
    }

    /// Records the dismissal callback (Escape, scrim tap or a close button).
    pub(crate) fn on_close(mut self, on_close: impl Fn(&mut State) + 'static) -> Self {
        self.on_close = Some(Box::new(on_close));
        self
    }

    /// Builds the dialog into `layer`, padded inside the safe area and above any keyboard inset.
    pub(crate) fn show(self, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
        let Some(body) = self.body else {
            return;
        };
        let palette = theme.palette;
        let frame = ScreenFrame::read(cx);
        let [top, right, _, left] = frame.safe_area;
        let bottom_inset = frame.bottom_inset;
        let width = (frame.window.0 - 48.0).clamp(260.0, 342.0);
        let available_h = frame.available_height(32.0).max(180.0);
        let mut kit = theme.kit.clone();
        kit.c.scrim = palette.ink.alpha(0.35);
        let mut dialog = Dialog::new(self.key, self.title)
            .open(true)
            .width(width)
            .body_padded(true)
            .header(self.header)
            .close_button(self.close_button)
            .click_outside(true)
            .focus_return(self.trigger)
            .child(body);
        if let Some(label) = self.close_label {
            dialog = dialog.close_label(label);
        }
        dialog = match self.height {
            SheetHeight::Fit => dialog.fit(),
            SheetHeight::Fixed(height) => dialog.height(height.min(available_h)),
            SheetHeight::Max(height) => dialog.height(available_h.min(height)),
        };
        if let Some(on_close) = self.on_close {
            dialog = dialog.on_close(move |s: &mut State| on_close(s));
        }
        let mut dialog_layer = Vec::new();
        dialog.build(&kit, &mut dialog_layer);
        if let Some(container) = dialog_layer.pop() {
            dialog_layer.push(
                container
                    .pt(16.0 + top)
                    .pr(16.0 + right)
                    .pb(16.0 + bottom_inset)
                    .pl(16.0 + left),
            );
        }
        layer.extend(dialog_layer);
    }
}

/// Persistent search field overlay shared by every screen. It is visible and interactive only
/// on the authorized library screen, and hidden (still mounted) everywhere else so Rune retains
/// the input node safely across screen transitions.
fn search_layer(s: &State, theme: &StudyTheme, cx: &mut Cx<State>) -> El {
    let frame = ScreenFrame::read(cx);
    let [top, _, _, left] = frame.safe_area;
    let visible =
        s.library.folder_state() == FolderState::Ready && s.surface.screen() == Screen::Library;
    let width = (frame.available_width() - 2.0 * LIB_HEADER_PX).max(0.0);
    crate::library::library_search_field(s, theme)
        .pin(
            Some(left + LIB_HEADER_PX),
            Some(top + LIB_SEARCH_TOP),
            None,
            None,
        )
        .w(width)
        .hidden(!visible)
}

/// Persistent settings gear layer shared by every screen root: it is mounted across screen
/// transitions (so Rune never parks/unmounts the header control mid-transition, the same
/// pattern as the persistent search field) and is visible/interactive on the authorized
/// library screen and both folder gates (onboarding and revoked), hidden on preview/edit.
/// On the library it sits to the left of 「新建」; on a gate it is right-aligned as the sole
/// title-row action.
fn settings_gear_layer(s: &State, theme: &StudyTheme, cx: &mut Cx<State>) -> El {
    let frame = ScreenFrame::read(cx);
    let [top, right, _, _] = frame.safe_area;
    let gate =
        s.library.folder_state() != FolderState::Ready && s.surface.screen() == Screen::Library;
    let visible = gate || s.surface.screen() == Screen::Library;
    let left = if gate {
        (frame.window.0 - right - LIB_HEADER_PX - LIB_ROUND_BUTTON_SIZE).max(0.0)
    } else {
        (frame.window.0 - right - LIB_HEADER_PX - 2.0 * LIB_ROUND_BUTTON_SIZE - LIB_HEADER_GAP)
            .max(0.0)
    };
    app_view::round_button_sized(
        theme,
        "library-settings",
        strings::SETTINGS,
        &app_view::ICON_SETTINGS,
        18.0,
        LIB_ROUND_BUTTON_SIZE,
    )
    .help(strings::SETTINGS_HELP)
    .pin(Some(left), Some(top + LIB_HEADER_PT), None, None)
    .hidden(!visible)
    .on_press(|s: &mut State| s.surface.open_settings())
}

/// Wraps a screen body with the shared base layers plus any screen-specific overlay layers.
pub(crate) fn app_root(
    s: &State,
    theme: &StudyTheme,
    cx: &mut Cx<State>,
    body: El,
    add_layers: impl FnOnce(&mut Vec<El>, &mut Cx<State>),
) -> El {
    let mut layer = vec![
        search_layer(s, theme, cx),
        settings_gear_layer(s, theme, cx),
    ];
    // Document notices are normally rendered inside the preview/editor body; on the library or
    // folder gate (where an external file-manager open failure can surface) mount the same notice
    // as an app-root layer so it stays visible and non-blocking anywhere.
    if s.surface.screen() == Screen::Library
        && let Some(notice) = app_view::document_notice(s, theme, &ScreenFrame::read(cx))
    {
        layer.push(notice);
    }
    add_layers(&mut layer, cx);
    if s.surface.unsaved_prompt_open() {
        crate::view::unsaved_prompt(s, theme, cx, &mut layer);
    }
    root(body, layer)
}
