//! Ticket 03 acceptance tests through the single headless app seam: the theme preset/slot model
//! resolves the active theme, the settings 「主题」 entry opens an independent grouped 书房 picker,
//! selections persist/fall back safely and the picker fits 390×844 and 360×640 with keyboard.

mod common;

use common::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::settings::{
    KEY_APPEARANCE, KEY_CUSTOM_THEMES, KEY_THEME_DARK, KEY_THEME_LIGHT, MemorySettings,
    SettingsError, SettingsStore,
};
use amarkdown::strings;
use amarkdown::theme::{
    CustomTheme, STUDY_DARK_ID, STUDY_LIGHT_ID, StudyPalette, ThemeCategory, ThemePreset,
    ThemeSyntaxPalette, builtin_preset, builtin_presets, custom_themes_to_json, study_kit,
};
use rune::{ElementInfo, Key, Runtime, TouchPhase};

fn fixture() -> TempRoot {
    let root = TempRoot::new("theme-picker");
    root.file("山间小记.md", "# 山间小记\n\n清晨出发，沿溪而行。\n");
    root
}

fn launch_with_store(
    root: &TempRoot,
    store: impl SettingsStore + 'static,
    dark: bool,
    size: (f32, f32),
) -> Runtime<State> {
    let state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
    launch_state_in(state, dark, size)
}

fn custom_theme(
    id: &str,
    name: &str,
    category: ThemeCategory,
    canvas: &str,
    paper: &str,
    ink: &str,
    accent: &str,
) -> CustomTheme {
    let mut palette = StudyPalette::for_theme(category == ThemeCategory::Dark);
    palette.canvas = color(canvas);
    palette.paper = color(paper);
    palette.ink = color(ink);
    palette.muted = color(if category == ThemeCategory::Dark {
        "#a7b4c8"
    } else {
        "#5b6478"
    });
    palette.border = color(if category == ThemeCategory::Dark {
        "#2b3a55"
    } else {
        "#c3cde0"
    });
    palette.accent = color(accent);
    palette.accent_surface = palette.paper;
    palette.on_accent = color(if category == ThemeCategory::Dark {
        "#06121f"
    } else {
        "#ffffff"
    });
    palette.code_bg = color(if category == ThemeCategory::Dark {
        "#070c16"
    } else {
        "#15213a"
    });
    let syntax = ThemeSyntaxPalette::from_kit(&study_kit(true));
    CustomTheme::new(id, name, category, palette, syntax)
}

fn aurora_light() -> CustomTheme {
    custom_theme(
        "custom:aurora",
        "极光",
        ThemeCategory::Light,
        "#dbe4ff",
        "#f6f8ff",
        "#18213a",
        "#1d4ed8",
    )
}

fn midnight_dark() -> CustomTheme {
    custom_theme(
        "custom:midnight",
        "夜岚",
        ThemeCategory::Dark,
        "#0b1220",
        "#111b2e",
        "#e6edf7",
        "#38bdf8",
    )
}

fn seeded_themes(themes: &[CustomTheme]) -> MemorySettings {
    let store = MemorySettings::new();
    store
        .set(KEY_CUSTOM_THEMES, &custom_themes_to_json(themes))
        .unwrap();
    store
}

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    a11y_states_for(rt, role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|value| value == state)
}

fn assert_checked(rt: &Runtime<State>, name: &str, checked: bool) {
    let state = if checked { "checked" } else { "unchecked" };
    assert!(
        states_has(rt, "radio-button", name, state),
        "theme card {name:?} should be {state}"
    );
}

fn open_settings(rt: &mut Runtime<State>) {
    tap_button(rt, strings::SETTINGS);
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_ok(),
        "settings dialog should be open"
    );
}

fn open_picker(rt: &mut Runtime<State>) {
    let settings = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings dialog");
    let entry = rt
        .find_by_role_in(&settings.path, "button", strings::THEME)
        .expect("settings theme entry");
    assert!(entry.focusable, "theme entry must be keyboard focusable");
    assert_eq!(entry.accessible_name.as_deref(), Some(strings::THEME));
    assert_eq!(entry.help.as_deref(), Some(strings::SETTINGS_THEME_HELP));
    rt.click(&entry.path);
    advance(rt, 0.35);
    assert!(
        rt.find_by_role("dialog", strings::THEME).is_ok(),
        "theme selector should open as an independent sheet"
    );
}

