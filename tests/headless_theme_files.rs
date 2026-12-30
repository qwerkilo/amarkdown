//! Ticket 07 acceptance tests through the single headless app seam: versioned single-theme JSON
//! import/export from the theme selector, strict whole-file rejection with readable notices,
//! same-name copy/increment without overwriting, stable/unique IDs, no automatic slot switch,
//! current-colour export with sanitized/unique/default suggested filenames, cancellation/pending/
//! write-failure non-destructive behaviour, notice lifecycle and small-viewport/keyboard/focus/a11y.

mod common;

use common::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{
    KEY_CUSTOM_THEMES, KEY_THEME_DARK, KEY_THEME_LIGHT, MemorySettings, SettingsError,
    SettingsStore,
};
use amarkdown::strings;
use amarkdown::theme::{
    CustomTheme, StudyPalette, ThemeCategory, ThemeNameError, ThemeSyntaxPalette, study_kit,
};
use amarkdown::theme_file::{
    DEFAULT_EXPORT_FILENAME, MAX_THEME_FILE_BYTES, ThemeFileError, ThemeFileIoError,
    ThemeFileOpenOutcome, ThemeFileSaveOutcome, parse_theme_file_bytes, theme_file_to_json,
};
use rune::{Key, Runtime};
use rune_json::Value as Json;

#[derive(Clone)]
struct ToggleStore {
    inner: MemorySettings,
    fail_writes: Arc<AtomicBool>,
}

impl ToggleStore {
    fn new() -> Self {
        Self {
            inner: MemorySettings::new(),
            fail_writes: Arc::new(AtomicBool::new(false)),
        }
    }

    fn fail_writes(&self, fail: bool) {
        self.fail_writes.store(fail, Ordering::SeqCst);
    }
}

impl SettingsStore for ToggleStore {
    fn get(&self, key: &str) -> Option<String> {
        self.inner.get(key)
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SettingsError> {
        if self.fail_writes.load(Ordering::SeqCst) {
            Err(SettingsError::Failed)
        } else {
            self.inner.set(key, value)
        }
    }
}

fn fixture() -> TempRoot {
    let root = TempRoot::new("theme-files");
    root.file("山间小记.md", "# 山间小记\n\n清晨出发，沿溪而行。\n");
    root
}

fn fixture_hex(seed: u8, index: usize) -> String {
    let i = index as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        seed.wrapping_add(i.wrapping_mul(7)),
        seed.wrapping_add(i.wrapping_mul(11)).wrapping_add(0x20),
        seed.wrapping_add(i.wrapping_mul(13)).wrapping_add(0x40)
    )
}

fn fixture_theme(id: &str, name: &str, category: ThemeCategory) -> CustomTheme {
    let seed = if category == ThemeCategory::Dark {
        0x60
    } else {
        0x20
    };
    let palette = StudyPalette::from_token_colors(std::array::from_fn(|index| {
        color(&fixture_hex(seed, index))
    }));
    let mut syntax = ThemeSyntaxPalette::from_kit(&study_kit(true));
    syntax.keyword = color(&fixture_hex(seed.wrapping_add(0x40), 0));
    syntax.string = color(&fixture_hex(seed.wrapping_add(0x40), 1));
    syntax.number = color(&fixture_hex(seed.wrapping_add(0x40), 2));
    syntax.comment = color(&fixture_hex(seed.wrapping_add(0x40), 3));
    syntax.type_ = color(&fixture_hex(seed.wrapping_add(0x40), 4));
    syntax.function = color(&fixture_hex(seed.wrapping_add(0x40), 5));
    syntax.property = color(&fixture_hex(seed.wrapping_add(0x40), 6));
    syntax.punctuation = color(&fixture_hex(seed.wrapping_add(0x40), 7));
    syntax.inserted = color(&fixture_hex(seed.wrapping_add(0x40), 8));
    syntax.deleted = color(&fixture_hex(seed.wrapping_add(0x40), 9));
    syntax.parameter = color(&fixture_hex(seed.wrapping_add(0x40), 10));
    syntax.heading = color(&fixture_hex(seed.wrapping_add(0x40), 11));
    syntax.link = color(&fixture_hex(seed.wrapping_add(0x40), 12));
    syntax.operator = color(&fixture_hex(seed.wrapping_add(0x40), 13));
    syntax.regex = color(&fixture_hex(seed.wrapping_add(0x40), 14));
    syntax.attribute = color(&fixture_hex(seed.wrapping_add(0x40), 15));
    syntax.variable = color(&fixture_hex(seed.wrapping_add(0x40), 16));
    CustomTheme::new(id, name, category, palette, syntax)
}

fn seed_store(store: &dyn SettingsStore, themes: &[CustomTheme]) {
    store
        .set(
            KEY_CUSTOM_THEMES,
            &amarkdown::theme::custom_themes_to_json(themes),
        )
        .expect("seed custom themes");
}

