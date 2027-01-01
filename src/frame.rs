//! Resolved screen frame and the fixed 书房 chrome metrics shared by the screen builders and
//! their height budgets.

use rune::Cx;

/// Resolved window size, safe-area insets and keyboard-adjusted bottom inset for one rendered
/// frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScreenFrame {
    /// Window size in points.
    pub window: (f32, f32),
    /// Safe-area insets `[top, right, bottom, left]` in points.
    pub safe_area: [f32; 4],
    /// Bottom inset: the larger of the safe-area bottom and the software keyboard inset.
    pub bottom_inset: f32,
}

impl ScreenFrame {
    /// Reads the current window size, safe-area insets and keyboard-adjusted bottom inset.
    pub(crate) fn read<S>(cx: &mut Cx<S>) -> Self {
        let safe_area = cx.safe_area();
        Self {
            window: cx.window_size(),
            safe_area,
            bottom_inset: safe_area[2].max(cx.keyboard_inset()),
        }
    }

    /// Width inside the horizontal safe area.
    pub(crate) fn available_width(&self) -> f32 {
        (self.window.0 - self.safe_area[3] - self.safe_area[1]).max(0.0)
    }

    /// Height inside the vertical safe area and above the keyboard inset, after reserving
    /// `reserve` points for chrome.
    pub(crate) fn available_height(&self, reserve: f32) -> f32 {
        (self.window.1 - self.safe_area[0] - self.bottom_inset - reserve).max(0.0)
    }
}

/// Shared 38pt header button size used by the top bars and height budgets.
pub(crate) const ROUND_BUTTON_SIZE: f32 = 38.0;
/// Android 48dp touch-target size used by library header and row controls.
pub(crate) const LIB_ROUND_BUTTON_SIZE: f32 = 48.0;
/// Horizontal padding of the preview/edit top bars.
pub(crate) const TOPBAR_PX: f32 = 14.0;
/// Top padding of the preview/edit top bars.
pub(crate) const TOPBAR_PT: f32 = 12.0;
/// Height of the bottom-right primary FAB.
pub(crate) const FAB_HEIGHT: f32 = 54.0;
/// Right margin of bottom-right floating controls.
pub(crate) const FLOATING_MARGIN_X: f32 = 16.0;
/// Bottom gap of floating controls and the document notice above the safe area / keyboard inset.
pub(crate) const FLOATING_BOTTOM_GAP: f32 = 20.0;
/// Bottom clearance reserved in scrolling document content for the FAB slots.
pub(crate) const FAB_CLEARANCE: f32 = 96.0;
/// Left offset of the document notice from the safe-area edge.
pub(crate) const NOTICE_LEFT_GAP: f32 = 12.0;