/// Controlled slow drag on the open theme selector without fling momentum.
fn drag_picker(rt: &mut Runtime<State>, x: f32, from_y: f32, to_y: f32) {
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

/// Scrolls the open theme selector until the named card is inside its visible clip area.
fn reveal_picker_card(rt: &mut Runtime<State>, name: &str, viewport: (f32, f32)) {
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
            && card_bottom <= viewport.1 + 0.5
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
    let selector = rt.find_by_role("dialog", strings::THEME).expect("selector");
    let card = rt
        .find_by_role("radio", name)
        .unwrap_or_else(|_| panic!("card vanished"));
    panic!(
        "theme card {name:?} not reachable by scrolling: card={:?} selector={:?} viewport={viewport:?}",
        card.rect, selector.rect
    );
}

fn assert_entry_focused(rt: &Runtime<State>, what: &str) {
    let entry = rt
        .find_by_role("button", strings::THEME)
        .unwrap_or_else(|err| panic!("{what}: theme entry after selector close: {err}"));
    assert!(entry.focused, "{what}: focus returns to theme entry");
}

fn assert_canvas_fill(
    rt: &Runtime<State>,
    palette: &StudyPalette,
    viewport: (f32, f32),
    what: &str,
) {
    let found = rt.elements().into_iter().any(|element| {
        !element.exiting
            && element.role == "group"
            && element.fill == palette.canvas
            && near(element.rect[0], 0.0)
            && near(element.rect[1], 0.0)
            && near(element.rect[2], viewport.0)
            && near(element.rect[3], viewport.1)
    });
    assert!(
        found,
        "{what}: app canvas group is not filled with palette.canvas"
    );
}

fn assert_settings_palette(
    rt: &Runtime<State>,
    palette: &StudyPalette,
    viewport: (f32, f32),
    what: &str,
) {
    assert_canvas_fill(rt, palette, viewport, what);
    let dialog = rt
        .find_by_role("dialog", strings::SETTINGS)
        .unwrap_or_else(|err| panic!("{what}: settings dialog: {err}"));
    assert_eq!(dialog.fill, palette.paper, "{what}: settings dialog paper");
    let heading = rt
        .find_by_role_in(&dialog.path, "heading", strings::SETTINGS)
        .expect("settings heading");
    assert_eq!(
        heading.text_color,
        Some(palette.ink),
        "{what}: settings heading ink"
    );
}

fn assert_library_palette(
    rt: &Runtime<State>,
    palette: &StudyPalette,
    viewport: (f32, f32),
    what: &str,
) {
    assert_canvas_fill(rt, palette, viewport, what);
    let title = rt
        .find_by_role("heading", strings::LIB_TITLE)
        .unwrap_or_else(|err| panic!("{what}: library title: {err}"));
    assert_eq!(title.text_color, Some(palette.ink), "{what}: title ink");
    let new = rt
        .find_by_role("button", strings::NEW)
        .unwrap_or_else(|err| panic!("{what}: new button: {err}"));
    assert_eq!(new.fill, palette.accent, "{what}: new button accent");
    let gear = rt
        .find_by_role("button", strings::SETTINGS)
        .unwrap_or_else(|err| panic!("{what}: settings gear: {err}"));
    assert_eq!(gear.fill, palette.paper, "{what}: gear paper");
    assert_eq!(
        gear.border_color,
        Some(palette.border),
        "{what}: gear border"
    );
}

fn assert_gate_palette(
    rt: &Runtime<State>,
    palette: &StudyPalette,
    title: &str,
    action: &str,
    what: &str,
) {
    assert_canvas_fill(rt, palette, WINDOW, what);
    let heading = rt
        .find_by_role("heading", title)
        .unwrap_or_else(|err| panic!("{what}: gate title: {err}"));
    assert_eq!(
        heading.text_color,
        Some(palette.ink),
        "{what}: gate title ink"
    );
    let button = rt
        .find_by_role("button", action)
        .unwrap_or_else(|err| panic!("{what}: gate action: {err}"));
    assert_eq!(button.fill, palette.accent, "{what}: gate action accent");
}

#[allow(clippy::too_many_arguments)]
fn assert_gate_cross_category_selection(
    rt: &mut Runtime<State>,
    gate_title: &str,
    gate_action: &str,
    initial_appearance: &str,
    initial_palette: &StudyPalette,
    target_name: &str,
    target_palette: &StudyPalette,
    target_appearance: &str,
    what: &str,
) {
    assert!(has_text(&rt.elements(), gate_title));
    assert_gate_palette(
        rt,
        initial_palette,
        gate_title,
        gate_action,
        &format!("{what} initial fixed appearance"),
    );
    open_settings(rt);
    assert!(
        states_has(rt, "radio-button", initial_appearance, "checked"),
        "{what}: initial appearance radio"
    );
    open_picker(rt);
    reveal_picker_card(rt, target_name, WINDOW);
    tap_role(rt, "radio", target_name);
    pump(rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_settings_palette(
        rt,
        target_palette,
        WINDOW,
        &format!("{what} selecting other-category theme applies immediately"),
    );
    assert!(
        states_has(rt, "radio-button", target_appearance, "checked"),
        "{what}: switched appearance radio"
    );
    press_escape(rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(has_text(&rt.elements(), gate_title));
    assert_gate_palette(
        rt,
        target_palette,
        gate_title,
        gate_action,
        &format!("{what} uses the selected theme"),
    );
}

#[allow(clippy::too_many_arguments)]
fn assert_gate_cross_category_restart(
    root: &TempRoot,
    store: &MemorySettings,
    folder_state: FolderState,
    system_dark: bool,
    gate_title: &str,
    gate_action: &str,
    target_name: &str,
    target_palette: &StudyPalette,
    target_appearance: &str,
    what: &str,
) {
    let (backend, _control) = TestBackend::new(root.path(), folder_state);
    let state = State::with_settings(NotesRoot::new(backend), store.clone());
    let mut rt = launch_state_in(state, system_dark, WINDOW);
    assert!(has_text(&rt.elements(), gate_title));
    assert_gate_palette(&rt, target_palette, gate_title, gate_action, what);
    open_settings(&mut rt);
    assert!(
        states_has(&rt, "radio-button", target_appearance, "checked"),
        "{what}: persisted appearance radio"
    );
    open_picker(&mut rt);
    assert_checked(&rt, target_name, true);
}

fn palette_tokens(palette: &StudyPalette) -> Vec<(&'static str, rune::Color)> {
    const NAMES: [&str; 13] = [
        "canvas",
        "paper",
        "ink",
        "muted",
        "border",
        "accent",
        "accent_surface",
        "on_accent",
        "code_bg",
        "code_ink",
        "code_muted",
        "code_highlight",
        "diff_removed",
    ];
    NAMES.into_iter().zip(palette.token_colors()).collect()
}

fn assert_theme_card(rt: &Runtime<State>, preset: &ThemePreset, checked: bool, what: &str) {
    let card = rt
        .find_by_role("radio", &preset.name)
        .unwrap_or_else(|err| panic!("{what}: card radio: {err}"));
    assert!(card.focusable, "{what}: card focusable");
    assert_eq!(
        card.accessible_name.as_deref(),
        Some(preset.name.as_str()),
        "{what}: card accessible name"
    );
    assert_checked(rt, &preset.name, checked);
    let prefix = format!("{}/", card.path);
    let elements = rt.elements();
    let inside: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| !element.exiting && element.path.starts_with(&prefix))
        .collect();
    assert!(
        inside
            .iter()
            .any(|element| element.text.as_deref() == Some(preset.name.as_str())),
        "{what}: card shows its preset name"
    );
    let swatches: Vec<&&ElementInfo> = inside
        .iter()
        .filter(|element| {
            (element.rect[2] - 12.0).abs() < 0.01 && (element.rect[3] - 12.0).abs() < 0.01
        })
        .collect();
    assert_eq!(
        swatches.len(),
        13,
        "{what}: card renders exactly 13 palette swatches"
    );
    let tokens = palette_tokens(&preset.palette);
    for (token, color) in &tokens {
        let expected = tokens.iter().filter(|(_, other)| other == color).count();
        let actual = swatches
            .iter()
            .filter(|element| element.fill == *color)
            .count();
        assert_eq!(
            actual, expected,
            "{what}: swatch preview count for token {token} matches palette multiset"
        );
    }
    let has_check = inside
        .iter()
        .any(|element| element.text.as_deref() == Some(strings::THEME_CHECK));
    assert_eq!(
        has_check, checked,
        "{what}: check mark matches selection ({checked})"
    );
}

fn overflow_themes() -> Vec<CustomTheme> {
    let light_names = ["晨雾", "松林", "海岸", "晴空", "麦田"];
    let dark_names = ["星河", "深海", "月夜", "炭火", "紫电"];
    let mut themes = Vec::new();
    for (index, name) in light_names.into_iter().enumerate() {
        themes.push(custom_theme(
            &format!("custom:light-{index}"),
            name,
            ThemeCategory::Light,
            &format!("#e{index}e{index}f{index}"),
            &format!("#f{index}f{index}f{index}"),
            "#172033",
            "#1d4ed8",
        ));
    }
    for (index, name) in dark_names.into_iter().enumerate() {
        themes.push(custom_theme(
            &format!("custom:dark-{index}"),
            name,
            ThemeCategory::Dark,
            &format!("#0{index}1{index}2{index}"),
            &format!("#1{index}2{index}3{index}"),
            "#eef2f8",
            "#38bdf8",
        ));
    }
    themes
}

#[test]
fn settings_theme_entry_opens_grouped_study_picker_and_closes_with_focus_return() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    let selector = rt
        .find_by_role("dialog", strings::THEME)
        .expect("theme selector dialog");
    assert_eq!(selector.accessible_name.as_deref(), Some(strings::THEME));
    let title = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME)
        .expect("selector heading");
    assert_eq!(title.level, Some(2));
    let light_heading = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_LIGHT)
        .expect("light group heading");
    assert_eq!(light_heading.level, Some(3));
    let dark_heading = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_DARK)
        .expect("dark group heading");
    assert_eq!(dark_heading.level, Some(3));

    let light = ThemePreset::study(ThemeCategory::Light);
    let dark = ThemePreset::study(ThemeCategory::Dark);
    let presets = builtin_presets();
    assert_eq!(presets.len(), 52, "Study x2 + 50 upstream built-ins");
    for preset in &presets {
        let checked = preset.id == STUDY_LIGHT_ID || preset.id == STUDY_DARK_ID;
        assert_theme_card(&rt, preset, checked, "default full built-in catalog");
    }
    let selector_prefix = format!("{}/", selector.path);
    let cards: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|element| {
            !element.exiting
                && element.role == "radio"
                && element.path.starts_with(&selector_prefix)
        })
        .collect();
    assert_eq!(
        cards.len(),
        52,
        "default picker lists all 52 built-in presets in the selector"
    );
    let light_cards: Vec<&ThemePreset> = presets
        .iter()
        .filter(|preset| preset.category == ThemeCategory::Light)
        .collect();
    let dark_cards: Vec<&ThemePreset> = presets
        .iter()
        .filter(|preset| preset.category == ThemeCategory::Dark)
        .collect();
    assert_eq!((light_cards.len(), dark_cards.len()), (19, 33));
    let mut ordered = cards;
    ordered.sort_by(|a, b| {
        a.rect[1]
            .partial_cmp(&b.rect[1])
            .unwrap()
            .then_with(|| a.path.cmp(&b.path))
    });
    assert_eq!(
        ordered
            .iter()
            .map(|card| card.accessible_name.as_deref().unwrap_or(""))
            .collect::<Vec<_>>(),
        presets
            .iter()
            .map(|preset| preset.name.as_str())
            .collect::<Vec<_>>(),
        "cards appear in documented order with Study first in each category"
    );
    let light_card = rt.find_by_role("radio", &light.name).unwrap();
    let dark_card = rt.find_by_role("radio", &dark.name).unwrap();
    let last_light = light_cards.last().expect("last light card");
    let last_light_card = rt.find_by_role("radio", &last_light.name).unwrap();
    assert!(light_heading.rect[1] < light_card.rect[1]);
    assert!(
        last_light_card.rect[1] + last_light_card.rect[3] <= dark_heading.rect[1] + 0.5,
        "all light cards come before the dark group heading"
    );
    assert!(dark_heading.rect[1] < dark_card.rect[1]);
    let last_dark = dark_cards.last().expect("last dark card");
    let last_dark_card = rt.find_by_role("radio", &last_dark.name).unwrap();
    assert!(
        last_dark_card.rect[1] >= dark_card.rect[1],
        "dark group keeps documented order"
    );

    // Escape closes only the selector, keeps settings open and returns focus to the entry.
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "escape");

    // Keyboard navigation: focus the entry, Return opens, focus a card, Return selects.
    rt.focus_by_role("button", strings::THEME);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    rt.focus_by_role("radio", &dark.name);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "keyboard selection");
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(STUDY_DARK_ID));
    assert_eq!(store.get(KEY_THEME_LIGHT), None);

    // Selector close button closes only the selector and returns focus.
    open_picker(&mut rt);
    let selector = rt.find_by_role("dialog", strings::THEME).unwrap();
    let close = rt
        .find_by_role_in(&selector.path, "button", strings::CLOSE)
        .expect("selector close button");
    assert!(close.focusable);
    rt.click(&close.path);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "close button");

    // Tapping the scrim dismisses only the selector and returns focus.
    open_picker(&mut rt);
    tap_scrim(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "scrim");
}