fn stored_themes(store: &dyn SettingsStore) -> Vec<CustomTheme> {
    let raw = store.get(KEY_CUSTOM_THEMES).expect("stored collection");
    amarkdown::theme::custom_themes_from_json(&raw).expect("valid collection JSON")
}

fn launch_with(
    root: &TempRoot,
    store: impl SettingsStore + 'static,
    io: &FakeThemeFileIo,
    dark: bool,
    size: (f32, f32),
) -> Runtime<State> {
    let state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store)
        .with_theme_file_io(io.clone());
    launch_state_in(state, dark, size)
}

/// Restarts the app on the same settings store and opens the theme picker, observing persisted
/// custom themes only through their rendered cards.
fn launch_picker_on_store(root: &TempRoot, store: &MemorySettings) -> Runtime<State> {
    let io = FakeThemeFileIo::new();
    let mut rt = launch_with(root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    rt
}

fn assert_theme_cards(rt: &Runtime<State>, present: &[&str], absent: &[&str]) {
    for name in present {
        assert!(
            rt.find_by_role("radio", name).is_ok(),
            "custom theme card {name:?} should be present"
        );
    }
    for name in absent {
        assert!(
            rt.find_by_role("radio", name).is_err(),
            "custom theme card {name:?} should be absent"
        );
    }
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
    rt.click(&entry.path);
    advance(rt, 0.35);
    assert!(
        rt.find_by_role("dialog", strings::THEME).is_ok(),
        "theme selector should open"
    );
}

fn close_selector(rt: &mut Runtime<State>) {
    let selector = rt
        .find_by_role("dialog", strings::THEME)
        .expect("theme selector");
    let close = rt
        .find_by_role_in(&selector.path, "button", strings::CLOSE)
        .expect("selector close");
    rt.click(&close.path);
    advance(rt, 0.25);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
}

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    let a11y_role = if role == "radio" {
        "radio-button"
    } else {
        role
    };
    a11y_states_for(rt, a11y_role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|value| value == state)
}

fn drag_picker(rt: &mut Runtime<State>, x: f32, from_y: f32, to_y: f32) {
    use rune::TouchPhase;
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

fn reveal_picker_element(rt: &mut Runtime<State>, role: &str, name: &str, viewport: (f32, f32)) {
    for _ in 0..160 {
        let element = rt
            .find_by_role(role, name)
            .unwrap_or_else(|err| panic!("theme selector {role} {name:?}: {err}"));
        let fully_visible = element.visible[2] > 0.0
            && element.visible[3] > 0.0
            && element.visible[0] >= element.rect[0] - 0.5
            && element.visible[1] >= element.rect[1] - 0.5
            && element.visible[0] + element.visible[2] <= element.rect[0] + element.rect[2] + 0.5
            && element.visible[1] + element.visible[3] <= element.rect[1] + element.rect[3] + 0.5
            && element.rect[1] >= 0.0
            && element.rect[1] + element.rect[3] <= viewport.1 + 0.5;
        if fully_visible {
            return;
        }
        let elements = rt.elements();
        let mut scroll_rect = None;
        let mut current = element.parent;
        while let Some(index) = current {
            if elements[index].scroll_axes[1] {
                scroll_rect = Some(elements[index].rect);
                break;
            }
            current = elements[index].parent;
        }
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        let scroll_rect = scroll_rect.unwrap_or(selector.rect);
        let x = scroll_rect[0] + scroll_rect[2] / 2.0;
        let top = scroll_rect[1] + 10.0;
        let bottom = scroll_rect[1] + scroll_rect[3] - 10.0;
        let mid = (top + bottom) / 2.0;
        let step = ((bottom - top) * 0.4).clamp(20.0, 100.0);
        let element_center = element.rect[1] + element.rect[3] / 2.0;
        if element_center > mid {
            drag_picker(rt, x, mid + step, mid - step);
        } else {
            drag_picker(rt, x, mid - step, mid + step);
        }
    }
    panic!("theme selector {role} {name:?} not reachable by scrolling");
}

fn assert_rect_inside(rect: [f32; 4], viewport: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -0.5
            && rect[1] >= -0.5
            && rect[0] + rect[2] <= viewport.0 + 0.5
            && rect[1] + rect[3] <= viewport.1 + 0.5,
        "{what} rect {rect:?} outside viewport {viewport:?}"
    );
}

fn expect_no_notice(rt: &Runtime<State>, message: &str) {
    assert!(
        rt.find_by_role("status", message).is_err() && rt.find_by_role("alert", message).is_err(),
        "notice {message:?} should not be visible"
    );
}

fn toggle_json(theme: &CustomTheme, edit: impl FnOnce(&mut Json)) -> Vec<u8> {
    let mut value =
        rune_json::parse_owned(&theme_file_to_json(theme)).expect("exported theme JSON parses");
    edit(&mut value);
    rune_json::to_string(&value)
        .expect("mutated JSON serializes")
        .into_bytes()
}

