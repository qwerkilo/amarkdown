//! Ticket 15 integration tests across the theme slice and the block-level instant preview:
//! outline/stats/theme-picker transitions from an active inline edit (including pending IME
//! composition), theme application preserving the active draft, and system back flushing or
//! blocking on failed save. Assertions use only observable roles, names, visible text, geometry,
//! focus, real disk bytes and theme tokens derived from the resolved preset.

mod common;

use common::*;

use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{FontSize, MemorySettings};
use amarkdown::strings;
use amarkdown::theme::{STUDY_DARK_ID, StudyTheme, ThemeCategory, builtin_presets};
use rune::{BackGestureEvent, Runtime, TouchPhase};

fn block_textbox_text(rt: &Runtime<amarkdown::State>) -> String {
    rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn click_paragraph(rt: &mut Runtime<amarkdown::State>, ordinal: usize) {
    rt.click_by_role(
        "article",
        &strings::edit_block_label(ordinal, strings::BLOCK_PARAGRAPH),
    );
    advance(rt, 0.15);
}

fn text_color_of(rt: &Runtime<amarkdown::State>, text: &str) -> rune::Color {
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.text.as_deref() == Some(text)
                && element.text_color.is_some()
        })
        .and_then(|element| element.text_color)
        .unwrap_or_else(|| panic!("text {text:?} with a resolved text color"))
}

fn has_canvas_fill(rt: &Runtime<amarkdown::State>, color: rune::Color) -> bool {
    rt.elements().into_iter().any(|element| {
        !element.exiting
            && element.role == "group"
            && element.fill == color
            && near(element.rect[0], 0.0)
            && near(element.rect[1], 0.0)
            && near(element.rect[2], WINDOW.0)
            && near(element.rect[3], WINDOW.1)
    })
}

fn drag_picker(rt: &mut Runtime<amarkdown::State>, x: f32, from_y: f32, to_y: f32) {
    let mut t = 10.0;
    rt.touch(1, TouchPhase::Started, x, from_y, t);
    rt.frame(1.0 / 60.0);
    let steps = 12;
    for step in 1..=steps {
        let f = step as f32 / steps as f32;
        let y = from_y + (to_y - from_y) * f;
        t += 0.02;
        rt.touch(1, TouchPhase::Moved, x, y, t);
        rt.frame(1.0 / 60.0);
    }
    for _ in 0..6 {
        t += 0.02;
        rt.touch(1, TouchPhase::Moved, x, to_y, t);
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Ended, x, to_y, t);
    rt.frame(1.0 / 60.0);
    advance(rt, 0.15);
}

fn reveal_picker_card(rt: &mut Runtime<amarkdown::State>, name: &str) {
    for _ in 0..80 {
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        let card = rt
            .find_by_role("radio", name)
            .unwrap_or_else(|err| panic!("theme card {name:?}: {err}"));
        let card_bottom = card.rect[1] + card.rect[3];
        let selector_bottom = selector.rect[1] + selector.rect[3];
        let safe_top = selector.rect[1] + 64.0;
        let safe_bottom = selector_bottom - 14.0;
        if card.rect[1] >= safe_top
            && card_bottom <= safe_bottom
            && card.rect[1] >= 0.0
            && card_bottom <= WINDOW.1 + 0.5
        {
            return;
        }
        let x = selector.rect[0] + selector.rect[2] / 2.0;
        let center = selector.rect[1] + selector.rect[3] / 2.0;
        let card_center = card.rect[1] + card.rect[3] / 2.0;
        if card_center > center {
            drag_picker(rt, x, center + 100.0, center - 100.0);
        } else {
            drag_picker(rt, x, center - 100.0, center + 100.0);
        }
    }
    let card = rt
        .find_by_role("radio", name)
        .unwrap_or_else(|_| panic!("card {name:?} vanished"));
    panic!(
        "theme card {name:?} not reachable by scrolling: {:?}",
        card.rect
    );
}