#[test]
fn follow_system_resolves_slots_and_category_selection_applies_immediately() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "default follow-system light",
    );

    open_settings(&mut rt);
    open_picker(&mut rt);
    let selector = rt.find_by_role("dialog", strings::THEME).unwrap();
    let light_heading = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_LIGHT)
        .expect("light group heading");
    let dark_heading = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_DARK)
        .expect("dark group heading");
    for name in [strings::THEME_STUDY_LIGHT, aurora.name.as_str()] {
        let card = rt.find_by_role("radio", name).unwrap();
        assert!(
            card.rect[1] >= light_heading.rect[1] - 0.5
                && card.rect[1] + card.rect[3] <= dark_heading.rect[1] + 0.5,
            "{name} is listed in the light group"
        );
    }
    for name in [strings::THEME_STUDY_DARK, midnight.name.as_str()] {
        let card = rt.find_by_role("radio", name).unwrap();
        assert!(
            card.rect[1] >= dark_heading.rect[1] - 0.5,
            "{name} is listed in the dark group"
        );
    }
    assert_theme_card(&rt, &aurora.preset(), false, "custom light card unselected");
    assert_theme_card(
        &rt,
        &midnight.preset(),
        false,
        "custom dark card unselected",
    );

    // Selecting the active light category applies immediately and keeps follow-system.
    reveal_picker_card(&mut rt, &aurora.name, WINDOW);
    tap_role(&mut rt, "radio", &aurora.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "light selection");
    assert_settings_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "immediate light slot selection",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_SYSTEM,
        "checked"
    ));
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );
    assert_eq!(store.get(KEY_THEME_DARK), None);
    assert_eq!(store.get(KEY_APPEARANCE), None);

    open_picker(&mut rt);
    assert_checked(&rt, &aurora.name, true);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Light).name, false);
    assert_checked(&rt, &midnight.name, false);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Dark).name, true);
    // Selecting dark from the light category switches fixed appearance to dark immediately.
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_role(&mut rt, "radio", &midnight.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert_entry_focused(&rt, "dark selection while light");
    assert_settings_palette(
        &rt,
        &midnight.palette,
        WINDOW,
        "dark category selection applies immediately",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );

    // Follow-system with both stored slots still tracks the system appearance.
    let follow_store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    follow_store.set(KEY_THEME_LIGHT, &aurora.id).unwrap();
    follow_store.set(KEY_THEME_DARK, &midnight.id).unwrap();
    let mut follow = launch_with_store(&root, follow_store, false, WINDOW);
    assert_library_palette(
        &follow,
        &aurora.palette,
        WINDOW,
        "follow-system light uses light slot",
    );
    follow.set_system_dark(true);
    pump(&mut follow);
    assert_library_palette(
        &follow,
        &midnight.palette,
        WINDOW,
        "follow-system dark uses dark slot",
    );
    follow.set_system_dark(false);
    pump(&mut follow);
    assert_library_palette(
        &follow,
        &aurora.palette,
        WINDOW,
        "follow-system light restores light slot",
    );

    // Selecting a light theme while fixed dark switches appearance to fixed light.
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, strings::THEME_STUDY_LIGHT, WINDOW);
    tap_role(&mut rt, "radio", strings::THEME_STUDY_LIGHT);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "revert to study light immediately",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("light"));
    assert_eq!(store.get(KEY_THEME_LIGHT).as_deref(), Some(STUDY_LIGHT_ID));
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "fixed light ignores dark system",
    );
}