#[test]
fn import_and_export_round_trip_through_selector_with_notice_lifecycle() {
    let root = fixture();
    let store = MemorySettings::new();
    let io = FakeThemeFileIo::new();
    let imported = fixture_theme("custom:imported", "导入极光", ThemeCategory::Light);
    io.queue_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&imported).into_bytes(),
    ));
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    let import = rt
        .find_by_role("button", strings::THEME_IMPORT)
        .expect("selector import action");
    assert!(import.focusable);
    assert_eq!(
        import.accessible_name.as_deref(),
        Some(strings::THEME_IMPORT)
    );
    assert_eq!(import.help.as_deref(), Some(strings::THEME_IMPORT_HELP));
    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);

    let success = strings::theme_imported(&imported.name);
    let notice = rt
        .find_by_role("status", &success)
        .expect("import success status notice");
    assert_eq!(notice.accessible_name.as_deref(), Some(success.as_str()));
    assert!(!notice.focusable);
    assert!(
        rt.find_by_role("radio", &imported.name).is_ok(),
        "imported theme card appears in its category collection"
    );
    reveal_picker_element(&mut rt, "radio", &imported.name, WINDOW);
    assert!(
        states_has(&rt, "radio", &imported.name, "unchecked"),
        "imported theme is not auto-selected"
    );
    assert!(
        states_has(&rt, "radio", strings::THEME_STUDY_LIGHT, "checked"),
        "current light slot stays on the study preset"
    );
    let saved = stored_themes(&store);
    assert_eq!(saved, vec![imported.clone()]);
    assert_eq!(
        store.get(KEY_THEME_LIGHT),
        None,
        "slot selection not written"
    );
    assert_eq!(
        store.get(KEY_THEME_DARK),
        None,
        "slot selection not written"
    );

    // Notice clears when the selector closes and does not reappear when reopened.
    close_selector(&mut rt);
    expect_no_notice(&rt, &success);
    open_picker(&mut rt);
    expect_no_notice(&rt, &success);
    assert!(rt.find_by_role("radio", &imported.name).is_ok());
    assert!(
        states_has(&rt, "radio", strings::THEME_STUDY_LIGHT, "checked"),
        "still not auto-selected after reopening"
    );

    // Applying the imported card later is an explicit user action and renders its colours.
    reveal_picker_element(&mut rt, "radio", &imported.name, WINDOW);
    tap_role(&mut rt, "radio", &imported.name);
    pump(&mut rt);
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(imported.id.as_str())
    );
    assert!(
        rt.elements()
            .iter()
            .any(|element| !element.exiting && element.fill == imported.palette.canvas),
        "applying the imported card uses its imported canvas colour"
    );
    open_picker(&mut rt);

    // Export uses the saved custom theme's exact current colours and sanitized filename.
    io.queue_save(ThemeFileSaveOutcome::Saved);
    let export_label = strings::theme_export_label(&imported.name);
    reveal_picker_element(&mut rt, "button", &export_label, WINDOW);
    let export = rt
        .find_by_role("button", &export_label)
        .expect("custom card export action");
    assert!(export.focusable);
    assert_eq!(
        export.accessible_name.as_deref(),
        Some(export_label.as_str())
    );
    tap_button(&mut rt, &export_label);
    advance(&mut rt, 0.1);
    let calls = io.save_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "导入极光.json");
    assert_eq!(
        parse_theme_file_bytes(&calls[0].1).expect("exported bytes re-import"),
        imported
    );
    let exported = strings::theme_exported(&imported.name);
    let notice = rt
        .find_by_role("status", &exported)
        .expect("export success status notice");
    assert_eq!(notice.accessible_name.as_deref(), Some(exported.as_str()));

    close_selector(&mut rt);
    expect_no_notice(&rt, &exported);

    // Round-trip into a fresh collection restores the exact theme data.
    let fresh_store = MemorySettings::new();
    let fresh_io = FakeThemeFileIo::new();
    fresh_io.queue_open(ThemeFileOpenOutcome::Opened(calls[0].1.clone()));
    let mut fresh = launch_with(&root, fresh_store.clone(), &fresh_io, false, WINDOW);
    open_settings(&mut fresh);
    open_picker(&mut fresh);
    tap_button(&mut fresh, strings::THEME_IMPORT);
    advance(&mut fresh, 0.1);
    assert_eq!(stored_themes(&fresh_store), vec![imported]);
}

