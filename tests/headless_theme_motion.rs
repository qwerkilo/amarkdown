//! Ticket 08 acceptance tests through the single headless app seam: theme motion settings UI,
//! keyboard/focus/accessibility and viewport geometry, persistence/fallback, the native Gentle
//! title decoration and bounded Full edge particles on the first featured built-in theme
//! (松风明月), all four protections, and static behaviour on non-rendered surfaces, Study,
//! non-featured and custom themes.

mod common;

use std::time::Duration;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{
    KEY_CUSTOM_THEMES, KEY_THEME_DARK, KEY_THEME_LIGHT, KEY_THEME_MOTION_DISABLE_LARGE_FILES,
    KEY_THEME_MOTION_INTENSITY, KEY_THEME_MOTION_PAUSE_BACKGROUND, KEY_THEME_MOTION_PAUSE_TYPING,
    KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, MemorySettings, SettingsError, SettingsStore,
};
use amarkdown::strings;
use amarkdown::theme::{
    self, CustomTheme, StudyPalette, ThemeCategory, ThemeSyntaxPalette, builtin_preset, study_kit,
};
use amarkdown::theme_motion::{EDGE_PARTICLES, TITLE_PETALS};
use rune::{ElementInfo, Key, KeyEvent, Runtime};

fn fixture(tag: &str) -> TempRoot {
    let root = TempRoot::new(tag);
    root.file("山间小记.md", "# 山间小记\n\n清晨出发，沿溪而行。\n");
    root
}

fn launch_motion(
    root: &TempRoot,
    store: MemorySettings,
    preset_id: Option<&str>,
    dark: bool,
    size: (f32, f32),
) -> Runtime<State> {
    let mut state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
    if let Some(id) = preset_id {
        let preset = builtin_preset(id).unwrap_or_else(|| panic!("built-in preset {id}"));
        state.set_theme_slot(preset.category, &preset.id);
    }
    launch_state_in(state, dark, size)
}

fn open_preview(rt: &mut Runtime<State>) {
    open_card(rt, "山间小记.md");
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
}

fn back_to_library(rt: &mut Runtime<State>) {
    tap_button(rt, strings::BACK);
    pump(rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Library);
}

fn loop_elements(rt: &Runtime<State>) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|element| !element.exiting && element.loop_phase.is_some())
        .collect()
}

fn loop_count(rt: &Runtime<State>) -> usize {
    loop_elements(rt).len()
}

fn presentation_count(rt: &Runtime<State>) -> usize {
    rt.elements()
        .into_iter()
        .filter(|element| !element.exiting && element.role == "presentation")
        .count()
}

fn canvas_matches(rt: &Runtime<State>, palette: &StudyPalette, viewport: (f32, f32)) -> bool {
    rt.elements().into_iter().any(|element| {
        !element.exiting
            && element.role == "group"
            && element.fill == palette.canvas
            && near(element.rect[0], 0.0)
            && near(element.rect[1], 0.0)
            && near(element.rect[2], viewport.0)
            && near(element.rect[3], viewport.1)
    })
}

fn pose_signature(rt: &Runtime<State>) -> Vec<(f32, f32, [f32; 4])> {
    loop_elements(rt)
        .into_iter()
        .map(|element| (element.opacity, element.scale, element.rect))
        .collect()
}

fn poses_differ(before: &[(f32, f32, [f32; 4])], after: &[(f32, f32, [f32; 4])]) -> bool {
    if before.len() != after.len() {
        return true;
    }
    before.iter().zip(after).any(|(a, b)| {
        (a.0 - b.0).abs() > 1e-4
            || (a.1 - b.1).abs() > 1e-4
            || (0..4).any(|index| (a.2[index] - b.2[index]).abs() > 1e-3)
    })
}

fn send_text_key(rt: &mut Runtime<State>, text: &str) {
    rt.key(KeyEvent::from(Key::Text(text.to_owned())));
    rt.frame(0.0);
    advance(rt, 0.05);
}

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    a11y_states_for(rt, role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|s| s == state)
}

fn open_settings(rt: &mut Runtime<State>) {
    tap_button(rt, strings::SETTINGS);
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_ok(),
        "settings dialog should open"
    );
    advance(rt, 0.5);
}