#[test]
fn selecting_other_category_theme_switches_fixed_appearance_and_applies_immediately() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    store.set(KEY_APPEARANCE, "dark").unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::dark(),
        WINDOW,
        "fixed dark uses default dark slot",
    );
    open_settings(&mut rt);

    // Active fixed-dark slot selection repaints immediately and keeps fixed dark.
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_role(&mut rt, "radio", &midnight.name);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &midnight.palette,
        WINDOW,
        "fixed dark active slot immediate",
    );
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );

    // Selecting a light preset under fixed dark switches appearance to light and applies it.
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &aurora.name, WINDOW);
    tap_role(&mut rt, "radio", &aurora.name);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "fixed dark selecting light theme applies immediately",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("light"));
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );

    rt.set_system_dark(true);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "fixed light ignores dark system",
    );

    // Selecting a dark preset under fixed light switches appearance to dark and applies it.
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, strings::THEME_STUDY_DARK, WINDOW);
    tap_role(&mut rt, "radio", strings::THEME_STUDY_DARK);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &StudyPalette::dark(),
        WINDOW,
        "fixed light selecting dark theme applies immediately",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(STUDY_DARK_ID));
}

#[test]
fn invalid_missing_and_removed_theme_slots_fall_back_to_study() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();

    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    store.set(KEY_THEME_LIGHT, "custom:ghost").unwrap();
    store.set(KEY_THEME_DARK, STUDY_LIGHT_ID).unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "missing custom theme in light slot falls back",
    );
    open_settings(&mut rt);
    open_picker(&mut rt);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Light).name, true);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Dark).name, true);
    assert_checked(&rt, &aurora.name, false);
    assert_checked(&rt, &midnight.name, false);
    press_escape(&mut rt);
    press_escape(&mut rt);
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_library_palette(
        &rt,
        &StudyPalette::dark(),
        WINDOW,
        "wrong-category dark slot falls back to study dark",
    );

    // Unknown/removed upstream-looking IDs also fall back to the matching 书房 preset.
    let unknown = MemorySettings::new();
    unknown
        .set(KEY_THEME_LIGHT, "removed-upstream-theme")
        .unwrap();
    unknown.set(KEY_THEME_DARK, "unknown-night-theme").unwrap();
    let mut rt = launch_with_store(&root, unknown, false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "unknown/removed light theme ID falls back to study light",
    );
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_library_palette(
        &rt,
        &StudyPalette::dark(),
        WINDOW,
        "unknown/removed dark theme ID falls back to study dark",
    );

    // Corrupt collection falls back to empty, so custom slot references also fall back.
    let broken = MemorySettings::new();
    broken.set(KEY_CUSTOM_THEMES, "{broken").unwrap();
    broken.set(KEY_THEME_LIGHT, &aurora.id).unwrap();
    broken.set(KEY_THEME_DARK, &midnight.id).unwrap();
    let mut rt = launch_with_store(&root, broken, false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "corrupt custom collection falls back to study light",
    );
    open_settings(&mut rt);
    open_picker(&mut rt);
    let selector = rt.find_by_role("dialog", strings::THEME).unwrap();
    let prefix = format!("{}/", selector.path);
    assert_eq!(
        rt.elements()
            .iter()
            .filter(|element| {
                !element.exiting && element.role == "radio" && element.path.starts_with(&prefix)
            })
            .count(),
        52,
        "corrupt collection exposes the 52 built-in presets"
    );
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Light).name, true);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Dark).name, true);
    let elements = rt.elements();
    assert!(!has_text(&elements, &aurora.name));
    assert!(!has_text(&elements, &midnight.name));
}