#[test]
fn pending_theme_file_results_are_polled_without_losing_in_memory_state() {
    let root = fixture();
    let store = MemorySettings::new();
    let io = FakeThemeFileIo::new();
    let stale = fixture_theme("custom:stale", "旧结果主题", ThemeCategory::Dark);
    let imported = fixture_theme("custom:fresh", "新结果主题", ThemeCategory::Dark);
    let second = fixture_theme("custom:second", "另一主题", ThemeCategory::Dark);
    io.queue_open_deferred();
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    tap_button(&mut rt, strings::THEME_IMPORT);
    pump(&mut rt);
    assert_eq!(io.open_calls(), 1);
    assert_theme_cards(&rt, &[], &[&stale.name, &imported.name]);

    // Repeated import/export triggers while the picker is pending neither start another picker
    // nor overwrite/discard the in-flight operation.
    tap_button(&mut rt, strings::THEME_IMPORT);
    tap_button(&mut rt, strings::THEME_IMPORT);
    assert_eq!(io.open_calls(), 1);
    assert!(io.save_calls().is_empty());
    assert_theme_cards(&rt, &[], &[&stale.name, &imported.name]);

    // Closing the selector cancels the in-flight pending op; a late platform result is ignored
    // and never persisted (checked in this app and after a settings-store restart).
    close_selector(&mut rt);
    io.complete_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&stale).into_bytes(),
    ));
    pump(&mut rt);
    open_picker(&mut rt);
    pump(&mut rt);
    assert_theme_cards(&rt, &[], &[&stale.name, &imported.name]);
    expect_no_notice(&rt, &strings::theme_imported(&stale.name));
    let restarted_after_stale = launch_picker_on_store(&root, &store);
    assert_theme_cards(&restarted_after_stale, &[], &[&stale.name, &imported.name]);

    // A fresh import after reopening starts a new pending op; the stale completed result is not
    // reused to satisfy it, and repeated triggers while pending still do not overlap.
    io.queue_open_deferred();
    tap_button(&mut rt, strings::THEME_IMPORT);
    pump(&mut rt);
    assert_eq!(io.open_calls(), 2);
    assert_theme_cards(&rt, &[], &[&stale.name, &imported.name]);
    expect_no_notice(&rt, &strings::theme_imported(&stale.name));
    tap_button(&mut rt, strings::THEME_IMPORT);
    assert_eq!(io.open_calls(), 2);
    io.complete_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&imported).into_bytes(),
    ));
    pump(&mut rt);
    assert_theme_cards(&rt, &[&imported.name], &[&stale.name]);
    let success = strings::theme_imported(&imported.name);
    assert!(rt.find_by_role("status", &success).is_ok());
    let restarted_after_import = launch_picker_on_store(&root, &store);
    assert_theme_cards(
        &restarted_after_import,
        &[&imported.name],
        &[&stale.name, &second.name],
    );

    // A pending import blocks an export attempt for an existing custom theme: no overlapping save
    // starts and the in-flight import still completes normally.
    let export_label = strings::theme_export_label(&imported.name);
    io.queue_open_deferred();
    tap_button(&mut rt, strings::THEME_IMPORT);
    pump(&mut rt);
    assert_eq!(io.open_calls(), 3);
    assert_theme_cards(&rt, &[&imported.name], &[&second.name, &stale.name]);
    reveal_picker_element(&mut rt, "button", &export_label, WINDOW);
    tap_button(&mut rt, &export_label);
    pump(&mut rt);
    assert!(
        io.save_calls().is_empty(),
        "export while an import is pending must not start a save"
    );
    assert_eq!(
        io.open_calls(),
        3,
        "export while an import is pending must not replace the pending import"
    );
    expect_no_notice(&rt, &strings::theme_exported(&imported.name));
    assert_theme_cards(&rt, &[&imported.name], &[&second.name, &stale.name]);
    io.complete_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&second).into_bytes(),
    ));
    pump(&mut rt);
    assert_theme_cards(&rt, &[&imported.name, &second.name], &[&stale.name]);
    assert!(
        rt.find_by_role("status", &strings::theme_imported(&second.name))
            .is_ok()
    );

    // Pending export keeps handling its original save result even if import/export are clicked.
    reveal_picker_element(&mut rt, "button", &export_label, WINDOW);
    io.queue_save_deferred();
    tap_button(&mut rt, &export_label);
    pump(&mut rt);
    assert_eq!(io.save_calls().len(), 1);
    let open_calls_before = io.open_calls();
    tap_button(&mut rt, &export_label);
    tap_button(&mut rt, strings::THEME_IMPORT);
    assert_eq!(io.save_calls().len(), 1);
    assert_eq!(io.open_calls(), open_calls_before);
    let exported = strings::theme_exported(&imported.name);
    expect_no_notice(&rt, &exported);
    io.complete_save(ThemeFileSaveOutcome::Saved);
    pump(&mut rt);
    assert!(rt.find_by_role("status", &exported).is_ok());
    assert_theme_cards(&rt, &[&imported.name, &second.name], &[&stale.name]);

    // Closing the selector while an export is pending ignores the late save result too.
    reveal_picker_element(&mut rt, "button", &export_label, WINDOW);
    io.queue_save_deferred();
    tap_button(&mut rt, &export_label);
    pump(&mut rt);
    assert_eq!(io.save_calls().len(), 2);
    close_selector(&mut rt);
    io.complete_save(ThemeFileSaveOutcome::Saved);
    pump(&mut rt);
    expect_no_notice(&rt, &exported);
    open_picker(&mut rt);
    pump(&mut rt);
    expect_no_notice(&rt, &exported);

    // A new export after reopening discards the stale completed save result and waits for its own.
    reveal_picker_element(&mut rt, "button", &export_label, WINDOW);
    io.queue_save_deferred();
    tap_button(&mut rt, &export_label);
    pump(&mut rt);
    assert_eq!(io.save_calls().len(), 3);
    expect_no_notice(&rt, &exported);
    io.complete_save(ThemeFileSaveOutcome::Cancelled);
    pump(&mut rt);
    expect_no_notice(&rt, &exported);
    assert_theme_cards(&rt, &[&imported.name, &second.name], &[&stale.name]);
    let restarted_final = launch_picker_on_store(&root, &store);
    assert_theme_cards(
        &restarted_final,
        &[&imported.name, &second.name],
        &[&stale.name],
    );
}