/// Scrolls the settings sheet (in either direction) until the named control is fully inside the
/// dialog viewport.
fn reveal_in_settings(rt: &mut Runtime<State>, role: &str, name: &str) -> ElementInfo {
    for _ in 0..24 {
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog for scroll")
            .rect;
        let mut below = true;
        if let Ok(element) = rt.find_by_role(role, name) {
            let rect = element.rect;
            let inside = rect[1] >= dialog[1] + 8.0
                && rect[1] + rect[3] <= dialog[1] + dialog[3] - 4.0
                && rect[0] >= dialog[0] - 0.5
                && rect[0] + rect[2] <= dialog[0] + dialog[2] + 0.5;
            if inside {
                return element;
            }
            below = rect[1] + rect[3] / 2.0 > dialog[1] + dialog[3] / 2.0;
        }
        let x = dialog[0] + dialog[2] / 2.0;
        let (from, to) = if below {
            (
                (x, dialog[1] + dialog[3] - 80.0),
                (x, dialog[1] + dialog[3] - 170.0),
            )
        } else {
            ((x, dialog[1] + 80.0), (x, dialog[1] + 170.0))
        };
        swipe(rt, from, to);
    }
    panic!(
        "could not reveal settings control {role} {name:?} dialog={:?} element={:?}",
        rt.find_by_role("dialog", strings::SETTINGS).map(|e| e.rect),
        rt.find_by_role(role, name).map(|e| (e.rect, e.visible))
    );
}

fn reveal_radio(rt: &mut Runtime<State>, name: &str) -> ElementInfo {
    reveal_in_settings(rt, "radio", name)
}

fn reveal_switch(rt: &mut Runtime<State>, name: &str) -> ElementInfo {
    reveal_in_settings(rt, "switch", name)
}

fn custom_light_store() -> MemorySettings {
    let preset = builtin_preset(theme::STUDY_LIGHT_ID).expect("study light preset");
    let theme = CustomTheme::new(
        "custom:1",
        "我的主题",
        ThemeCategory::Light,
        preset.palette,
        ThemeSyntaxPalette::from_kit(&study_kit(false)),
    );
    let store = MemorySettings::new();
    store
        .set(
            KEY_CUSTOM_THEMES,
            &theme::custom_themes_to_json(std::slice::from_ref(&theme)),
        )
        .expect("seed custom themes");
    store
        .set(KEY_THEME_LIGHT, "custom:1")
        .expect("seed custom slot");
    store
}

fn settings_seed(pairs: &[(&str, &str)]) -> MemorySettings {
    let store = MemorySettings::new();
    for (key, value) in pairs {
        store.set(key, value).expect("seed settings key");
    }
    store
}