#[test]
fn selected_theme_slots_persist_across_restart_and_write_failure_keeps_memory() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    {
        let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
        open_settings(&mut rt);
        open_picker(&mut rt);
        reveal_picker_card(&mut rt, &aurora.name, WINDOW);
        tap_role(&mut rt, "radio", &aurora.name);
        pump(&mut rt);
        rt.set_system_dark(true);
        pump(&mut rt);
        open_picker(&mut rt);
        reveal_picker_card(&mut rt, &midnight.name, WINDOW);
        tap_role(&mut rt, "radio", &midnight.name);
        pump(&mut rt);
        assert_settings_palette(
            &rt,
            &midnight.palette,
            WINDOW,
            "dark slot selection before restart",
        );
    }

    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    assert_library_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "restored light slot after restart",
    );
    open_settings(&mut rt);
    open_picker(&mut rt);
    assert_checked(&rt, &aurora.name, true);
    assert_checked(&rt, &midnight.name, true);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Light).name, false);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Dark).name, false);
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &midnight.palette,
        WINDOW,
        "restored dark slot after restart",
    );

    struct FailingWrites {
        backing: MemorySettings,
    }
    impl SettingsStore for FailingWrites {
        fn get(&self, key: &str) -> Option<String> {
            self.backing.get(key)
        }
        fn set(&self, _key: &str, _value: &str) -> Result<(), SettingsError> {
            Err(SettingsError::Failed)
        }
    }
    let backing = seeded_themes(&[aurora.clone(), midnight.clone()]);
    let mut rt = launch_with_store(
        &root,
        FailingWrites {
            backing: backing.clone(),
        },
        false,
        WINDOW,
    );
    open_settings(&mut rt);
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &aurora.name, WINDOW);
    tap_role(&mut rt, "radio", &aurora.name);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "write failure keeps in-memory light slot",
    );
    assert_eq!(backing.get(KEY_THEME_LIGHT), None);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    rt.set_system_dark(true);
    pump(&mut rt);
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_role(&mut rt, "radio", &midnight.name);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &midnight.palette,
        WINDOW,
        "write failure keeps in-memory dark slot",
    );
    assert_eq!(backing.get(KEY_THEME_DARK), None);
    rt.set_system_dark(false);
    pump(&mut rt);
    assert_settings_palette(
        &rt,
        &aurora.palette,
        WINDOW,
        "light slot still in memory after failed writes",
    );
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());

    let rt = launch_with_store(&root, backing, false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "failed writes leave persisted defaults",
    );
}

struct AppearanceWriteFailureStore {
    backing: MemorySettings,
    fail_appearance: Arc<AtomicBool>,
}

impl SettingsStore for AppearanceWriteFailureStore {
    fn get(&self, key: &str) -> Option<String> {
        self.backing.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SettingsError> {
        if key == KEY_APPEARANCE && self.fail_appearance.load(Ordering::SeqCst) {
            Err(SettingsError::Failed)
        } else {
            self.backing.set(key, value)
        }
    }
}

#[test]
fn partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable()
 {
    let root = fixture();
    let backing = MemorySettings::new();
    let fail_appearance = Arc::new(AtomicBool::new(false));
    let store = AppearanceWriteFailureStore {
        backing: backing.clone(),
        fail_appearance: fail_appearance.clone(),
    };
    let mut rt = launch_with_store(&root, store, false, WINDOW);
    assert_library_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "initial follow-system light",
    );
    open_settings(&mut rt);
    tap_role(&mut rt, "radio", strings::APPEARANCE_LIGHT);
    pump(&mut rt);
    assert!(
        states_has(&rt, "radio-button", strings::APPEARANCE_LIGHT, "checked"),
        "fixed light appearance selected through settings UI"
    );
    assert_settings_palette(
        &rt,
        &StudyPalette::light(),
        WINDOW,
        "fixed light appearance applies immediately",
    );
    fail_appearance.store(true, Ordering::SeqCst);
    open_picker(&mut rt);
    let dark = builtin_presets()
        .into_iter()
        .find(|preset| preset.name == strings::THEME_AYU_DARK)
        .expect("Ayu Dark preset");
    assert_eq!(dark.category, ThemeCategory::Dark);
    reveal_picker_card(&mut rt, &dark.name, WINDOW);
    tap_role(&mut rt, "radio", &dark.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_ok(),
        "settings remains open after the partial write failure"
    );

    // The dark slot write succeeded and the in-memory appearance switch still applies immediately.
    assert_settings_palette(
        &rt,
        &dark.palette,
        WINDOW,
        "partial write failure applies the selected dark theme",
    );
    assert!(
        states_has(&rt, "radio-button", strings::APPEARANCE_DARK, "checked"),
        "in-memory fixed appearance switched to dark despite the failed write"
    );
    let notice = rt
        .find_by_role("alert", strings::THEME_WRITE_FAILED)
        .expect("non-blocking theme write failure notice");
    assert_eq!(
        notice.accessible_name.as_deref(),
        Some(strings::THEME_WRITE_FAILED)
    );
    assert!(!notice.focusable);

    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert_library_palette(
        &rt,
        &dark.palette,
        WINDOW,
        "in-memory dark appearance remains after closing settings",
    );

    // Restart on a dark system reloads the persisted dark slot, but the previously persisted
    // fixed-light appearance still wins, giving the default light slot presentation.
    let mut restarted = launch_with_store(&root, backing.clone(), true, WINDOW);
    assert_library_palette(
        &restarted,
        &StudyPalette::light(),
        WINDOW,
        "restart uses the persisted fixed-light appearance over a dark system",
    );
    open_settings(&mut restarted);
    assert!(states_has(
        &restarted,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));
    open_picker(&mut restarted);
    assert_checked(&restarted, &dark.name, true);
    assert_checked(
        &restarted,
        &ThemePreset::study(ThemeCategory::Light).name,
        true,
    );
}