#[test]
fn same_name_imports_get_incrementing_copy_names_and_never_overwrite() {
    let root = fixture();
    let store = MemorySettings::new();
    let existing = fixture_theme("custom:aurora", "极光", ThemeCategory::Light);
    seed_store(&store, std::slice::from_ref(&existing));
    let mut incoming = fixture_theme("custom:aurora", "极光", ThemeCategory::Light);
    incoming.palette.canvas = color("#123456");
    incoming.syntax.variable = color("#234567");
    let bytes = theme_file_to_json(&incoming).into_bytes();
    let io = FakeThemeFileIo::new();
    io.queue_open(ThemeFileOpenOutcome::Opened(bytes.clone()));
    io.queue_open(ThemeFileOpenOutcome::Opened(bytes.clone()));
    let builtin_named = fixture_theme(
        "custom:study-copy",
        strings::THEME_STUDY_LIGHT,
        ThemeCategory::Light,
    );
    io.queue_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&builtin_named).into_bytes(),
    ));
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);
    let after_first = stored_themes(&store);
    assert_eq!(after_first.len(), 2);
    assert_eq!(after_first[0], existing, "existing theme untouched");
    assert_eq!(after_first[1].name, "极光 副本");
    assert_ne!(after_first[1].id, existing.id);
    assert_eq!(after_first[1].palette.canvas, incoming.palette.canvas);
    assert_eq!(after_first[1].syntax.variable, incoming.syntax.variable);
    assert!(rt.find_by_role("radio", "极光 副本").is_ok());
    assert!(rt.find_by_role("radio", "极光").is_ok());
    assert!(
        rt.find_by_role("status", &strings::theme_imported("极光 副本"))
            .is_ok()
    );

    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);
    let after_second = stored_themes(&store);
    assert_eq!(after_second.len(), 3);
    assert_eq!(after_second[0], existing);
    assert_eq!(after_second[1].name, "极光 副本");
    assert_eq!(after_second[2].name, "极光 副本 2");
    assert_ne!(after_second[1].id, after_second[2].id);
    assert_ne!(after_second[2].id, existing.id);
    assert_eq!(after_second[2].palette.canvas, incoming.palette.canvas);
    assert!(
        rt.find_by_role("status", &strings::theme_imported("极光 副本 2"))
            .is_ok()
    );

    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);
    let after_builtin = stored_themes(&store);
    assert_eq!(after_builtin.len(), 4);
    let expected_builtin_name = format!("{} 副本", strings::THEME_STUDY_LIGHT);
    assert_eq!(after_builtin[3].name, expected_builtin_name);
    assert!(rt.find_by_role("radio", &expected_builtin_name).is_ok());
    assert_eq!(store.get(KEY_THEME_LIGHT), None);
    assert_eq!(store.get(KEY_THEME_DARK), None);
}