#[test]
fn settings_motion_controls_defaults_a11y_keyboard_and_viewport_geometry() {
    for (size_name, size, dark, keyboard) in [
        ("390x844-light", (390.0, 844.0), false, 0.0),
        ("390x844-dark", (390.0, 844.0), true, 0.0),
        ("360x640-light", (360.0, 640.0), false, 0.0),
        ("390x844-light-keyboard-300", (390.0, 844.0), false, 300.0),
        ("360x640-light-keyboard-240", (360.0, 640.0), false, 240.0),
    ] {
        let root = fixture(&format!("motion-settings-{size_name}"));
        let store = MemorySettings::new();
        let mut rt = launch_motion(&root, store.clone(), Some("pine-ink"), dark, size);
        if keyboard > 0.0 {
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.1);
        }
        let visible = (size.0, size.1 - keyboard);
        open_settings(&mut rt);
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("named settings dialog");
        assert_rect_inside_viewport(dialog.rect, visible, "settings dialog");

        // Intensity radios: default Gentle, all focusable and named.
        for (label, expected_checked) in [
            (strings::MOTION_GENTLE, true),
            (strings::MOTION_FULL, false),
            (strings::MOTION_OFF, false),
        ] {
            let radio = reveal_radio(&mut rt, label);
            assert_eq!(radio.role, "radio");
            assert_eq!(radio.accessible_name.as_deref(), Some(label));
            assert!(radio.focusable, "{size_name}: {label} focusable");
            assert!(
                states_has(
                    &rt,
                    "radio-button",
                    label,
                    if expected_checked {
                        "checked"
                    } else {
                        "unchecked"
                    }
                ),
                "{size_name}: {label} checked state"
            );
            assert_rect_inside_viewport(radio.rect, visible, &format!("{size_name}: {label}"));
        }

        // Four protection switches: default on, named, with readable help and checked state.
        for (label, help) in [
            (
                strings::MOTION_RESPECT_REDUCED,
                strings::MOTION_RESPECT_REDUCED_HELP,
            ),
            (
                strings::MOTION_PAUSE_TYPING,
                strings::MOTION_PAUSE_TYPING_HELP,
            ),
            (
                strings::MOTION_PAUSE_BACKGROUND,
                strings::MOTION_PAUSE_BACKGROUND_HELP,
            ),
            (
                strings::MOTION_DISABLE_LARGE_FILES,
                strings::MOTION_DISABLE_LARGE_FILES_HELP,
            ),
        ] {
            let switch = reveal_switch(&mut rt, label);
            assert_eq!(switch.role, "switch");
            assert_eq!(switch.accessible_name.as_deref(), Some(label));
            assert_eq!(
                switch.help.as_deref(),
                Some(help),
                "{size_name}: {label} help"
            );
            assert!(switch.focusable, "{size_name}: {label} focusable");
            assert!(
                states_has(&rt, "switch", label, "checked"),
                "{size_name}: {label} default on and a11y checked"
            );
            assert_rect_inside_viewport(switch.rect, visible, &format!("{size_name}: {label}"));
        }

        // Section heading and note are present in the accessibility tree.
        let note = text_containing(&rt.elements(), "仅 featured 内置主题")
            .text
            .clone();
        assert_eq!(note.as_deref(), Some(strings::SETTINGS_MOTION_NOTE));
        assert_a11y_clean(&rt, &format!("settings-motion-{size_name}"));

        // Keyboard activation on radios and switches persists immediately.
        let full = reveal_radio(&mut rt, strings::MOTION_FULL);
        rt.focus_by_role("radio", strings::MOTION_FULL);
        rt.frame(0.0);
        assert_eq!(full.role, "radio");
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.1);
        assert!(states_has(
            &rt,
            "radio-button",
            strings::MOTION_FULL,
            "checked"
        ));
        assert_eq!(
            store.get(KEY_THEME_MOTION_INTENSITY).as_deref(),
            Some("full")
        );

        let typing = reveal_switch(&mut rt, strings::MOTION_PAUSE_TYPING);
        rt.focus_by_role("switch", strings::MOTION_PAUSE_TYPING);
        rt.frame(0.0);
        assert_eq!(typing.role, "switch");
        press_key(&mut rt, Key::Enter);
        advance(&mut rt, 0.1);
        assert!(states_has(
            &rt,
            "switch",
            strings::MOTION_PAUSE_TYPING,
            "unchecked"
        ));
        assert_eq!(
            store.get(KEY_THEME_MOTION_PAUSE_TYPING).as_deref(),
            Some("false")
        );
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    }
}