/// Bottom padding of the edit top bar; with `TOPBAR_PT` and the round buttons it fixes the top
/// bar height used by the source-card budget.
pub(crate) const EDIT_TOPBAR_PB: f32 = 8.0;
/// Fixed height of the edit top bar (12 + 38 + 8).
pub(crate) const EDIT_TOPBAR_HEIGHT: f32 = TOPBAR_PT + ROUND_BUTTON_SIZE + EDIT_TOPBAR_PB;
/// Edge length of a selection format-toolbar button.
pub(crate) const FORMAT_BUTTON_SIZE: f32 = 38.0;
/// Vertical padding of the format-toolbar strip.
pub(crate) const FORMAT_BAR_PAD_Y: f32 = 4.0;
/// Fixed height of the format toolbar (4 + 38 + 4).
pub(crate) const FORMAT_BAR_HEIGHT: f32 = FORMAT_BUTTON_SIZE + 2.0 * FORMAT_BAR_PAD_Y;
/// Top padding of the edit screen's scrolling content.
pub(crate) const EDIT_SCROLL_PT: f32 = 4.0;
/// Vertical chrome the edit content adds around the card (4 top + 96 bottom FAB clearance).
pub(crate) const EDIT_CONTENT_VERTICAL: f32 = EDIT_SCROLL_PT + FAB_CLEARANCE;
/// Vertical padding of the static `/` hint bar.
pub(crate) const EDIT_HINT_PAD_Y: f32 = 9.0;
/// Line height of the hint copy (taller than the slash glyph, so it fixes the hint row height).
pub(crate) const EDIT_HINT_LINE_HEIGHT: f32 = 16.0;
/// Fixed height of the hint bar (9 + 16 + 9).
pub(crate) const EDIT_HINT_HEIGHT: f32 = EDIT_HINT_LINE_HEIGHT + 2.0 * EDIT_HINT_PAD_Y;
/// Height of the hairline separating the hint from the source area.
pub(crate) const EDIT_HINT_RULE_HEIGHT: f32 = 1.0;
/// Hairline border width of the editor source card.
pub(crate) const EDITOR_CARD_BORDER_WIDTH: f32 = 1.0;
/// Top plus bottom border of the editor source card.
pub(crate) const EDITOR_CARD_BORDER: f32 = 2.0 * EDITOR_CARD_BORDER_WIDTH;
/// Vertical gap between stacked edit-screen content children (find panel, error banner).
pub(crate) const EDIT_CONTENT_GAP: f32 = 8.0;
/// Vertical padding of the inline find panel.
pub(crate) const FIND_PANEL_PAD_Y: f32 = 8.0;
/// Height of one find-panel row (inputs, toggle and panel buttons).
pub(crate) const FIND_PANEL_ROW_HEIGHT: f32 = 28.0;
/// Gap between the two find-panel rows.
pub(crate) const FIND_PANEL_ROW_GAP: f32 = 6.0;
/// Extra vertical space the find panel adds above the source card: content gap (8) + panel outer
/// height (8pt py top/bottom + two 28pt rows + 6pt row gap).
pub(crate) const FIND_PANEL_EXTRA_HEIGHT: f32 =
    EDIT_CONTENT_GAP + 2.0 * FIND_PANEL_PAD_Y + 2.0 * FIND_PANEL_ROW_HEIGHT + FIND_PANEL_ROW_GAP;
/// Gutter between the slash palette bubble and its anchor.
pub(crate) const PALETTE_GUTTER: f32 = 12.0;
/// Top margin reserved above the slash palette bubble.
pub(crate) const PALETTE_TOP_MARGIN: f32 = 12.0;
/// Vertical space reserved around the slash palette bubble: 20pt FAB bottom gap + 54pt FAB +
/// 12pt gutter + 12pt top margin.
pub(crate) const PALETTE_VERTICAL_RESERVE: f32 =
    FLOATING_BOTTOM_GAP + FAB_HEIGHT + PALETTE_GUTTER + PALETTE_TOP_MARGIN;

/// Horizontal padding of the library header builder and persistent search field.
pub(crate) const LIB_HEADER_PX: f32 = 18.0;
/// Top padding of the library header builder and settings gear layer.
pub(crate) const LIB_HEADER_PT: f32 = 18.0;
/// Bottom padding of the library header and gap between its rows.
pub(crate) const LIB_HEADER_GAP: f32 = 8.0;
/// Height of the library title row (matches the 48dp round header buttons).
pub(crate) const LIB_TITLE_ROW_HEIGHT: f32 = LIB_ROUND_BUTTON_SIZE;
/// Height of the library path-pill row (48dp touch target).
pub(crate) const LIB_PATH_ROW_HEIGHT: f32 = LIB_ROUND_BUTTON_SIZE;
/// Height of the reserved search slot in the library header (48dp touch target).
pub(crate) const LIB_SEARCH_ROW_HEIGHT: f32 = LIB_ROUND_BUTTON_SIZE;
/// Top offset of the persistent search field below the library header's top inset.
pub(crate) const LIB_SEARCH_TOP: f32 =
    LIB_HEADER_PT + LIB_TITLE_ROW_HEIGHT + LIB_HEADER_GAP + LIB_PATH_ROW_HEIGHT + LIB_HEADER_GAP;