#[test]
fn invalid_unreadable_cancelled_and_oversized_imports_leave_existing_themes_untouched() {
    let root = fixture();
    let store = MemorySettings::new();
    let existing = fixture_theme("custom:keep", "保留主题", ThemeCategory::Light);
    seed_store(&store, std::slice::from_ref(&existing));
    let original_raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    let valid = fixture_theme("custom:base", "基础", ThemeCategory::Light);
    let io = FakeThemeFileIo::new();
    let untrimmed_name = ThemeFileError::InvalidName {
        error: ThemeNameError::Untrimmed,
    }
    .message();
    let cases: Vec<(ThemeFileOpenOutcome, Option<String>)> = vec![
        (ThemeFileOpenOutcome::Cancelled, None),
        (
            ThemeFileOpenOutcome::Failed(ThemeFileIoError::ReadFailed),
            Some(strings::THEME_IMPORT_READ_FAILED.to_owned()),
        ),
        (
            ThemeFileOpenOutcome::Failed(ThemeFileIoError::Unavailable),
            Some(strings::THEME_IMPORT_PICKER_UNAVAILABLE.to_owned()),
        ),
        (
            ThemeFileOpenOutcome::Failed(ThemeFileIoError::TooLarge),
            Some(strings::THEME_FILE_TOO_LARGE.to_owned()),
        ),
        (
            ThemeFileOpenOutcome::Opened(b"{\"schema\":\xff}".to_vec()),
            Some(strings::THEME_FILE_INVALID_UTF8.to_owned()),
        ),
        (
            ThemeFileOpenOutcome::Opened(vec![b' '; MAX_THEME_FILE_BYTES + 1]),
            Some(strings::THEME_FILE_TOO_LARGE.to_owned()),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                value
                    .as_object_mut()
                    .unwrap()
                    .retain(|(key, _)| key != "palette");
            })),
            Some(strings::theme_file_missing_field("palette")),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                value
                    .as_object_mut()
                    .unwrap()
                    .push(("extra".to_owned(), Json::String("x".to_owned())));
            })),
            Some(strings::theme_file_unknown_field("extra")),
        ),
        (
            ThemeFileOpenOutcome::Opened(
                theme_file_to_json(&valid)
                    .replacen('{', "{\"name\":\"dup\",", 1)
                    .into_bytes(),
            ),
            Some(strings::theme_file_duplicate_field("name")),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value
                    .get_mut("palette")
                    .and_then(|palette| palette.get_mut("canvas"))
                    .unwrap() = Json::String("not-a-colour".to_owned());
            })),
            Some(strings::theme_file_invalid_color(
                "palette.canvas",
                strings::THEME_COLOR_CANVAS,
            )),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("category").unwrap() = Json::String("sepia".to_owned());
            })),
            Some(strings::theme_file_invalid_category("sepia")),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("version").unwrap() = Json::Uint(2);
            })),
            Some(strings::theme_file_unsupported_version(2)),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("schema").unwrap() = Json::String("other".to_owned());
            })),
            Some(strings::theme_file_unsupported_schema("other")),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("name").unwrap() = Json::String(" 前导空白".to_owned());
            })),
            Some(untrimmed_name.clone()),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("id").unwrap() = Json::String("study-light".to_owned());
            })),
            Some(
                ThemeFileError::InvalidId {
                    kind: amarkdown::theme_file::ThemeFileIdError::Reserved,
                }
                .message(),
            ),
        ),
        (
            ThemeFileOpenOutcome::Opened(toggle_json(&valid, |value| {
                *value.get_mut("id").unwrap() = Json::String("akatsuki-moon".to_owned());
            })),
            Some(
                ThemeFileError::InvalidId {
                    kind: amarkdown::theme_file::ThemeFileIdError::Reserved,
                }
                .message(),
            ),
        ),
        (
            ThemeFileOpenOutcome::Opened(b"{not json".to_vec()),
            Some(parse_theme_file_bytes(b"{not json").unwrap_err().message()),
        ),
    ];
    for outcome in cases.iter().map(|(outcome, _)| outcome.clone()) {
        io.queue_open(outcome);
    }
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    for (index, (_, expected)) in cases.iter().enumerate() {
        tap_button(&mut rt, strings::THEME_IMPORT);
        advance(&mut rt, 0.1);
        assert_eq!(
            store.get(KEY_CUSTOM_THEMES).as_deref(),
            Some(original_raw.as_str()),
            "case {index} must not alter the collection"
        );
        assert_eq!(stored_themes(&store), vec![existing.clone()]);
        assert!(
            rt.find_by_role("radio", "保留主题").is_ok(),
            "existing theme card remains"
        );
        assert!(
            rt.find_by_role("radio", &valid.name).is_err(),
            "rejected theme never appears"
        );
        match expected {
            Some(message) => {
                let alert = rt
                    .find_by_role("alert", message)
                    .unwrap_or_else(|err| panic!("case {index} expected alert {message:?}: {err}"));
                assert_eq!(alert.accessible_name.as_deref(), Some(message.as_str()));
                assert!(!alert.focusable);
            }
            None => {
                assert!(
                    rt.elements()
                        .iter()
                        .all(|element| element.exiting || element.role != "alert"),
                    "cancel case {index} shows no error notice"
                );
            }
        }
    }
    assert_eq!(store.get(KEY_THEME_LIGHT), None);
    assert_eq!(store.get(KEY_THEME_DARK), None);
}