#[test]
fn picker_fits_390x844_and_360x640_scrolls_to_all_cards_and_selects_by_keyboard() {
    let themes = overflow_themes();
    let last = themes.last().expect("overflow theme").clone();
    let store_template = seeded_themes(&themes);
    for (viewport, keyboard) in [
        ((390.0, 844.0), 0.0),
        ((360.0, 640.0), 0.0),
        ((390.0, 844.0), 300.0),
        ((360.0, 640.0), 240.0),
    ] {
        let root = fixture();
        let store = store_template.clone();
        let mut rt = launch_with_store(&root, store.clone(), false, viewport);
        if keyboard > 0.0 {
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.1);
        }
        let visible = (viewport.0, viewport.1 - keyboard);
        open_settings(&mut rt);
        let settings = rt.find_by_role("dialog", strings::SETTINGS).unwrap();
        assert_rect_inside_viewport(
            settings.rect,
            visible,
            &format!("settings dialog {viewport:?} keyboard {keyboard}"),
        );
        open_picker(&mut rt);
        let selector = rt.find_by_role("dialog", strings::THEME).unwrap();
        assert_rect_inside_viewport(
            selector.rect,
            visible,
            &format!("theme selector {viewport:?} keyboard {keyboard}"),
        );
        let light_heading = rt
            .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_LIGHT)
            .expect("light group heading");
        assert!(
            light_heading.rect[1] >= selector.rect[1] - 0.5
                && light_heading.rect[1] + light_heading.rect[3]
                    <= selector.rect[1] + selector.rect[3] + 0.5,
            "group heading inside selector {viewport:?} keyboard {keyboard}: {:?} in {:?}",
            light_heading.rect,
            selector.rect
        );
        let first_name = builtin_preset(STUDY_LIGHT_ID).expect("study light").name;
        let first = rt.find_by_role("radio", &first_name).expect("first card");
        let light_builtins: Vec<ThemePreset> = builtin_presets()
            .into_iter()
            .filter(|preset| preset.category == ThemeCategory::Light)
            .collect();
        let last_light = light_builtins.last().expect("last light builtin");
        let first_custom = rt
            .find_by_role("radio", "晨雾")
            .expect("first custom light");
        let last_light_card = rt
            .find_by_role("radio", &last_light.name)
            .expect("last light builtin card");
        assert!(
            last_light_card.rect[1] + last_light_card.rect[3] <= first_custom.rect[1] + 0.5,
            "custom light cards follow built-in light cards"
        );
        assert!(
            first.rect[1] >= selector.rect[1] - 0.5
                && first.rect[1] + first.rect[3] <= visible.1 + 0.5,
            "first card visible {viewport:?} keyboard {keyboard}: {:?}",
            first.rect
        );
        let dark_builtins: Vec<ThemePreset> = builtin_presets()
            .into_iter()
            .filter(|preset| preset.category == ThemeCategory::Dark)
            .collect();
        let last_dark_builtin = dark_builtins.last().expect("last dark builtin");
        let last_dark_builtin_card = rt
            .find_by_role("radio", &last_dark_builtin.name)
            .expect("last dark builtin card");
        let first_custom_dark = rt.find_by_role("radio", "星河").expect("first custom dark");
        assert!(
            last_dark_builtin_card.rect[1] + last_dark_builtin_card.rect[3]
                <= first_custom_dark.rect[1] + 0.5,
            "custom dark cards follow built-in dark cards"
        );
        // Every built-in card has geometry inside the selector width and is focusable/named.
        for preset in builtin_presets() {
            let card = rt
                .find_by_role("radio", &preset.name)
                .unwrap_or_else(|err| panic!("card {}: {err}", preset.name));
            assert!(card.focusable, "{} focusable", preset.name);
            assert_eq!(
                card.accessible_name.as_deref(),
                Some(preset.name.as_str()),
                "{} accessible name",
                preset.name
            );
            assert!(
                card.rect[0] >= selector.rect[0] - 0.5
                    && card.rect[0] + card.rect[2] <= selector.rect[0] + selector.rect[2] + 0.5,
                "{} card fits selector width: {:?} in {:?}",
                preset.name,
                card.rect,
                selector.rect
            );
        }

        // Scroll until the final dark card is reachable inside the visible selector area.
        let mut reached = false;
        for _ in 0..40 {
            let selector = rt.find_by_role("dialog", strings::THEME).unwrap();
            let card = rt.find_by_role("radio", &last.name).unwrap();
            let card_bottom = card.rect[1] + card.rect[3];
            let selector_bottom = selector.rect[1] + selector.rect[3];
            if card.rect[1] >= selector.rect[1] - 0.5
                && card_bottom <= selector_bottom + 0.5
                && card.rect[1] >= 0.0
                && card_bottom <= visible.1 + 0.5
            {
                reached = true;
                break;
            }
            let cx = selector.rect[0] + selector.rect[2] / 2.0;
            let top = selector.rect[1].max(0.0);
            let bottom = (selector.rect[1] + selector.rect[3]).min(visible.1);
            swipe(&mut rt, (cx, bottom - 40.0), (cx, top + 50.0));
            pump(&mut rt);
        }
        assert!(
            reached,
            "last theme card reachable by scrolling {viewport:?} keyboard {keyboard}"
        );
        let card = rt.find_by_role("radio", &last.name).unwrap();
        assert!(card.focusable);
        assert_eq!(card.accessible_name.as_deref(), Some(last.name.as_str()));

        // Keyboard focus + Return selects the card, closes the selector and returns focus.
        rt.focus_by_role("radio", &last.name);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert!(
            rt.find_by_role("dialog", strings::THEME).is_err(),
            "keyboard selection closes selector {viewport:?} keyboard {keyboard}"
        );
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
        assert_entry_focused(&rt, "scrolled keyboard selection");
        assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(last.id.as_str()));
        assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
        assert_settings_palette(
            &rt,
            &last.palette,
            viewport,
            &format!("dark category selection {viewport:?} keyboard {keyboard}"),
        );

        // Ticket 09 cards: both a new light and a new dark featured theme are reachable by
        // scrolling at this viewport, and keyboard Return selects the new dark card.
        open_picker(&mut rt);
        let new_light = builtin_preset("konoha-scroll").expect("new featured light preset");
        let new_dark = builtin_preset("akatsuki-moon").expect("new featured dark preset");
        for card in [&new_light, &new_dark] {
            reveal_picker_card(&mut rt, &card.name, viewport);
            let element = rt
                .find_by_role("radio", &card.name)
                .unwrap_or_else(|err| panic!("new card {}: {err}", card.name));
            assert!(
                element.rect[1] >= 0.0 && element.rect[1] + element.rect[3] <= visible.1 + 0.5,
                "new featured card {} is inside the visible viewport {viewport:?} keyboard {keyboard}: {:?}",
                card.name,
                element.rect
            );
        }
        rt.focus_by_role("radio", &new_dark.name);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert!(
            rt.find_by_role("dialog", strings::THEME).is_err(),
            "new featured dark keyboard selection closes selector {viewport:?} keyboard {keyboard}"
        );
        assert_entry_focused(&rt, "new featured dark keyboard selection");
        assert_eq!(
            store.get(KEY_THEME_DARK).as_deref(),
            Some(new_dark.id.as_str())
        );
        assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
        assert_settings_palette(
            &rt,
            &new_dark.palette,
            viewport,
            "same-category dark selection keeps fixed dark appearance",
        );
    }
}