#[test]
fn settings_motion_persist_across_reopen_and_invalid_values_fall_back_per_field() {
    let root = fixture("motion-persist");
    let store = MemorySettings::new();
    {
        let mut rt = launch_motion(
            &root,
            store.clone(),
            Some("pine-ink"),
            false,
            (390.0, 844.0),
        );
        open_settings(&mut rt);
        reveal_radio(&mut rt, strings::MOTION_FULL);
        tap_role(&mut rt, "radio", strings::MOTION_FULL);
        reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
        tap_role(&mut rt, "switch", strings::MOTION_RESPECT_REDUCED);
        reveal_switch(&mut rt, strings::MOTION_PAUSE_BACKGROUND);
        tap_role(&mut rt, "switch", strings::MOTION_PAUSE_BACKGROUND);
        assert_eq!(
            store.get(KEY_THEME_MOTION_INTENSITY).as_deref(),
            Some("full")
        );
        assert_eq!(
            store
                .get(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION)
                .as_deref(),
            Some("false")
        );
        assert_eq!(
            store.get(KEY_THEME_MOTION_PAUSE_BACKGROUND).as_deref(),
            Some("false")
        );
        assert_eq!(
            store.get(KEY_THEME_MOTION_PAUSE_TYPING),
            None,
            "untouched protection is not rewritten and loads back as default on"
        );
        assert_eq!(
            store.get(KEY_THEME_MOTION_DISABLE_LARGE_FILES),
            None,
            "untouched protection is not rewritten and loads back as default on"
        );
        assert!(states_has(
            &rt,
            "radio-button",
            strings::MOTION_FULL,
            "checked"
        ));
        assert!(states_has(
            &rt,
            "switch",
            strings::MOTION_RESPECT_REDUCED,
            "unchecked"
        ));
        assert!(states_has(
            &rt,
            "switch",
            strings::MOTION_PAUSE_BACKGROUND,
            "unchecked"
        ));
        press_escape(&mut rt);
    }

    // Reopen with the same store: choices restore and Full intensity runs on the featured theme.
    let mut rt = launch_motion(
        &root,
        store.clone(),
        Some("pine-ink"),
        false,
        (390.0, 844.0),
    );
    open_settings(&mut rt);
    reveal_radio(&mut rt, strings::MOTION_FULL);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::MOTION_FULL,
        "checked"
    ));
    reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "unchecked"
    ));
    reveal_switch(&mut rt, strings::MOTION_PAUSE_BACKGROUND);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_PAUSE_BACKGROUND,
        "unchecked"
    ));
    press_escape(&mut rt);
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    let full_loops = loop_count(&rt);
    assert!(
        full_loops >= EDGE_PARTICLES,
        "restored Full intensity mounts the bounded edge particles (got {full_loops})"
    );
    assert!(rt.animating(), "restored Full intensity animates");

    // Invalid/missing fields fall back independently without discarding valid siblings.
    let partial = settings_seed(&[
        (KEY_THEME_MOTION_INTENSITY, "warp"),
        (KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, "false"),
        (KEY_THEME_MOTION_PAUSE_TYPING, "maybe"),
        // pause_background is missing.
        (KEY_THEME_MOTION_DISABLE_LARGE_FILES, ""),
    ]);
    let mut rt = launch_motion(&root, partial, Some("pine-ink"), false, (390.0, 844.0));
    open_settings(&mut rt);
    reveal_radio(&mut rt, strings::MOTION_GENTLE);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::MOTION_GENTLE,
        "checked"
    ));
    reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "unchecked"
    ));
    for label in [
        strings::MOTION_PAUSE_TYPING,
        strings::MOTION_PAUSE_BACKGROUND,
        strings::MOTION_DISABLE_LARGE_FILES,
    ] {
        reveal_switch(&mut rt, label);
        assert!(
            states_has(&rt, "switch", label, "checked"),
            "invalid/missing {label} falls back to on"
        );
    }
    press_escape(&mut rt);

    let mixed = settings_seed(&[
        (KEY_THEME_MOTION_INTENSITY, "off"),
        (KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, "true"),
        (KEY_THEME_MOTION_PAUSE_TYPING, "false"),
        (KEY_THEME_MOTION_PAUSE_BACKGROUND, "off"),
        (KEY_THEME_MOTION_DISABLE_LARGE_FILES, "false"),
    ]);
    let mut rt = launch_motion(&root, mixed, Some("pine-ink"), false, (390.0, 844.0));
    open_settings(&mut rt);
    reveal_radio(&mut rt, strings::MOTION_OFF);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::MOTION_OFF,
        "checked"
    ));
    reveal_switch(&mut rt, strings::MOTION_PAUSE_TYPING);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_PAUSE_TYPING,
        "unchecked"
    ));
    reveal_switch(&mut rt, strings::MOTION_PAUSE_BACKGROUND);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_PAUSE_BACKGROUND,
        "checked"
    ));
    reveal_switch(&mut rt, strings::MOTION_DISABLE_LARGE_FILES);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_DISABLE_LARGE_FILES,
        "unchecked"
    ));
    press_escape(&mut rt);

    // Write failures keep the in-memory motion choice and leave the dialog usable.
    struct FailingWrites;
    impl SettingsStore for FailingWrites {
        fn get(&self, _key: &str) -> Option<String> {
            None
        }
        fn set(&self, _key: &str, _value: &str) -> Result<(), SettingsError> {
            Err(SettingsError::Failed)
        }
    }
    let mut state =
        State::with_settings(NotesRoot::local(LocalDir::new(root.path())), FailingWrites);
    let preset = builtin_preset("pine-ink").expect("pine-ink");
    state.set_theme_slot(preset.category, &preset.id);
    let mut rt = launch_state_in(state, false, (390.0, 844.0));
    open_settings(&mut rt);
    reveal_radio(&mut rt, strings::MOTION_OFF);
    tap_role(&mut rt, "radio", strings::MOTION_OFF);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::MOTION_OFF,
        "checked"
    ));
    reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
    tap_role(&mut rt, "switch", strings::MOTION_RESPECT_REDUCED);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "unchecked"
    ));
    advance(&mut rt, 0.2);
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
}