#[test]
fn import_settings_write_failure_keeps_theme_in_memory_and_notifies() {
    let root = fixture();
    let store = ToggleStore::new();
    store.fail_writes(true);
    let io = FakeThemeFileIo::new();
    let imported = fixture_theme("custom:memory", "内存主题", ThemeCategory::Light);
    io.queue_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&imported).into_bytes(),
    ));
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("radio", &imported.name).is_ok());
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES),
        None,
        "failed write persisted nothing"
    );
    assert!(
        rt.find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_ok()
    );
    expect_no_notice(&rt, &strings::theme_imported(&imported.name));
    assert_eq!(store.get(KEY_THEME_LIGHT), None);

    // The in-memory theme is usable and a later successful write persists the accumulated value.
    store.fail_writes(false);
    let second = fixture_theme("custom:second", "第二个", ThemeCategory::Light);
    io.queue_open(ThemeFileOpenOutcome::Opened(
        theme_file_to_json(&second).into_bytes(),
    ));
    tap_button(&mut rt, strings::THEME_IMPORT);
    advance(&mut rt, 0.1);
    let saved = stored_themes(&store);
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0], imported);
    assert_eq!(saved[1], second);
}

#[test]
fn export_uses_current_colours_sanitized_unique_default_filenames_and_handles_failures() {
    let root = fixture();
    let store = MemorySettings::new();
    let light = fixture_theme("custom:unsafe-light", "极光/夜", ThemeCategory::Light);
    let dark = fixture_theme("custom:unsafe-dark", "极光:夜", ThemeCategory::Dark);
    let default_named = fixture_theme("custom:dots", "...", ThemeCategory::Light);
    seed_store(&store, &[light.clone(), dark.clone()]);
    let original_raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    let io = FakeThemeFileIo::new();
    let mut rt = launch_with(&root, store.clone(), &io, false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    let light_export = strings::theme_export_label(&light.name);
    let dark_export = strings::theme_export_label(&dark.name);

    // Export write failure is an alert, non-destructive and does not change themes.
    io.queue_save(ThemeFileSaveOutcome::Failed(ThemeFileIoError::WriteFailed));
    reveal_picker_element(&mut rt, "button", &light_export, WINDOW);
    tap_button(&mut rt, &light_export);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("alert", strings::THEME_EXPORT_WRITE_FAILED)
            .is_ok()
    );
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(original_raw.as_str())
    );
    expect_no_notice(&rt, &strings::theme_exported(&light.name));

    // Cancelling the save leaves no notice and changes nothing.
    let before_cancel = io.save_calls().len();
    io.queue_save(ThemeFileSaveOutcome::Cancelled);
    tap_button(&mut rt, &light_export);
    advance(&mut rt, 0.1);
    assert_eq!(io.save_calls().len(), before_cancel + 1);
    assert!(
        rt.elements()
            .iter()
            .all(|element| element.exiting || element.role != "alert"),
        "save cancel shows no alert"
    );
    expect_no_notice(&rt, &strings::theme_exported(&light.name));
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(original_raw.as_str())
    );

    // Sanitized filename, exact current bytes, and status notice.
    io.queue_save(ThemeFileSaveOutcome::Saved);
    tap_button(&mut rt, &light_export);
    advance(&mut rt, 0.1);
    let light_call = io.save_calls().last().cloned().unwrap();
    assert!(light_call.0.ends_with(".json"));
    assert!(
        !light_call.0.chars().any(|ch| matches!(
            ch,
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
        ) || ch.is_control()),
        "suggested filename sanitized: {:?}",
        light_call.0
    );
    assert_eq!(
        parse_theme_file_bytes(&light_call.1).expect("export bytes parse"),
        light
    );
    assert!(
        rt.find_by_role("status", &strings::theme_exported(&light.name))
            .is_ok()
    );

    // Cross-category same-name themes get distinct suggested filenames.
    reveal_picker_element(&mut rt, "button", &dark_export, WINDOW);
    io.queue_save(ThemeFileSaveOutcome::Saved);
    tap_button(&mut rt, &dark_export);
    advance(&mut rt, 0.1);
    let dark_call = io.save_calls().last().cloned().unwrap();
    assert_ne!(light_call.0, dark_call.0);
    assert_eq!(
        parse_theme_file_bytes(&dark_call.1).expect("dark export bytes parse"),
        dark
    );

    // Names with no safe filename characters fall back to the default suggested filename.
    let dots_store = MemorySettings::new();
    seed_store(&dots_store, std::slice::from_ref(&default_named));
    let dots_io = FakeThemeFileIo::new();
    dots_io.queue_save(ThemeFileSaveOutcome::Saved);
    let mut dots_rt = launch_with(&root, dots_store, &dots_io, false, WINDOW);
    open_settings(&mut dots_rt);
    open_picker(&mut dots_rt);
    let dots_export = strings::theme_export_label(&default_named.name);
    reveal_picker_element(&mut dots_rt, "button", &dots_export, WINDOW);
    tap_button(&mut dots_rt, &dots_export);
    advance(&mut dots_rt, 0.1);
    let dots_call = dots_io.save_calls().last().cloned().unwrap();
    assert_eq!(dots_call.0, DEFAULT_EXPORT_FILENAME);
    assert_eq!(
        parse_theme_file_bytes(&dots_call.1).expect("default-named export parses"),
        default_named
    );

    // Editing the custom theme updates the exported current colours while preserving its identity.
    let edit_label = strings::theme_edit_label(&light.name);
    reveal_picker_element(&mut rt, "button", &edit_label, WINDOW);
    tap_button(&mut rt, &edit_label);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok()
    );
    replace_text_input(&mut rt, strings::THEME_COLOR_CANVAS, "#13579b");
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    io.queue_save(ThemeFileSaveOutcome::Saved);
    reveal_picker_element(&mut rt, "button", &light_export, WINDOW);
    rt.focus_by_role("button", &light_export);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    pump(&mut rt);
    advance(&mut rt, 0.1);
    let edited = parse_theme_file_bytes(&io.save_calls().last().unwrap().1).unwrap();
    assert_eq!(edited.id, light.id);
    assert_eq!(edited.name, light.name);
    assert_eq!(edited.palette.canvas, color("#13579b"));
    assert_eq!(edited.syntax, light.syntax);
    assert_eq!(
        stored_themes(&store)
            .iter()
            .find(|theme| theme.id == light.id)
            .unwrap()
            .palette
            .canvas,
        color("#13579b")
    );
}