#[test]
fn upstream_builtin_cards_apply_immediately_and_switch_category_appearance() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    let light = builtin_preset("light").expect("GitBook Teal");
    let dark = builtin_preset("violet-diary").expect("暮紫日记");
    assert_eq!(light.name, strings::THEME_GITBOOK_TEAL);
    assert_eq!(dark.name, strings::THEME_VIOLET_DIARY);
    assert_eq!(light.category, ThemeCategory::Light);
    assert_eq!(dark.category, ThemeCategory::Dark);

    assert_theme_card(&rt, &light, false, "upstream light card before selection");
    assert_theme_card(&rt, &dark, false, "upstream dark card before selection");
    reveal_picker_card(&mut rt, &light.name, WINDOW);
    tap_role(&mut rt, "radio", &light.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "upstream light selection");
    assert_settings_palette(
        &rt,
        &light.palette,
        WINDOW,
        "upstream light slot selection applies immediately",
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(light.id.as_str())
    );
    assert_eq!(store.get(KEY_THEME_DARK), None);
    assert_eq!(store.get(KEY_APPEARANCE), None);

    open_picker(&mut rt);
    assert_checked(&rt, &light.name, true);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Light).name, false);
    assert_checked(&rt, &ThemePreset::study(ThemeCategory::Dark).name, true);
    assert_checked(&rt, &dark.name, false);
    reveal_picker_card(&mut rt, &dark.name, WINDOW);
    tap_role(&mut rt, "radio", &dark.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "upstream dark category switch");
    assert_settings_palette(
        &rt,
        &dark.palette,
        WINDOW,
        "upstream dark selection applies immediately",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(light.id.as_str())
    );
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(dark.id.as_str()));
}

#[test]
fn custom_theme_slot_applies_to_library_preview_editor_and_slash_palette() {
    let root = fixture();
    let aurora = aurora_light();
    let store = seeded_themes(&[aurora.clone(), midnight_dark()]);
    store.set(KEY_THEME_LIGHT, &aurora.id).unwrap();
    let mut rt = launch_with_store(&root, store, false, WINDOW);
    assert_library_palette(&rt, &aurora.palette, WINDOW, "custom light library");

    open_card(&mut rt, "山间小记.md");
    assert_canvas_fill(&rt, &aurora.palette, WINDOW, "custom light preview canvas");
    let elements = rt.elements();
    assert_eq!(
        text_exact(&elements, "山间小记").text_color,
        Some(aurora.palette.ink),
        "preview heading uses resolved ink"
    );
    assert!(
        elements.iter().any(|element| !element.exiting
            && element.fill == aurora.palette.paper
            && element.rect[2] > 200.0),
        "preview paper card uses resolved paper"
    );

    tap_button(&mut rt, strings::SOURCE);
    assert_canvas_fill(&rt, &aurora.palette, WINDOW, "custom light editor canvas");
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("source editor");
    assert_eq!(
        editor.text_color,
        Some(aurora.palette.ink),
        "source editor text uses resolved ink"
    );
    tap_button(&mut rt, strings::PALETTE_OPEN);
    let palette = rt
        .find_by_role("dialog", strings::PALETTE_TITLE)
        .expect("slash palette dialog");
    assert_eq!(
        palette.fill, aurora.palette.paper,
        "slash palette uses resolved paper"
    );
    press_escape(&mut rt);
    tap_button(&mut rt, strings::BACK);
    tap_button(&mut rt, strings::SETTINGS);
    assert_settings_palette(&rt, &aurora.palette, WINDOW, "custom light settings dialog");
    tap_button(&mut rt, strings::THEME);
    let selector = rt
        .find_by_role("dialog", strings::THEME)
        .expect("custom theme selector sheet");
    assert_eq!(
        selector.fill, aurora.palette.paper,
        "theme selector sheet uses resolved paper"
    );
    let selector_title = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME)
        .expect("theme selector heading");
    assert_eq!(
        selector_title.text_color,
        Some(aurora.palette.ink),
        "theme selector heading uses resolved ink"
    );
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_ok(),
        "escaping the theme selector returns to settings"
    );
    press_escape(&mut rt);
    open_card(&mut rt, "山间小记.md");
    tap_button(&mut rt, strings::OUTLINE);
    let outline = rt
        .find_by_role("dialog", strings::OUTLINE)
        .expect("custom theme outline sheet");
    assert_eq!(
        outline.fill, aurora.palette.paper,
        "outline sheet uses resolved paper"
    );
    press_escape(&mut rt);
    tap_button(&mut rt, strings::SHARE);
    let share = rt
        .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
        .expect("custom theme share sheet");
    assert_eq!(
        share.fill, aurora.palette.paper,
        "share sheet uses resolved paper"
    );
    press_escape(&mut rt);
    tap_button(&mut rt, strings::READING);
    assert_canvas_fill(&rt, &aurora.palette, WINDOW, "custom light reading canvas");
    tap_button(&mut rt, strings::READING_EXIT);
}

#[test]
fn first_run_folder_gate_exposes_settings_and_theme_picker() {
    let root = TempRoot::new("gate-theme-picker");
    let (backend, _control) = TestBackend::new(root.path(), FolderState::Unselected);
    let store = MemorySettings::new();
    let state = State::with_settings(NotesRoot::new(backend), store.clone());
    let mut rt = launch_state_in(state, false, WINDOW);
    assert!(
        has_text(&rt.elements(), strings::ONBOARD_TITLE),
        "fresh install starts on the folder onboarding gate"
    );

    let gear = rt
        .find_by_role("button", strings::SETTINGS)
        .expect("first-run folder gate must expose the settings entry");
    assert!(
        gear.focusable,
        "settings entry on the gate must be focusable"
    );
    assert!(
        gear.rect[0] >= 0.0
            && gear.rect[1] >= 0.0
            && gear.rect[0] + gear.rect[2] <= WINDOW.0 + 0.5
            && gear.rect[1] + gear.rect[3] <= WINDOW.1 + 0.5,
        "settings entry must be fully inside the viewport: {:?}",
        gear.rect
    );

    open_settings(&mut rt);
    open_picker(&mut rt);
    let light = builtin_presets()
        .into_iter()
        .find(|preset| preset.name == strings::THEME_AYU_LIGHT)
        .expect("Ayu Light preset");
    assert_eq!(light.category, ThemeCategory::Light);
    reveal_picker_card(&mut rt, &light.name, WINDOW);
    tap_role(&mut rt, "radio", &light.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(light.id.as_str()),
        "theme choice on the folder gate must persist without a notes folder"
    );

    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(has_text(&rt.elements(), strings::ONBOARD_TITLE));
    assert_canvas_fill(
        &rt,
        &light.palette,
        WINDOW,
        "gate uses the selected light theme",
    );
}