fn set_motion_via_settings(rt: &mut Runtime<State>, radio: &str, off_switches: &[&str]) {
    if rt.state.surface.screen() == amarkdown::app::Screen::Preview {
        back_to_library(rt);
    }
    open_settings(rt);
    reveal_radio(rt, radio);
    tap_role(rt, "radio", radio);
    for label in off_switches {
        reveal_switch(rt, label);
        tap_role(rt, "switch", label);
    }
    press_escape(rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
}

#[test]
fn featured_motion_runs_on_preview_and_reading_with_gentle_full_and_static_artwork() {
    let root = fixture("motion-featured");
    let store = MemorySettings::new();
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);

    assert!(rt.animating(), "Gentle preview motion is active");
    let gentle_loops = loop_count(&rt);
    assert!(
        gentle_loops >= TITLE_PETALS,
        "Gentle mounts title decoration loops (got {gentle_loops})"
    );
    assert!(
        presentation_count(&rt) >= 2,
        "featured preview draws the static ornament plus motion layer"
    );
    let wake = rt.next_wake().expect("30 fps motion schedules a wake");
    assert!(
        wake <= Duration::from_millis(60),
        "30 fps motion wake is bounded, got {wake:?}"
    );
    let before = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(
        poses_differ(&before, &pose_signature(&rt)),
        "renderer-driven loops advance decoration poses over time"
    );
    assert!(rt.animating());

    // Reading mode is a rendered document surface and keeps playing motion.
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.state.surface.is_reading());
    assert!(loop_count(&rt) >= TITLE_PETALS);
    assert!(presentation_count(&rt) >= 2);
    assert!(rt.animating());
    let reading_before = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&reading_before, &pose_signature(&rt)));
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.2);
    assert!(!rt.state.surface.is_reading());

    // Full adds bounded document-edge particles.
    set_motion_via_settings(&mut rt, strings::MOTION_FULL, &[]);
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    let full_loops = loop_count(&rt);
    assert!(rt.animating(), "Full preview motion is active");
    assert!(
        full_loops >= gentle_loops + EDGE_PARTICLES,
        "Full mounts bounded edge particles beyond Gentle (gentle={gentle_loops}, full={full_loops})"
    );
    assert!(
        full_loops <= gentle_loops + EDGE_PARTICLES + 8,
        "Full edge particle count stays bounded (got {full_loops})"
    );

    // Off unmounts loops but preserves the static ornament.
    set_motion_via_settings(&mut rt, strings::MOTION_OFF, &[]);
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert_eq!(
        loop_count(&rt),
        0,
        "Off removes all looping motion elements"
    );
    assert!(!rt.animating(), "Off is static");
    assert!(
        presentation_count(&rt) >= 2,
        "Off keeps the static featured ornament"
    );
    let static_sig = pose_signature(&rt);
    advance(&mut rt, 0.5);
    assert!(static_sig.is_empty() && pose_signature(&rt).is_empty());
}