#[test]
fn import_export_keyboard_focus_geometry_and_notices_fit_small_viewports() {
    for (viewport, keyboard, dark) in [
        ((390.0, 844.0), 0.0, false),
        ((360.0, 640.0), 0.0, false),
        ((390.0, 844.0), 300.0, false),
        ((360.0, 640.0), 240.0, false),
        ((360.0, 640.0), 240.0, true),
    ] {
        let root = fixture();
        let store = MemorySettings::new();
        let existing = fixture_theme("custom:keys", "键盘主题", ThemeCategory::Light);
        seed_store(&store, std::slice::from_ref(&existing));
        let incoming = fixture_theme("custom:key-import", "键盘导入", ThemeCategory::Light);
        let io = FakeThemeFileIo::new();
        io.queue_open(ThemeFileOpenOutcome::Opened(
            theme_file_to_json(&incoming).into_bytes(),
        ));
        io.queue_save(ThemeFileSaveOutcome::Saved);
        let mut rt = launch_with(&root, store.clone(), &io, dark, viewport);
        if keyboard > 0.0 {
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.1);
        }
        let visible = (viewport.0, viewport.1 - keyboard);
        open_settings(&mut rt);
        open_picker(&mut rt);

        let selector = rt.find_by_role("dialog", strings::THEME).expect("selector");
        assert_rect_inside(
            selector.rect,
            visible,
            &format!("theme selector {viewport:?} keyboard {keyboard} dark {dark}"),
        );
        let import = rt
            .find_by_role("button", strings::THEME_IMPORT)
            .expect("import button");
        assert!(import.focusable);
        assert_rect_inside(
            import.rect,
            visible,
            &format!("import button {viewport:?} keyboard {keyboard}"),
        );

        // Keyboard Return on the focused import action starts the picker and shows a fixed notice.
        rt.focus_by_role("button", strings::THEME_IMPORT);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert_eq!(io.open_calls(), 1);
        let export_label = strings::theme_export_label(&existing.name);
        reveal_picker_element(&mut rt, "button", &export_label, visible);
        let export = rt
            .find_by_role("button", &export_label)
            .expect("export button");
        assert!(export.focusable);
        assert_rect_inside(
            export.rect,
            visible,
            &format!("export button {viewport:?} keyboard {keyboard}"),
        );
        let import_notice = strings::theme_imported(&incoming.name);
        let notice = rt
            .find_by_role("status", &import_notice)
            .expect("import success notice");
        assert_rect_inside(
            notice.rect,
            visible,
            &format!("import notice {viewport:?} keyboard {keyboard}"),
        );

        // Keyboard Return on export saves the exact theme and replaces the notice.
        rt.focus_by_role("button", &export_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert_eq!(io.save_calls().len(), 1);
        let export_notice = strings::theme_exported(&existing.name);
        let notice = rt
            .find_by_role("status", &export_notice)
            .expect("export success notice");
        assert_rect_inside(
            notice.rect,
            visible,
            &format!("export notice {viewport:?} keyboard {keyboard}"),
        );

        // Escape closes the selector and clears its transient notice; focus returns to the theme entry.
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::THEME).is_err());
        expect_no_notice(&rt, &export_notice);
        let entry = rt
            .find_by_role("button", strings::THEME)
            .expect("theme entry after Escape");
        assert!(entry.focused, "focus returns to the settings theme entry");
    }
}