#[test]
fn first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart()
{
    let root = TempRoot::new("gate-cross-category-first-run");
    let store = MemorySettings::new();
    let dark = builtin_presets()
        .into_iter()
        .find(|preset| preset.name == strings::THEME_AYU_DARK)
        .expect("Ayu Dark preset");
    assert_eq!(dark.category, ThemeCategory::Dark);

    {
        let (backend, _control) = TestBackend::new(root.path(), FolderState::Unselected);
        let state = State::with_settings(NotesRoot::new(backend), store.clone());
        let mut rt = launch_state_in(state, false, WINDOW);
        assert!(has_text(&rt.elements(), strings::ONBOARD_TITLE));
        open_settings(&mut rt);
        tap_role(&mut rt, "radio", strings::APPEARANCE_LIGHT);
        pump(&mut rt);
        assert!(states_has(
            &rt,
            "radio-button",
            strings::APPEARANCE_LIGHT,
            "checked"
        ));
        rt.set_system_dark(true);
        pump(&mut rt);
        assert_settings_palette(
            &rt,
            &StudyPalette::light(),
            WINDOW,
            "first-run gate fixed light ignores dark system",
        );
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
        assert_gate_cross_category_selection(
            &mut rt,
            strings::ONBOARD_TITLE,
            strings::PICK_FOLDER,
            strings::APPEARANCE_LIGHT,
            &StudyPalette::light(),
            &dark.name,
            &dark.palette,
            strings::APPEARANCE_DARK,
            "first-run gate",
        );
    }

    assert_gate_cross_category_restart(
        &root,
        &store,
        FolderState::Unselected,
        false,
        strings::ONBOARD_TITLE,
        strings::PICK_FOLDER,
        &dark.name,
        &dark.palette,
        strings::APPEARANCE_DARK,
        "first-run gate restart keeps the persisted fixed-dark theme over a light system",
    );
}

#[test]
fn revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart() {
    let root = TempRoot::new("gate-cross-category-revoked");
    let store = MemorySettings::new();
    let light = builtin_presets()
        .into_iter()
        .find(|preset| preset.name == strings::THEME_AYU_LIGHT)
        .expect("Ayu Light preset");
    assert_eq!(light.category, ThemeCategory::Light);

    {
        let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
        let state = State::with_settings(NotesRoot::new(backend), store.clone());
        let mut rt = launch_state_in(state, false, WINDOW);
        open_settings(&mut rt);
        tap_role(&mut rt, "radio", strings::APPEARANCE_DARK);
        pump(&mut rt);
        assert!(states_has(
            &rt,
            "radio-button",
            strings::APPEARANCE_DARK,
            "checked"
        ));
        assert_settings_palette(
            &rt,
            &StudyPalette::dark(),
            WINDOW,
            "fixed dark appearance selected through settings UI",
        );
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
        assert_library_palette(
            &rt,
            &StudyPalette::dark(),
            WINDOW,
            "library keeps fixed dark over a light system",
        );
        control.set_state(FolderState::Revoked);
        rt.window_focus(false);
        rt.window_focus(true);
        advance(&mut rt, 0.3);
        assert_gate_cross_category_selection(
            &mut rt,
            strings::REVOKED_TITLE,
            strings::RESELECT_FOLDER,
            strings::APPEARANCE_DARK,
            &StudyPalette::dark(),
            &light.name,
            &light.palette,
            strings::APPEARANCE_LIGHT,
            "revoked gate",
        );
    }

    assert_gate_cross_category_restart(
        &root,
        &store,
        FolderState::Revoked,
        true,
        strings::REVOKED_TITLE,
        strings::RESELECT_FOLDER,
        &light.name,
        &light.palette,
        strings::APPEARANCE_LIGHT,
        "revoked gate restart keeps the persisted fixed-light theme over dark system",
    );
}

#[test]
fn preview_and_edit_topbars_open_theme_picker_directly_and_return_focus() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_card(&mut rt, "山间小记.md");

    let button = rt
        .find_by_role("button", strings::THEME)
        .expect("preview top bar must expose a theme entry");
    assert!(button.focusable, "preview theme entry must be focusable");
    assert_eq!(button.help.as_deref(), Some(strings::SETTINGS_THEME_HELP));
    rt.click(&button.path);
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME).is_ok(),
        "preview theme entry opens the theme selector"
    );
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_err(),
        "document theme entry opens the selector directly without settings"
    );

    let light = builtin_presets()
        .into_iter()
        .find(|preset| preset.name == strings::THEME_AYU_LIGHT)
        .expect("Ayu Light preset");
    reveal_picker_card(&mut rt, &light.name, WINDOW);
    tap_role(&mut rt, "radio", &light.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(
        rt.find_by_role("heading", "山间小记").is_ok(),
        "choosing a theme stays in preview"
    );
    assert!(
        rt.find_by_role("button", strings::THEME)
            .expect("preview theme entry after selection")
            .focused,
        "selector returns focus to the preview theme entry"
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(light.id.as_str())
    );
    assert_canvas_fill(&rt, &light.palette, WINDOW, "preview uses selected theme");

    tap_button(&mut rt, strings::SOURCE);
    let edit_button = rt
        .find_by_role("button", strings::THEME)
        .expect("edit top bar must expose a theme entry");
    assert!(edit_button.focusable);
    rt.click(&edit_button.path);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(
        rt.find_by_role("button", strings::THEME)
            .expect("edit theme entry after Escape")
            .focused,
        "closing from edit returns focus to the edit theme entry"
    );
}

#[test]
fn fixed_light_selecting_dark_theme_switches_appearance_and_applies_immediately() {
    let root = fixture();
    let midnight = midnight_dark();
    let store = seeded_themes(std::slice::from_ref(&midnight));
    store.set(KEY_APPEARANCE, "light").unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));

    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_role(&mut rt, "radio", &midnight.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_entry_focused(&rt, "fixed light dark theme selection");
    assert_settings_palette(
        &rt,
        &midnight.palette,
        WINDOW,
        "selecting a dark theme under fixed light applies it immediately",
    );
    assert!(
        states_has(&rt, "radio-button", strings::APPEARANCE_DARK, "checked"),
        "choosing a dark theme switches the appearance radio to dark"
    );
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );

    let restarted = launch_with_store(&root, store.clone(), false, WINDOW);
    assert_library_palette(
        &restarted,
        &midnight.palette,
        WINDOW,
        "selected dark theme remains active after restart",
    );
}