#[test]
fn motion_is_static_on_non_featured_study_custom_and_non_preview_surfaces() {
    let root = fixture("motion-static-surfaces");
    let store = MemorySettings::new();
    let mut rt = launch_motion(
        &root,
        store.clone(),
        Some("pine-ink"),
        false,
        (390.0, 844.0),
    );
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(loop_count(&rt) > 0, "featured preview runs");

    // Library, settings sheet and theme picker/thumbnails stay static.
    back_to_library(&mut rt);
    assert_eq!(loop_count(&rt), 0, "library stays static");
    assert!(!rt.animating());
    assert_eq!(presentation_count(&rt), 0);
    open_settings(&mut rt);
    assert_eq!(loop_count(&rt), 0, "settings sheet stays static");
    assert!(!rt.animating());
    assert_eq!(presentation_count(&rt), 0);
    tap_button(&mut rt, strings::THEME);
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    advance(&mut rt, 0.5);
    assert_eq!(loop_count(&rt), 0, "theme selector/thumbnails stay static");
    assert!(!rt.animating());
    assert_eq!(presentation_count(&rt), 0);
    press_escape(&mut rt);
    press_escape(&mut rt);

    // Source editor stays static and still accepts input; preview returns to motion.
    open_preview(&mut rt);
    assert!(loop_count(&rt) > 0);
    tap_button(&mut rt, strings::EDIT);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    assert_eq!(loop_count(&rt), 0, "source editor stays static");
    assert_eq!(presentation_count(&rt), 0);
    advance(&mut rt, 0.4);
    assert_eq!(loop_count(&rt), 0, "source editor stays loop-free");
    ensure_editor_focused(&mut rt);
    let before_text = textbox_text(&rt);
    type_text(&mut rt, "新");
    advance(&mut rt, 0.1);
    assert!(
        textbox_text(&rt).starts_with(&before_text) || textbox_text(&rt).contains('新'),
        "source input remains editable while theme motion is disabled"
    );
    assert!(
        rt.state.session.source().contains('新'),
        "source buffer updated from real input"
    );
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.2);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    assert!(loop_count(&rt) > 0, "returning to preview resumes motion");
    assert!(rt.animating());

    // Study light/dark remain static palettes.
    for (dark, preset_id) in [(false, theme::STUDY_LIGHT_ID), (true, theme::STUDY_DARK_ID)] {
        let store = MemorySettings::new();
        let mut rt = launch_motion(&root, store, Some(preset_id), dark, (390.0, 844.0));
        open_preview(&mut rt);
        advance(&mut rt, 0.2);
        assert_eq!(loop_count(&rt), 0, "{preset_id} stays static");
        assert!(!rt.animating());
        assert_eq!(presentation_count(&rt), 0, "{preset_id} draws no ornament");
    }

    // Non-featured built-in presets stay static under matching appearance; assert the canvas
    // actually resolves the selected preset rather than silently rendering Study light.
    for (dark, preset_id) in [(false, "ayu-light"), (true, "dracula")] {
        let store = MemorySettings::new();
        let mut rt = launch_motion(&root, store, Some(preset_id), dark, (390.0, 844.0));
        let preset = builtin_preset(preset_id).expect("non-featured preset");
        let study_id = if dark {
            theme::STUDY_DARK_ID
        } else {
            theme::STUDY_LIGHT_ID
        };
        let study = builtin_preset(study_id).expect("study preset");
        assert_ne!(
            preset.palette.canvas, study.palette.canvas,
            "{preset_id} must resolve a palette distinct from {study_id}"
        );
        open_preview(&mut rt);
        advance(&mut rt, 0.2);
        assert!(
            canvas_matches(&rt, &preset.palette, (390.0, 844.0)),
            "{preset_id} preview resolves its own palette, not {study_id}"
        );
        assert_eq!(loop_count(&rt), 0, "{preset_id} stays static");
        assert!(!rt.animating());
        assert_eq!(presentation_count(&rt), 0);
    }

    // Custom themes are static palettes in both categories.
    let custom = custom_light_store();
    let mut rt = launch_motion(&root, custom, None, false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert_eq!(loop_count(&rt), 0, "custom light theme stays static");
    assert!(!rt.animating());
    assert_eq!(presentation_count(&rt), 0);

    let preset = builtin_preset(theme::STUDY_DARK_ID).expect("study dark preset");
    let custom_dark = CustomTheme::new(
        "custom:dark",
        "我的深色主题",
        ThemeCategory::Dark,
        preset.palette,
        ThemeSyntaxPalette::from_kit(&study_kit(true)),
    );
    let store = MemorySettings::new();
    store
        .set(
            KEY_CUSTOM_THEMES,
            &theme::custom_themes_to_json(std::slice::from_ref(&custom_dark)),
        )
        .expect("seed dark custom themes");
    store
        .set(KEY_THEME_DARK, "custom:dark")
        .expect("seed dark custom slot");
    let mut rt = launch_motion(&root, store, None, true, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert_eq!(loop_count(&rt), 0, "custom dark theme stays static");
    assert!(!rt.animating());
    assert_eq!(presentation_count(&rt), 0);

    // Featured descriptor isolation is also checked on the model itself.
    assert!(builtin_preset("pine-ink").unwrap().has_featured_motion());
    assert!(!builtin_preset("ayu-light").unwrap().has_featured_motion());
    assert!(!builtin_preset("dracula").unwrap().has_featured_motion());
    assert!(
        !builtin_preset(theme::STUDY_LIGHT_ID)
            .unwrap()
            .has_featured_motion()
    );
}

#[test]
fn reduced_motion_defaults_static_and_disabling_protection_resumes_loops() {
    let root = fixture("motion-reduced");
    let store = MemorySettings::new();
    let mut rt = launch_motion(
        &root,
        store.clone(),
        Some("pine-ink"),
        false,
        (390.0, 844.0),
    );
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(loop_count(&rt) > 0);
    assert!(rt.animating());

    rt.set_system_reduced_motion(true);
    advance(&mut rt, 0.2);
    assert_eq!(
        loop_count(&rt),
        0,
        "reduced motion unmounts animation by default"
    );
    assert!(!rt.animating());
    assert!(
        presentation_count(&rt) >= 2,
        "reduced motion keeps the static featured ornament"
    );

    // Unchecking the protection resumes loops even while the system requests reduced motion.
    back_to_library(&mut rt);
    open_settings(&mut rt);
    reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "checked"
    ));
    tap_role(&mut rt, "switch", strings::MOTION_RESPECT_REDUCED);
    assert_eq!(
        store
            .get(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION)
            .as_deref(),
        Some("false")
    );
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "unchecked"
    ));
    press_escape(&mut rt);
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(
        loop_count(&rt) > 0,
        "unchecking reduced-motion protection restores the motion layer"
    );
    assert!(
        rt.animating(),
        "loops run under system reduced motion when the protection is off"
    );
    let before = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&before, &pose_signature(&rt)));

    // Re-enabling the protection returns to static while reduced motion is still requested.
    back_to_library(&mut rt);
    open_settings(&mut rt);
    reveal_switch(&mut rt, strings::MOTION_RESPECT_REDUCED);
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "unchecked"
    ));
    tap_role(&mut rt, "switch", strings::MOTION_RESPECT_REDUCED);
    assert_eq!(
        store
            .get(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION)
            .as_deref(),
        Some("true")
    );
    assert!(states_has(
        &rt,
        "switch",
        strings::MOTION_RESPECT_REDUCED,
        "checked"
    ));
    press_escape(&mut rt);
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert_eq!(
        loop_count(&rt),
        0,
        "re-enabling reduced-motion protection returns to static"
    );
    assert!(!rt.animating());
    assert!(
        presentation_count(&rt) >= 2,
        "re-enabled reduced motion keeps the static featured ornament"
    );
}