#[test]
fn outline_stats_and_toc_jump_from_pending_inline_ime_commit_and_keep_draft() {
    let root = TempRoot::new("theme-instant-outline");
    let filler = "填充段落。\n\n".repeat(30);
    let source = format!("# 标题\n\n首段。\n\n{filler}## 目标\n\n尾段。\n");
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    click_paragraph(&mut rt, 2);
    assert_eq!(block_textbox_text(&rt), "首段。");
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.05);
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "首段。甲日本語");
    assert_eq!(root.read_text("long.md"), source);

    let edited = source.replace("首段。", "首段。甲日本語");
    let target_before = rt
        .find_by_role("heading", "目标")
        .expect("target heading renders")
        .rect;
    assert!(
        target_before[1] > WINDOW.1,
        "target heading starts below the viewport: {target_before:?}"
    );

    // Opening 大纲 from the active inline editor commits the pending composition so the stats
    // summary and outline entries reflect the live document source.
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = rt
        .find_by_role("dialog", strings::OUTLINE)
        .expect("outline sheet opens from instant preview");
    let expected_chars = edited.chars().count().to_string();
    let expected_stat = strings::stat_entry(strings::STATS_CHARS, &expected_chars);
    assert!(
        rt.elements().iter().any(|element| {
            !element.exiting
                && element.role == "group"
                && element.accessible_name.as_deref() == Some(expected_stat.as_str())
        }),
        "outline stats include the committed pending IME text ({expected_stat:?})"
    );
    rt.click_by_role_in(&dialog.path, "button", "目标");
    advance(&mut rt, 1.0);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let target_after = rt
        .find_by_role("heading", "目标")
        .expect("target heading still renders")
        .rect;
    assert!(
        target_after[1] >= 0.0 && target_after[1] + target_after[3] <= WINDOW.1 + 1.0,
        "outline jump brings the target heading into view: {target_after:?}"
    );

    // The jump keeps the active inline draft and the debounced autosave writes exact bytes.
    assert_eq!(block_textbox_text(&rt), "首段。甲日本語");
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("long.md"), edited);
}

#[test]
fn theme_picker_from_active_inline_draft_applies_theme_and_preserves_editing() {
    let root = TempRoot::new("theme-instant-picker");
    let source = "# 标题\n\n首段。\n\n尾段。\n";
    root.file("note.md", source);
    let store = MemorySettings::new();
    let state =
        amarkdown::State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
    let mut rt = launch_state(state, false);
    open_doc(&mut rt, "note.md");
    let preset = builtin_presets()
        .into_iter()
        .find(|preset| preset.category == ThemeCategory::Dark && preset.id != STUDY_DARK_ID)
        .expect("an upstream dark preset");
    let expected = StudyTheme::for_preset(&preset, FontSize::Standard);

    click_paragraph(&mut rt, 2);
    type_text(&mut rt, "甲");
    advance(&mut rt, 0.05);
    rt.ime(rune::Ime::Preedit("日本語".to_owned(), None, Vec::new()));
    rt.frame(0.0);
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "首段。甲日本語");
    assert_eq!(root.read_text("note.md"), source);

    // Open the theme picker directly from the preview top bar and choose an upstream dark
    // preset; the appearance switches so the selected palette applies immediately.
    tap_button(&mut rt, strings::THEME);
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    reveal_picker_card(&mut rt, &preset.name);
    tap_role(&mut rt, "radio", &preset.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(
        rt.find_by_role("button", strings::THEME)
            .expect("preview theme trigger")
            .focused,
        "theme selection returns focus to the preview theme trigger"
    );
    assert!(has_canvas_fill(&rt, expected.palette.canvas));
    assert_eq!(
        text_color_of(&rt, "首段。甲日本語"),
        expected.palette.ink,
        "live inline preview uses the selected preset ink"
    );
    assert_eq!(block_textbox_text(&rt), "首段。甲日本語");
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n首段。甲日本語\n\n尾段。\n",
        "the pending IME draft survived the picker transition and autosaved"
    );

    // Editing continues in the same active block and the draft autosaves exactly once.
    rt.focus_by_role("textbox", strings::BLOCK_EDITOR_LABEL);
    advance(&mut rt, 0.1);
    type_text(&mut rt, "续");
    advance(&mut rt, 0.05);
    assert_eq!(block_textbox_text(&rt), "首段。甲日本語续");
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        "# 标题\n\n首段。甲日本語续\n\n尾段。\n"
    );
}

#[test]
fn system_back_in_instant_preview_flushes_inline_draft_and_blocks_failed_save() {
    let root = TempRoot::new("theme-instant-back");
    let source = "# 标题\n\n正文。\n";
    root.file("note.md", source);
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");

    // System back from an active inline block commits and flushes the draft before returning.
    click_paragraph(&mut rt, 2);
    type_text(&mut rt, "一");
    assert_eq!(block_textbox_text(&rt), "正文。一");
    assert_eq!(root.read_text("note.md"), source);
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert_eq!(root.read_text("note.md"), "# 标题\n\n正文。一\n");

    // Reopen and make the provider unwritable: system back must keep the draft in place.
    open_doc(&mut rt, "note.md");
    click_paragraph(&mut rt, 2);
    local.set_writable(false);
    type_text(&mut rt, "二");
    advance(&mut rt, 0.05);
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(
        rt.find_by_role("heading", strings::LIB_TITLE).is_err(),
        "failed flush must block system back navigation"
    );
    assert_eq!(block_textbox_text(&rt), "正文。一二");
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert_eq!(root.read_text("note.md"), "# 标题\n\n正文。一\n");

    // Recover write access: retry writes the draft, and the next system back returns to library.
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.15);
    assert_eq!(root.read_text("note.md"), "# 标题\n\n正文。一二\n");
    assert!(rt.back_gesture(BackGestureEvent::Committed));
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
}