#[test]
fn typing_pauses_only_motion_resumes_after_1_5s_and_resets_deadline() {
    let root = fixture("motion-typing");
    root.file("另一篇.md", "# 另一篇\n\n内容。\n");
    let store = MemorySettings::new();
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(rt.animating());

    send_text_key(&mut rt, "a");
    advance(&mut rt, 0.05);
    assert!(
        loop_count(&rt) > 0,
        "typing freezes, never unmounts, motion"
    );
    let frozen = pose_signature(&rt);
    assert!(!rt.animating(), "typing freezes the motion subtree");
    advance(&mut rt, 0.4);
    assert!(
        !poses_differ(&frozen, &pose_signature(&rt)),
        "frozen motion keeps its exact pose while typing"
    );
    assert!(!rt.animating());

    // Unhandled keys are not consumed (the hook returns false) and UI buttons stay usable while
    // only the motion subtree is frozen; the read-only preview has no text editor, while the
    // source editor stays static (covered by the static-surfaces test above).
    tap_button(&mut rt, strings::OUTLINE);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_ok(),
        "buttons stay interactive while motion is frozen"
    );
    assert!(loop_count(&rt) > 0);
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(
        !poses_differ(&frozen, &pose_signature(&rt)),
        "overlay interaction does not unfreeze motion"
    );

    // A second input resets the 1.5 s deadline: still frozen 1.0 s after the last input even
    // though more than 1.5 s passed since the first input.
    send_text_key(&mut rt, "b");
    advance(&mut rt, 1.0);
    assert!(
        !rt.animating(),
        "new input resets the 1.5 s deadline; still paused at +1.0 s"
    );
    assert!(!poses_differ(&frozen, &pose_signature(&rt)));
    advance(&mut rt, 0.6);
    assert!(rt.animating(), "motion resumes 1.5 s after the last input");
    let resumed = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&resumed, &pose_signature(&rt)));

    // Disabling the pause-while-typing protection lets input leave motion running.
    let store = settings_seed(&[(KEY_THEME_MOTION_PAUSE_TYPING, "false")]);
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(rt.animating());
    let before = pose_signature(&rt);
    send_text_key(&mut rt, "a");
    advance(&mut rt, 0.3);
    assert!(
        rt.animating(),
        "pause-while-typing off keeps motion running on input"
    );
    assert!(poses_differ(&before, &pose_signature(&rt)));

    // Switching to another document clears the typing pause so the new note is not frozen by
    // the previous document's input deadline.
    let store = MemorySettings::new();
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    send_text_key(&mut rt, "x");
    advance(&mut rt, 0.05);
    assert!(!rt.animating(), "typing pauses before switching notes");
    back_to_library(&mut rt);
    open_card(&mut rt, "另一篇.md");
    advance(&mut rt, 0.2);
    assert!(
        loop_count(&rt) > 0 && rt.animating(),
        "switching documents clears the typing pause"
    );
}

#[test]
fn background_focus_and_visibility_pause_and_resume_motion() {
    let root = fixture("motion-background");
    let store = MemorySettings::new();
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    assert!(rt.animating());

    rt.window_focus(false);
    advance(&mut rt, 0.15);
    assert!(loop_count(&rt) > 0, "focus loss freezes mounted motion");
    assert!(!rt.animating(), "focus loss pauses motion");
    let focused_sig = pose_signature(&rt);
    advance(&mut rt, 0.5);
    assert!(!poses_differ(&focused_sig, &pose_signature(&rt)));
    rt.window_focus(true);
    advance(&mut rt, 0.2);
    assert!(rt.animating(), "focus restore resumes motion");
    let resumed = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&resumed, &pose_signature(&rt)));

    rt.set_live_visible(false);
    advance(&mut rt, 0.15);
    assert!(loop_count(&rt) > 0);
    assert!(!rt.animating(), "background visibility loss pauses motion");
    let hidden_sig = pose_signature(&rt);
    advance(&mut rt, 0.5);
    assert!(!poses_differ(&hidden_sig, &pose_signature(&rt)));
    rt.set_live_visible(true);
    advance(&mut rt, 0.2);
    assert!(rt.animating(), "visibility restore resumes motion");
    let visible_sig = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&visible_sig, &pose_signature(&rt)));

    // With pause-in-background off, losing focus leaves loops running.
    let store = settings_seed(&[(KEY_THEME_MOTION_PAUSE_BACKGROUND, "false")]);
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_preview(&mut rt);
    advance(&mut rt, 0.2);
    rt.window_focus(false);
    advance(&mut rt, 0.2);
    assert!(
        rt.animating(),
        "pause-in-background off keeps motion running after focus loss"
    );
    let before = pose_signature(&rt);
    advance(&mut rt, 0.45);
    assert!(poses_differ(&before, &pose_signature(&rt)));
}

#[test]
fn large_files_disable_motion_at_byte_and_character_thresholds_and_below_run() {
    let root = TempRoot::new("motion-large");
    let under_bytes = format!("# 大文件\n\n{}{}", "€".repeat(21_840), "ab");
    let over_bytes = format!("# 大文件\n\n{}{}", "€".repeat(21_840), "abc");
    // "# 大文件\n\n" is 13 UTF-8 bytes / 7 chars.
    let under_chars = format!("# 大文件\n\n{}", "é".repeat(29_992));
    let over_chars = format!("# 大文件\n\n{}", "é".repeat(29_993));
    assert_eq!(under_bytes.len(), 65_535, "under byte threshold");
    assert_eq!(over_bytes.len(), 65_536, "exact 64 KiB byte threshold");
    assert_eq!(under_bytes.chars().count(), 21_849);
    assert_eq!(over_bytes.chars().count(), 21_850);
    assert_eq!(under_chars.chars().count(), 29_999, "under char threshold");
    assert_eq!(
        over_chars.chars().count(),
        30_000,
        "exact 30,000 char threshold"
    );
    assert!(under_chars.len() < 65_536 && over_chars.len() < 65_536);
    root.file("under-bytes.md", &under_bytes);
    root.file("over-bytes.md", &over_bytes);
    root.file("under-chars.md", &under_chars);
    root.file("over-chars.md", &over_chars);

    let store = MemorySettings::new();
    let mut rt = launch_motion(
        &root,
        store.clone(),
        Some("pine-ink"),
        false,
        (390.0, 844.0),
    );
    for (name, expected_motion) in [
        ("under-bytes.md", true),
        ("over-bytes.md", false),
        ("under-chars.md", true),
        ("over-chars.md", false),
    ] {
        open_card(&mut rt, name);
        assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
        advance(&mut rt, 0.2);
        if expected_motion {
            assert!(
                loop_count(&rt) > 0 && rt.animating(),
                "{name} below the thresholds keeps motion running"
            );
        } else {
            assert_eq!(
                loop_count(&rt),
                0,
                "{name} at/above the thresholds disables motion"
            );
            assert!(!rt.animating(), "{name} is static");
            assert!(
                presentation_count(&rt) >= 2,
                "{name} keeps static featured artwork"
            );
        }
        back_to_library(&mut rt);
    }

    // Disabling the large-file protection lets the 64 KiB file animate again.
    let store = settings_seed(&[(KEY_THEME_MOTION_DISABLE_LARGE_FILES, "false")]);
    let mut rt = launch_motion(&root, store, Some("pine-ink"), false, (390.0, 844.0));
    open_card(&mut rt, "over-bytes.md");
    advance(&mut rt, 0.2);
    assert!(
        loop_count(&rt) > 0 && rt.animating(),
        "large-file protection off permits motion on a 64 KiB document"
    );
}
