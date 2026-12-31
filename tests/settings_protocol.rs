//! Supplementary protocol tests (listed in docs/amarkdown-audit.md): settings
//! parse/serialize/defaults/fallback (including theme slots, the versioned custom-theme
//! collection and theme motion settings), theme resolution/slot fallback, in-memory store
//! sharing, and Rust wire-result mappings matching the Kotlin bridge literals.

use amarkdown::settings::{
    AppSettings, AppearanceMode, FontSize, KEY_APPEARANCE, KEY_FONT_SIZE, KEY_WRAP_CODE,
    MemorySettings, SettingsError, SettingsStore, settings_result_from_wire,
};
use amarkdown::share::{ShareError, Sharer, UnavailableSharer, share_result_from_wire};
use amarkdown::surface::AppSurface;
use amarkdown::wire::{settings as settings_wire, share as share_wire};

#[test]
fn defaults_parse_serialize_and_effective_appearance() {
    let defaults = AppSettings::default();
    assert_eq!(defaults.appearance, AppearanceMode::System);
    assert_eq!(defaults.font_size, FontSize::Standard);
    assert!(defaults.wrap_code);

    assert_eq!(AppearanceMode::System.as_str(), "system");
    assert_eq!(AppearanceMode::Light.as_str(), "light");
    assert_eq!(AppearanceMode::Dark.as_str(), "dark");
    for mode in [
        AppearanceMode::System,
        AppearanceMode::Light,
        AppearanceMode::Dark,
    ] {
        assert_eq!(AppearanceMode::parse(mode.as_str()), Some(mode));
    }
    assert_eq!(AppearanceMode::parse("AUTO"), None);
    assert_eq!(AppearanceMode::parse(""), None);
    assert_eq!(AppearanceMode::parse("   "), None);
    assert_eq!(AppearanceMode::parse("\t\n"), None);
    assert!(!AppearanceMode::System.effective_dark(false));
    assert!(AppearanceMode::System.effective_dark(true));
    assert!(!AppearanceMode::Light.effective_dark(true));
    assert!(AppearanceMode::Dark.effective_dark(false));

    assert_eq!(FontSize::Standard.as_str(), "standard");
    assert_eq!(FontSize::Large.as_str(), "large");
    assert_eq!(FontSize::ExtraLarge.as_str(), "extra_large");
    for size in [FontSize::Standard, FontSize::Large, FontSize::ExtraLarge] {
        assert_eq!(FontSize::parse(size.as_str()), Some(size));
    }
    assert_eq!(FontSize::parse("huge"), None);
    assert_eq!(FontSize::parse(""), None);
    assert_eq!(FontSize::parse("  large\t"), None);
    assert_eq!(FontSize::Standard.scale(), 1.0);
    assert!((FontSize::Large.scale() - 1.15).abs() < 1e-6);
    assert!((FontSize::ExtraLarge.scale() - 1.30).abs() < 1e-6);
}

#[test]
fn app_settings_load_falls_back_per_field_and_preserves_valid_values() {
    let store = MemorySettings::new();
    store.set(KEY_APPEARANCE, "dark").unwrap();
    store.set(KEY_FONT_SIZE, "not-a-size").unwrap();
    // wrap_code missing.
    let loaded = AppSettings::load(&store);
    assert_eq!(loaded.appearance, AppearanceMode::Dark);
    assert_eq!(loaded.font_size, FontSize::Standard);
    assert!(loaded.wrap_code);

    let store = MemorySettings::new();
    store.set(KEY_APPEARANCE, "neon").unwrap();
    store.set(KEY_FONT_SIZE, "extra_large").unwrap();
    store.set(KEY_WRAP_CODE, "false").unwrap();
    let loaded = AppSettings::load(&store);
    assert_eq!(loaded.appearance, AppearanceMode::System);
    assert_eq!(loaded.font_size, FontSize::ExtraLarge);
    assert!(!loaded.wrap_code);

    let store = MemorySettings::new();
    store.set(KEY_APPEARANCE, "light").unwrap();
    store.set(KEY_FONT_SIZE, "large").unwrap();
    store.set(KEY_WRAP_CODE, "maybe").unwrap();
    let loaded = AppSettings::load(&store);
    assert_eq!(loaded.appearance, AppearanceMode::Light);
    assert_eq!(loaded.font_size, FontSize::Large);
    assert!(loaded.wrap_code);
    assert_eq!(loaded.wrap_code_value(), "true");
    let off = AppSettings {
        wrap_code: false,
        ..loaded
    };
    assert_eq!(off.wrap_code_value(), "false");
    // Blank/whitespace stored values are malformed and fall back per field.
    let blanks = MemorySettings::new();
    blanks.set(KEY_APPEARANCE, "").unwrap();
    blanks.set(KEY_FONT_SIZE, "   ").unwrap();
    blanks.set(KEY_WRAP_CODE, "\t").unwrap();
    let loaded = AppSettings::load(&blanks);
    assert_eq!(loaded, AppSettings::default());
}

#[test]
fn memory_settings_clone_shares_values_and_roundtrips() {
    let store = MemorySettings::new();
    let clone = store.clone();
    assert_eq!(clone.get(KEY_APPEARANCE), None);
    store.set(KEY_APPEARANCE, "light").unwrap();
    store.set(KEY_FONT_SIZE, "large").unwrap();
    store.set(KEY_WRAP_CODE, "false").unwrap();
    assert_eq!(clone.get(KEY_APPEARANCE).as_deref(), Some("light"));
    assert_eq!(clone.get(KEY_FONT_SIZE).as_deref(), Some("large"));
    assert_eq!(clone.get(KEY_WRAP_CODE).as_deref(), Some("false"));
    let loaded = AppSettings::load(&clone);
    assert_eq!(loaded.appearance, AppearanceMode::Light);
    assert_eq!(loaded.font_size, FontSize::Large);
    assert!(!loaded.wrap_code);
}

/// Minimal failing store verifying trait error types and non-panicking writes.
struct FailingStore;
impl SettingsStore for FailingStore {
    fn get(&self, _key: &str) -> Option<String> {
        None
    }
    fn set(&self, _key: &str, _value: &str) -> Result<(), SettingsError> {
        Err(SettingsError::Failed)
    }
}

#[test]
fn settings_wire_mapping_matches_kotlin_literals_and_fails_safely() {
    assert_eq!(settings_wire::RESULT_OK, "ok");
    assert_eq!(settings_wire::RESULT_UNAVAILABLE, "unavailable");
    assert_eq!(settings_wire::RESULT_FAILED, "failed");
    assert_eq!(settings_result_from_wire("ok"), Ok(()));
    assert_eq!(
        settings_result_from_wire("unavailable"),
        Err(SettingsError::Unavailable)
    );
    assert_eq!(
        settings_result_from_wire("failed"),
        Err(SettingsError::Failed)
    );
    assert_eq!(
        settings_result_from_wire("something_else"),
        Err(SettingsError::Failed)
    );
    assert_eq!(settings_result_from_wire(""), Err(SettingsError::Failed));
    let err = FailingStore.set(KEY_WRAP_CODE, "true").unwrap_err();
    assert_eq!(err, SettingsError::Failed);
}

#[test]
fn share_wire_mapping_matches_kotlin_literals_and_default_sharer_is_unavailable() {
    assert_eq!(share_wire::RESULT_OK, "ok");
    assert_eq!(share_wire::RESULT_UNAVAILABLE, "unavailable");
    assert_eq!(share_wire::RESULT_FAILED, "failed");
    assert_eq!(share_result_from_wire("ok"), Ok(()));
    assert_eq!(
        share_result_from_wire("unavailable"),
        Err(ShareError::Unavailable)
    );
    assert_eq!(share_result_from_wire("failed"), Err(ShareError::Failed));
    assert_eq!(share_result_from_wire("unknown"), Err(ShareError::Failed));
    assert_eq!(
        ShareError::Unavailable,
        UnavailableSharer.share("note.md", "# hi").unwrap_err()
    );
}

// ---------------------------------------------------------------------------------------------
// Theme model, theme slots, custom-theme collection and theme motion settings (ticket 03).
// ---------------------------------------------------------------------------------------------

use amarkdown::settings::{
    KEY_CUSTOM_THEMES, KEY_THEME_DARK, KEY_THEME_LIGHT, KEY_THEME_MOTION_DISABLE_LARGE_FILES,
    KEY_THEME_MOTION_INTENSITY, KEY_THEME_MOTION_PAUSE_BACKGROUND, KEY_THEME_MOTION_PAUSE_TYPING,
    KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, MOTION_LARGE_FILE_BYTES, MOTION_LARGE_FILE_CHARS,
    MOTION_TYPING_PAUSE_SECONDS, ThemeMotionIntensity, ThemeMotionSettings,
};
use amarkdown::strings;
use amarkdown::theme::{
    CUSTOM_THEMES_VERSION, CustomTheme, STUDY_DARK_ID, STUDY_LIGHT_ID, StudyPalette, StudyTheme,
    ThemeCategory, ThemeNameError, ThemeSyntaxPalette, builtin_preset, builtin_presets,
    custom_themes_from_json, custom_themes_to_json, is_opaque_hex_color, next_custom_theme_id,
    presets_for_category, resolve_preset, slot_accepts, study_kit, unique_theme_name,
    validate_custom_theme_name,
};

fn test_hex(value: &str) -> rune::Color {
    rune::color::hex(value).expect("valid test hex")
}

fn custom_theme(id: &str, name: &str, category: ThemeCategory) -> CustomTheme {
    let mut palette = StudyPalette::for_theme(category == ThemeCategory::Dark);
    if category == ThemeCategory::Dark {
        palette.canvas = test_hex("#101828");
        palette.accent = test_hex("#38bdf8");
    } else {
        palette.canvas = test_hex("#dbe4ff");
        palette.accent = test_hex("#1d4ed8");
    }
    let mut syntax = ThemeSyntaxPalette::from_kit(&study_kit(true));
    syntax.keyword = test_hex("#7c3aed");
    CustomTheme::new(id, name, category, palette, syntax)
}

#[test]
fn theme_slot_and_motion_defaults_roundtrip_enum_values() {
    assert_eq!(CUSTOM_THEMES_VERSION, 1);
    assert_eq!(STUDY_LIGHT_ID, "study-light");
    assert_eq!(STUDY_DARK_ID, "study-dark");
    assert_eq!(ThemeCategory::Light.as_str(), "light");
    assert_eq!(ThemeCategory::Dark.as_str(), "dark");
    for category in [ThemeCategory::Light, ThemeCategory::Dark] {
        assert_eq!(ThemeCategory::parse(category.as_str()), Some(category));
    }
    for invalid in ["", " ", "Light", "dark ", "system", "neon"] {
        assert_eq!(ThemeCategory::parse(invalid), None, "{invalid:?}");
    }

    let defaults = AppSettings::default();
    assert_eq!(defaults.light_theme, STUDY_LIGHT_ID);
    assert_eq!(defaults.dark_theme, STUDY_DARK_ID);
    assert!(defaults.custom_themes.is_empty());
    let motion = ThemeMotionSettings::default();
    assert_eq!(motion, defaults.theme_motion);
    assert_eq!(motion.intensity, ThemeMotionIntensity::Gentle);
    assert!(motion.respect_reduced_motion);
    assert!(motion.pause_while_typing);
    assert!(motion.pause_in_background);
    assert!(!motion.disable_large_files);
    assert_eq!(MOTION_LARGE_FILE_BYTES, 64 * 1024);
    assert_eq!(MOTION_LARGE_FILE_CHARS, 30_000);
    assert!((MOTION_TYPING_PAUSE_SECONDS - 1.5).abs() < f64::EPSILON);

    for (intensity, raw) in [
        (ThemeMotionIntensity::Gentle, "gentle"),
        (ThemeMotionIntensity::Full, "full"),
        (ThemeMotionIntensity::Off, "off"),
    ] {
        assert_eq!(intensity.as_str(), raw);
        assert_eq!(ThemeMotionIntensity::parse(raw), Some(intensity));
    }
    for invalid in ["", " ", "Gentle", "full ", "slow"] {
        assert_eq!(ThemeMotionIntensity::parse(invalid), None, "{invalid:?}");
    }

    let mut surface = AppSurface::default();
    surface.open_theme_selector();
    assert!(
        !surface.theme_selector_open(),
        "library theme selector requires an open settings dialog"
    );
    surface.open_settings();
    surface.open_theme_selector();
    assert!(surface.theme_selector_open());
    surface.show_library();
    assert!(
        !surface.theme_selector_open(),
        "screen changes clear the theme selector"
    );
    surface.open_settings();
    surface.open_theme_selector();
    surface.close_settings();
    assert!(
        !surface.theme_selector_open(),
        "closing settings also closes the theme selector"
    );

    surface.open_document();
    surface.open_theme_selector();
    assert!(
        surface.theme_selector_open() && !surface.settings_open(),
        "preview top bar opens the selector directly without settings"
    );
    surface.open_outline();
    assert!(
        !surface.theme_selector_open() && surface.outline_open(),
        "opening another overlay closes the direct selector"
    );
    surface.open_theme_selector();
    assert!(
        surface.theme_selector_open() && !surface.outline_open(),
        "direct selector closes the outline sheet"
    );
    surface.enter_reading();
    surface.open_theme_selector();
    assert!(
        !surface.theme_selector_open(),
        "reading mode does not open the theme selector"
    );
    surface.exit_reading();
    surface.enter_edit();
    surface.open_theme_selector();
    assert!(
        surface.theme_selector_open() && !surface.settings_open(),
        "edit top bar opens the selector directly"
    );
    surface.show_preview();
    assert!(
        !surface.theme_selector_open(),
        "screen changes clear a direct selector"
    );
}

#[test]
fn app_settings_loads_theme_slots_custom_themes_and_motion_per_field() {
    let light = custom_theme("custom:aurora", "极光", ThemeCategory::Light);
    let dark = custom_theme("custom:midnight", "夜岚", ThemeCategory::Dark);
    let collection = custom_themes_to_json(&[light.clone(), dark.clone()]);

    let store = MemorySettings::new();
    store.set(KEY_CUSTOM_THEMES, &collection).unwrap();
    store.set(KEY_THEME_LIGHT, &light.id).unwrap();
    store.set(KEY_THEME_DARK, &dark.id).unwrap();
    store.set(KEY_THEME_MOTION_INTENSITY, "full").unwrap();
    store
        .set(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, "false")
        .unwrap();
    store.set(KEY_THEME_MOTION_PAUSE_TYPING, "bogus").unwrap();
    store
        .set(KEY_THEME_MOTION_PAUSE_BACKGROUND, "false")
        .unwrap();
    // disable_large_files stays missing.
    let loaded = AppSettings::load(&store);
    assert_eq!(loaded.custom_themes.len(), 2);
    assert_eq!(loaded.custom_themes[0].id, light.id);
    assert_eq!(loaded.custom_themes[0].name, light.name);
    assert_eq!(loaded.custom_themes[0].category, ThemeCategory::Light);
    assert_eq!(loaded.custom_themes[0].palette, light.palette);
    assert_eq!(loaded.custom_themes[0].syntax.keyword, light.syntax.keyword);
    assert_eq!(loaded.custom_themes[1].id, dark.id);
    assert_eq!(loaded.custom_themes[1].name, dark.name);
    assert_eq!(loaded.custom_themes[1].category, ThemeCategory::Dark);
    assert_eq!(loaded.custom_themes[1].palette, dark.palette);
    assert_eq!(loaded.light_theme, light.id);
    assert_eq!(loaded.dark_theme, dark.id);
    assert_eq!(loaded.theme_motion.intensity, ThemeMotionIntensity::Full);
    assert!(!loaded.theme_motion.respect_reduced_motion);
    assert!(
        loaded.theme_motion.pause_while_typing,
        "invalid protection switch falls back to enabled"
    );
    assert!(!loaded.theme_motion.pause_in_background);
    assert!(!loaded.theme_motion.disable_large_files);

    // Wrong-category, unknown, built-in-colliding and missing slots fall back independently.
    let invalid = MemorySettings::new();
    invalid.set(KEY_THEME_LIGHT, STUDY_DARK_ID).unwrap();
    invalid.set(KEY_THEME_DARK, "custom:missing").unwrap();
    invalid.set(KEY_THEME_MOTION_INTENSITY, "fast").unwrap();
    invalid
        .set(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, "no")
        .unwrap();
    invalid.set(KEY_THEME_MOTION_PAUSE_TYPING, "FALSE").unwrap();
    invalid.set(KEY_THEME_MOTION_PAUSE_BACKGROUND, "").unwrap();
    invalid
        .set(KEY_THEME_MOTION_DISABLE_LARGE_FILES, "0")
        .unwrap();
    let loaded = AppSettings::load(&invalid);
    assert_eq!(loaded.light_theme, STUDY_LIGHT_ID);
    assert_eq!(loaded.dark_theme, STUDY_DARK_ID);
    assert!(loaded.custom_themes.is_empty());
    assert_eq!(loaded.theme_motion, ThemeMotionSettings::default());

    // Invalid custom-theme collection falls back to empty, so custom slots also fall back.
    let broken = MemorySettings::new();
    broken.set(KEY_CUSTOM_THEMES, "{not-json").unwrap();
    broken.set(KEY_THEME_LIGHT, &light.id).unwrap();
    broken.set(KEY_THEME_DARK, &dark.id).unwrap();
    let loaded = AppSettings::load(&broken);
    assert!(loaded.custom_themes.is_empty());
    assert_eq!(loaded.light_theme, STUDY_LIGHT_ID);
    assert_eq!(loaded.dark_theme, STUDY_DARK_ID);

    // A collection with one valid and one invalid theme is rejected as a whole at load time.
    let mixed_store = MemorySettings::new();
    let mut bad = light.clone();
    bad.id = "bad id".into();
    mixed_store
        .set(
            KEY_CUSTOM_THEMES,
            &custom_themes_to_json(&[light.clone(), bad]),
        )
        .unwrap();
    mixed_store.set(KEY_THEME_LIGHT, &light.id).unwrap();
    let loaded = AppSettings::load(&mixed_store);
    assert!(loaded.custom_themes.is_empty());
    assert_eq!(loaded.light_theme, STUDY_LIGHT_ID);

    // Built-in IDs are reserved and never parsed into custom collections; cross-category
    // slots fall back independently to the matching 书房 preset.
    let reserved_builtin = custom_theme(STUDY_LIGHT_ID, "冒名", ThemeCategory::Light);
    let mixed = MemorySettings::new();
    mixed
        .set(
            KEY_CUSTOM_THEMES,
            &custom_themes_to_json(&[reserved_builtin]),
        )
        .unwrap();
    mixed.set(KEY_THEME_LIGHT, STUDY_DARK_ID).unwrap();
    mixed.set(KEY_THEME_DARK, STUDY_LIGHT_ID).unwrap();
    let loaded = AppSettings::load(&mixed);
    assert!(loaded.custom_themes.is_empty());
    assert_eq!(loaded.light_theme, STUDY_LIGHT_ID);
    assert_eq!(loaded.dark_theme, STUDY_DARK_ID);
}

#[test]
fn set_theme_slot_persists_valid_choice_and_keeps_memory_on_write_failure() {
    let light = custom_theme("custom:aurora", "极光", ThemeCategory::Light);
    let dark = custom_theme("custom:midnight", "夜岚", ThemeCategory::Dark);
    let store = MemorySettings::new();

    let mut settings = AppSettings {
        custom_themes: vec![light.clone(), dark.clone()],
        ..AppSettings::default()
    };
    settings.set_theme_slot(ThemeCategory::Light, &light.id, &store);
    settings.set_theme_slot(ThemeCategory::Dark, &dark.id, &store);
    assert_eq!(settings.light_theme, light.id);
    assert_eq!(settings.dark_theme, dark.id);
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(light.id.as_str())
    );
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(dark.id.as_str()));

    // Wrong-category and unknown IDs are rejected to the matching Study preset.
    settings.set_theme_slot(ThemeCategory::Light, &dark.id, &store);
    settings.set_theme_slot(ThemeCategory::Dark, "custom:missing", &store);
    assert_eq!(settings.light_theme, STUDY_LIGHT_ID);
    assert_eq!(settings.dark_theme, STUDY_DARK_ID);
    assert_eq!(store.get(KEY_THEME_LIGHT).as_deref(), Some(STUDY_LIGHT_ID));
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(STUDY_DARK_ID));

    settings.set_theme_slot(ThemeCategory::Light, &light.id, &FailingStore);
    settings.set_theme_slot(ThemeCategory::Dark, &dark.id, &FailingStore);
    assert_eq!(settings.light_theme, light.id);
    assert_eq!(settings.dark_theme, dark.id);
    assert_eq!(AppSettings::load(&FailingStore).light_theme, STUDY_LIGHT_ID);
}

#[test]
fn select_theme_card_switches_appearance_when_category_differs() {
    let light = custom_theme("custom:aurora", "极光", ThemeCategory::Light);
    let dark = custom_theme("custom:midnight", "夜岚", ThemeCategory::Dark);
    let store = MemorySettings::new();
    let mut settings = AppSettings {
        custom_themes: vec![light.clone(), dark.clone()],
        ..AppSettings::default()
    };

    // Same category keeps follow-system and only writes the matching slot.
    settings
        .select_theme_card(ThemeCategory::Light, &light.id, false, &store)
        .unwrap();
    assert_eq!(settings.appearance, AppearanceMode::System);
    assert_eq!(settings.light_theme, light.id);
    assert_eq!(settings.dark_theme, STUDY_DARK_ID);
    assert_eq!(store.get(KEY_APPEARANCE), None);

    // Selecting the other category fixes the appearance to that category immediately.
    settings
        .select_theme_card(ThemeCategory::Dark, &dark.id, false, &store)
        .unwrap();
    assert_eq!(settings.appearance, AppearanceMode::Dark);
    assert_eq!(settings.dark_theme, dark.id);
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
    assert!(settings.effective_dark(false));

    settings
        .select_theme_card(ThemeCategory::Light, &light.id, true, &store)
        .unwrap();
    assert_eq!(settings.appearance, AppearanceMode::Light);
    assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("light"));
    assert!(!settings.effective_dark(true));

    // Write failure keeps both the slot and appearance switch in memory.
    let mut failing = AppSettings {
        custom_themes: vec![light, dark.clone()],
        ..AppSettings::default()
    };
    let result = failing.select_theme_card(ThemeCategory::Dark, &dark.id, false, &FailingStore);
    assert_eq!(result, Err(SettingsError::Failed));
    assert_eq!(failing.appearance, AppearanceMode::Dark);
    assert_eq!(failing.dark_theme, dark.id);
}

#[test]
fn theme_motion_setters_persist_each_key_and_keep_memory_on_write_failure() {
    let store = MemorySettings::new();
    let mut settings = AppSettings::default();
    settings.set_theme_motion_intensity(ThemeMotionIntensity::Full, &store);
    settings.set_theme_motion_respect_reduced_motion(false, &store);
    settings.set_theme_motion_pause_typing(false, &store);
    settings.set_theme_motion_pause_background(false, &store);
    settings.set_theme_motion_disable_large_files(false, &store);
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
        store.get(KEY_THEME_MOTION_PAUSE_TYPING).as_deref(),
        Some("false")
    );
    assert_eq!(
        store.get(KEY_THEME_MOTION_PAUSE_BACKGROUND).as_deref(),
        Some("false")
    );
    assert_eq!(
        store.get(KEY_THEME_MOTION_DISABLE_LARGE_FILES).as_deref(),
        Some("false")
    );
    let loaded = AppSettings::load(&store);
    assert_eq!(loaded.theme_motion.intensity, ThemeMotionIntensity::Full);
    assert!(!loaded.theme_motion.respect_reduced_motion);
    assert!(!loaded.theme_motion.pause_while_typing);
    assert!(!loaded.theme_motion.pause_in_background);
    assert!(!loaded.theme_motion.disable_large_files);

    settings.set_theme_motion_intensity(ThemeMotionIntensity::Off, &FailingStore);
    settings.set_theme_motion_respect_reduced_motion(true, &FailingStore);
    settings.set_theme_motion_pause_typing(true, &FailingStore);
    settings.set_theme_motion_pause_background(true, &FailingStore);
    settings.set_theme_motion_disable_large_files(true, &FailingStore);
    assert_eq!(settings.theme_motion.intensity, ThemeMotionIntensity::Off);
    assert!(settings.theme_motion.respect_reduced_motion);
    assert!(settings.theme_motion.pause_while_typing);
    assert!(settings.theme_motion.pause_in_background);
    assert!(settings.theme_motion.disable_large_files);
    assert_eq!(
        AppSettings::load(&FailingStore).theme_motion,
        ThemeMotionSettings::default()
    );
}

#[test]
fn custom_theme_collection_json_roundtrips_and_rejects_invalid_data() {
    let light = custom_theme("custom:aurora", "极光", ThemeCategory::Light);
    let dark = custom_theme("custom:midnight", "夜岚", ThemeCategory::Dark);
    let themes = vec![light.clone(), dark.clone()];
    let json = custom_themes_to_json(&themes);
    assert!(
        json.contains("\"version\":1"),
        "collection is versioned JSON: {json}"
    );
    let parsed = custom_themes_from_json(&json).expect("valid collection parses");
    assert_eq!(parsed.len(), themes.len());
    for (got, want) in parsed.iter().zip(&themes) {
        assert_eq!(got.id, want.id);
        assert_eq!(got.name, want.name);
        assert_eq!(got.category, want.category);
        assert_eq!(got.palette, want.palette);
        assert_eq!(got.syntax.keyword, want.syntax.keyword);
    }
    assert_eq!(
        custom_themes_to_json(&parsed),
        json,
        "collection JSON roundtrips deterministically"
    );

    for invalid in ["", "{}", "[]", "null", "{not-json"] {
        assert_eq!(custom_themes_from_json(invalid), None, "{invalid:?}");
    }
    assert_eq!(
        custom_themes_from_json(r#"{"version":1,"themes":[]}"#),
        Some(Vec::new())
    );
    for invalid in [
        r#"{"version":2,"themes":[]}"#,
        r#"{"version":1}"#,
        r#"{"version":1,"themes":[],"extra":1}"#,
        r#"{"version":1,"themes":[{"id":"custom:x","name":"X","category":"light","syntax":{}}]}"#,
        r#"{"version":1,"themes":[{"id":"custom:x","name":"","category":"light","palette":{},"syntax":{}}]}"#,
        r#"{"version":1,"themes":[{"id":"study-light","name":"X","category":"light","palette":{},"syntax":{}}]}"#,
    ] {
        assert_eq!(custom_themes_from_json(invalid), None, "{invalid:?}");
    }
    assert_eq!(
        custom_themes_from_json(&json.replacen("\"version\":1", "\"version\":2", 1)),
        None
    );
    assert_eq!(
        custom_themes_from_json(&json.replacen(
            "\"category\":\"light\"",
            "\"category\":\"neon\"",
            1
        )),
        None,
        "invalid category rejected"
    );
    assert_eq!(
        custom_themes_from_json(&json.replacen("\"#", "\"#g", 1)),
        None,
        "invalid color rejected"
    );
    assert_eq!(
        custom_themes_from_json(&custom_themes_to_json(&[light.clone(), light.clone()])),
        None,
        "duplicate custom theme IDs rejected"
    );
    assert_eq!(
        custom_themes_from_json(&custom_themes_to_json(&[custom_theme(
            STUDY_LIGHT_ID,
            "冒名",
            ThemeCategory::Light
        )])),
        None,
        "built-in ID namespace is reserved"
    );
    let mut bad_name = light.clone();
    for name in [" 极光", "极光 ", "极\n光", &"光".repeat(65)] {
        bad_name.name = name.to_owned();
        assert_eq!(
            custom_themes_from_json(&custom_themes_to_json(&[bad_name.clone()])),
            None,
            "invalid name {name:?}"
        );
    }
    let mut bad_id = light.clone();
    for id in [
        " custom:pad",
        "custom:pad ",
        "custom:has space",
        "custom:line\nbreak",
        &"x".repeat(65),
    ] {
        bad_id.id = id.to_owned();
        assert_eq!(
            custom_themes_from_json(&custom_themes_to_json(&[bad_id.clone()])),
            None,
            "invalid id {id:?}"
        );
    }
    for invalid in [
        json.replacen(
            "\"id\":\"custom:aurora\"",
            "\"extra\":1,\"id\":\"custom:aurora\"",
            1,
        ),
        json.replacen("\"palette\":{", "\"palette\":{\"extra\":\"#000000\",", 1),
        json.replacen("\"syntax\":{", "\"syntax\":{\"extra\":\"#000000\",", 1),
        json.replacen("\"id\":\"custom:aurora\"", "\"id\":123", 1),
        json.replacen("\"canvas\":\"#", "\"canvas\":\"#00", 1),
        r#"{"version":1,"themes":["not-an-object"]}"#.to_owned(),
    ] {
        assert_eq!(
            custom_themes_from_json(&invalid),
            None,
            "invalid collection shape rejected: {invalid}"
        );
    }
}

#[test]
fn study_theme_resolution_uses_effective_category_slot_and_font_size() {
    let light = custom_theme("custom:aurora", "极光", ThemeCategory::Light);
    let dark = custom_theme("custom:midnight", "夜岚", ThemeCategory::Dark);
    let mut settings = AppSettings {
        custom_themes: vec![light.clone(), dark.clone()],
        ..AppSettings::default()
    };
    settings.set_theme_slot(ThemeCategory::Light, &light.id, &MemorySettings::new());
    settings.set_theme_slot(ThemeCategory::Dark, &dark.id, &MemorySettings::new());

    // Follow system resolves the two slots independently.
    let follow_light = StudyTheme::resolve(&settings, false);
    assert_eq!(follow_light.palette, light.palette);
    let follow_dark = StudyTheme::resolve(&settings, true);
    assert_eq!(follow_dark.palette, dark.palette);
    assert!(follow_dark.kit.dark);
    assert!(!follow_light.kit.dark);

    // Fixed appearance uses only its matching category slot.
    settings.appearance = AppearanceMode::Light;
    let forced_light = StudyTheme::resolve(&settings, true);
    assert_eq!(forced_light.palette, light.palette);
    assert!(!forced_light.kit.dark);
    settings.appearance = AppearanceMode::Dark;
    let forced_dark = StudyTheme::resolve(&settings, false);
    assert_eq!(forced_dark.palette, dark.palette);
    assert!(forced_dark.kit.dark);

    // Document font size still scales the resolved preset.
    settings.font_size = FontSize::ExtraLarge;
    let scaled = StudyTheme::resolve(&settings, true);
    assert!((scaled.font_scale - 1.30).abs() < 1e-6);
    assert!(scaled.editor_line_height() > 24.0);

    // Missing/wrong-category selections fall back to Study in that category.
    settings.appearance = AppearanceMode::System;
    settings.light_theme = "custom:missing".into();
    settings.dark_theme = STUDY_LIGHT_ID.into();
    assert_eq!(
        StudyTheme::resolve(&settings, false).palette,
        StudyPalette::light()
    );
    assert_eq!(
        StudyTheme::resolve(&settings, true).palette,
        StudyPalette::dark()
    );

    // Defaults resolve exactly to the existing Study themes.
    let defaults = AppSettings::default();
    let light_default = StudyTheme::resolve(&defaults, false);
    let legacy_light = StudyTheme::for_theme_with_font_size(false, FontSize::Standard);
    assert_eq!(light_default.palette, legacy_light.palette);
    assert_eq!(light_default.syntax, legacy_light.syntax);
    assert_eq!(
        light_default.editor_kit.metrics.text_area,
        legacy_light.editor_kit.metrics.text_area
    );
    let dark_default = StudyTheme::resolve(&defaults, true);
    let legacy_dark = StudyTheme::for_theme(true);
    assert_eq!(dark_default.palette, legacy_dark.palette);
    assert_eq!(dark_default.syntax, legacy_dark.syntax);
}

const UPSTREAM_THEMES: [(&str, &str, ThemeCategory); 50] = [
    ("ayu-light", strings::THEME_AYU_LIGHT, ThemeCategory::Light),
    (
        "catppuccin-latte",
        strings::THEME_CATPPUCCIN_LATTE,
        ThemeCategory::Light,
    ),
    (
        "everforest-light",
        strings::THEME_EVERFOREST_LIGHT,
        ThemeCategory::Light,
    ),
    ("light", strings::THEME_GITBOOK_TEAL, ThemeCategory::Light),
    (
        "graphite",
        strings::THEME_GRAPHITE_LIGHT,
        ThemeCategory::Light,
    ),
    (
        "gruvbox-light",
        strings::THEME_GRUVBOX_LIGHT,
        ThemeCategory::Light,
    ),
    ("pine-ink", strings::THEME_PINE_INK, ThemeCategory::Light),
    (
        "rose-pine-dawn",
        strings::THEME_ROSE_PINE_DAWN,
        ThemeCategory::Light,
    ),
    (
        "solarized-light",
        strings::THEME_SOLARIZED_LIGHT,
        ThemeCategory::Light,
    ),
    (
        "tokyo-night-light",
        strings::THEME_TOKYO_NIGHT_LIGHT,
        ThemeCategory::Light,
    ),
    (
        "ulysses",
        strings::THEME_ULYSSES_LIGHT,
        ThemeCategory::Light,
    ),
    (
        "begonia-letter",
        strings::THEME_BEGONIA_LETTER,
        ThemeCategory::Light,
    ),
    ("airmail", strings::THEME_AIRMAIL, ThemeCategory::Light),
    (
        "sakura-breeze",
        strings::THEME_SAKURA_BREEZE,
        ThemeCategory::Light,
    ),
    (
        "moonlit-sakura",
        strings::THEME_MOONLIT_SAKURA,
        ThemeCategory::Light,
    ),
    (
        "planetary-atlas",
        strings::THEME_PLANETARY_ATLAS,
        ThemeCategory::Light,
    ),
    (
        "konoha-dawn",
        strings::THEME_KONOHA_DAWN,
        ThemeCategory::Light,
    ),
    (
        "konoha-scroll",
        strings::THEME_KONOHA_SCROLL,
        ThemeCategory::Light,
    ),
    (
        "violet-diary",
        strings::THEME_VIOLET_DIARY,
        ThemeCategory::Dark,
    ),
    ("ayu-dark", strings::THEME_AYU_DARK, ThemeCategory::Dark),
    ("ayu-mirage", strings::THEME_AYU_MIRAGE, ThemeCategory::Dark),
    ("dark", strings::THEME_CADMIUM_DARK, ThemeCategory::Dark),
    (
        "catppuccin-mocha",
        strings::THEME_CATPPUCCIN_MOCHA,
        ThemeCategory::Dark,
    ),
    ("cyberdream", strings::THEME_CYBERDREAM, ThemeCategory::Dark),
    ("dracula", strings::THEME_DRACULA, ThemeCategory::Dark),
    (
        "everforest-dark",
        strings::THEME_EVERFOREST_DARK,
        ThemeCategory::Dark,
    ),
    (
        "gruvbox-dark",
        strings::THEME_GRUVBOX_DARK,
        ThemeCategory::Dark,
    ),
    (
        "horizon-dark",
        strings::THEME_HORIZON_DARK,
        ThemeCategory::Dark,
    ),
    ("kanagawa", strings::THEME_KANAGAWA, ThemeCategory::Dark),
    (
        "material-dark",
        strings::THEME_MATERIAL_DARK,
        ThemeCategory::Dark,
    ),
    (
        "monokai-pro",
        strings::THEME_MONOKAI_PRO,
        ThemeCategory::Dark,
    ),
    ("nightfox", strings::THEME_NIGHTFOX, ThemeCategory::Dark),
    ("nord", strings::THEME_NORD, ThemeCategory::Dark),
    ("one-dark", strings::THEME_ONE_DARK, ThemeCategory::Dark),
    (
        "oxocarbon-dark",
        strings::THEME_OXOCARBON_DARK,
        ThemeCategory::Dark,
    ),
    ("palenight", strings::THEME_PALENIGHT, ThemeCategory::Dark),
    ("rose-pine", strings::THEME_ROSE_PINE, ThemeCategory::Dark),
    (
        "rose-pine-moon",
        strings::THEME_ROSE_PINE_MOON,
        ThemeCategory::Dark,
    ),
    (
        "solarized-dark",
        strings::THEME_SOLARIZED_DARK,
        ThemeCategory::Dark,
    ),
    (
        "synthwave-84",
        strings::THEME_SYNTHWAVE_84,
        ThemeCategory::Dark,
    ),
    (
        "tokyo-night",
        strings::THEME_TOKYO_NIGHT,
        ThemeCategory::Dark,
    ),
    (
        "tokyo-night-storm",
        strings::THEME_TOKYO_NIGHT_STORM,
        ThemeCategory::Dark,
    ),
    (
        "night-orbit",
        strings::THEME_NIGHT_ORBIT,
        ThemeCategory::Dark,
    ),
    (
        "grand-theatre",
        strings::THEME_GRAND_THEATRE,
        ThemeCategory::Dark,
    ),
    (
        "celestial-planet",
        strings::THEME_CELESTIAL_PLANET,
        ThemeCategory::Dark,
    ),
    (
        "spiral-galaxy",
        strings::THEME_SPIRAL_GALAXY,
        ThemeCategory::Dark,
    ),
    (
        "akatsuki-night",
        strings::THEME_AKATSUKI_NIGHT,
        ThemeCategory::Dark,
    ),
    (
        "spiral-night",
        strings::THEME_SPIRAL_NIGHT,
        ThemeCategory::Dark,
    ),
    (
        "zodiac-cosmos",
        strings::THEME_ZODIAC_COSMOS,
        ThemeCategory::Dark,
    ),
    (
        "akatsuki-moon",
        strings::THEME_AKATSUKI_MOON,
        ThemeCategory::Dark,
    ),
];

#[test]
fn builtin_catalog_has_52_presets_ordered_by_category_and_reserves_all_ids() {
    let all = builtin_presets();
    assert_eq!(all.len(), 52, "Study x2 + 50 upstream presets");
    let light_count = all
        .iter()
        .filter(|preset| preset.category == ThemeCategory::Light)
        .count();
    let dark_count = all
        .iter()
        .filter(|preset| preset.category == ThemeCategory::Dark)
        .count();
    assert_eq!((light_count, dark_count), (19, 33));

    let mut expected: Vec<(String, String, ThemeCategory)> = Vec::new();
    expected.push((
        STUDY_LIGHT_ID.to_owned(),
        strings::THEME_STUDY_LIGHT.to_owned(),
        ThemeCategory::Light,
    ));
    for (id, name, category) in UPSTREAM_THEMES {
        if category == ThemeCategory::Light {
            expected.push((id.to_owned(), name.to_owned(), category));
        }
    }
    expected.push((
        STUDY_DARK_ID.to_owned(),
        strings::THEME_STUDY_DARK.to_owned(),
        ThemeCategory::Dark,
    ));
    for (id, name, category) in UPSTREAM_THEMES {
        if category == ThemeCategory::Dark {
            expected.push((id.to_owned(), name.to_owned(), category));
        }
    }
    assert_eq!(
        all.iter()
            .map(|preset| (preset.id.clone(), preset.name.clone(), preset.category))
            .collect::<Vec<_>>(),
        expected,
        "catalog follows documented light-then-dark order with Study first per category"
    );
    assert_eq!(
        all.iter()
            .map(|preset| &preset.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        52
    );
    assert_eq!(
        all.iter()
            .map(|preset| &preset.name)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        52
    );
    for (id, name, category) in &expected {
        let preset = builtin_preset(id).unwrap_or_else(|| panic!("missing builtin {id}"));
        assert_eq!(&preset.name, name);
        assert_eq!(preset.category, *category);
        assert!(
            presets_for_category(*category, &[])
                .iter()
                .any(|p| p.id == *id)
        );
    }
    assert!(builtin_preset("removed-upstream-theme").is_none());

    let light_custom = custom_theme("custom:light", "晨雾", ThemeCategory::Light);
    let dark_custom = custom_theme("custom:dark", "星河", ThemeCategory::Dark);
    let light_list = presets_for_category(
        ThemeCategory::Light,
        &[light_custom.clone(), dark_custom.clone()],
    );
    assert_eq!(light_list.len(), 20);
    assert_eq!(light_list[0].id, STUDY_LIGHT_ID);
    assert_eq!(
        light_list.last().map(|p| p.id.as_str()),
        Some("custom:light")
    );
    let dark_list = presets_for_category(
        ThemeCategory::Dark,
        &[light_custom.clone(), dark_custom.clone()],
    );
    assert_eq!(dark_list.len(), 34);
    assert_eq!(dark_list[0].id, STUDY_DARK_ID);
    assert_eq!(dark_list.last().map(|p| p.id.as_str()), Some("custom:dark"));
    for preset in &all {
        // category-scoped lookup: every built-in ID only fits its own category slot.
        let other = if preset.category == ThemeCategory::Light {
            ThemeCategory::Dark
        } else {
            ThemeCategory::Light
        };
        assert!(!slot_accepts(&preset.id, other, &[]));
        assert_eq!(
            resolve_preset(other, &preset.id, &[]),
            resolve_preset(other, "missing-id", &[])
        );
    }
    // Unknown and removed custom IDs resolve to Study in their requested category.
    assert_eq!(
        resolve_preset(
            ThemeCategory::Light,
            "custom:removed",
            std::slice::from_ref(&light_custom)
        ),
        resolve_preset(ThemeCategory::Light, "unknown", &[])
    );
    assert_eq!(
        resolve_preset(
            ThemeCategory::Dark,
            "custom:removed",
            std::slice::from_ref(&dark_custom)
        ),
        resolve_preset(ThemeCategory::Dark, "unknown", &[])
    );

    // Every built-in stable ID (50 upstream + 2 Study) is reserved against custom theme IDs.
    for (id, _, category) in &expected {
        let forged = custom_theme(id, "冒名", *category);
        assert_eq!(
            custom_themes_from_json(&custom_themes_to_json(&[forged])),
            None,
            "custom theme ID {id} must be rejected because it is reserved by a built-in"
        );
    }
    // Non-reserved custom IDs still parse.
    let parsed =
        custom_themes_from_json(&custom_themes_to_json(std::slice::from_ref(&light_custom)))
            .expect("non-builtin custom ID accepted");
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].id, light_custom.id);
    assert_eq!(parsed[0].palette, light_custom.palette);
}

/// Ticket 06 supplementary protocol test (listed in docs/amarkdown-audit.md §25): shared custom
/// theme name/colour validation rules, unique copy naming, and collection persistence/fallback.
#[test]
fn theme_editor_validation_and_custom_collection_write_rules() {
    let aurora = custom_theme("custom:aurora", "Aurora", ThemeCategory::Light);
    let dark = custom_theme("custom:dark", "夜岚", ThemeCategory::Dark);
    let themes = vec![aurora.clone(), dark.clone()];

    for (name, expected) in [
        ("", ThemeNameError::Empty),
        ("   ", ThemeNameError::Empty),
        (" Aurora", ThemeNameError::Untrimmed),
        ("Aurora ", ThemeNameError::Untrimmed),
        ("Aur\nora", ThemeNameError::Control),
        ("Aur\u{7}ora", ThemeNameError::Control),
    ] {
        assert_eq!(
            validate_custom_theme_name(name, ThemeCategory::Light, &themes, None),
            Err(expected),
            "name shape {name:?}"
        );
    }
    let exactly_64 = "主".repeat(64);
    assert_eq!(
        validate_custom_theme_name(&exactly_64, ThemeCategory::Light, &[], None),
        Ok(())
    );
    let too_long = "主".repeat(65);
    assert_eq!(
        validate_custom_theme_name(&too_long, ThemeCategory::Light, &[], None),
        Err(ThemeNameError::TooLong)
    );

    // Same-category uniqueness uses Unicode case folding (including ß/ẞ and accents), reserves
    // built-in names, ignores the renamed theme itself and is scoped to the category.
    let folded = custom_theme("custom:fold", "Straße", ThemeCategory::Light);
    let folded_themes = vec![folded.clone()];
    for duplicate in ["strasse", "STRASSE", "AURORA", "aurora"] {
        let list = if duplicate.to_ascii_lowercase().starts_with("aurora") {
            &themes
        } else {
            &folded_themes
        };
        assert_eq!(
            validate_custom_theme_name(duplicate, ThemeCategory::Light, list, None),
            Err(ThemeNameError::Duplicate),
            "folded duplicate {duplicate:?}"
        );
    }
    assert_eq!(
        validate_custom_theme_name(
            "Aurora",
            ThemeCategory::Light,
            &themes,
            Some("custom:aurora")
        ),
        Ok(()),
        "renaming/keeping the same theme's name does not conflict with itself"
    );
    assert_eq!(
        validate_custom_theme_name("Aurora", ThemeCategory::Dark, &themes, None),
        Ok(()),
        "same name is allowed in another category"
    );
    assert_eq!(
        validate_custom_theme_name(strings::THEME_STUDY_LIGHT, ThemeCategory::Light, &[], None),
        Err(ThemeNameError::Duplicate),
        "built-in names are reserved in their category"
    );
    assert_eq!(
        validate_custom_theme_name(strings::THEME_STUDY_LIGHT, ThemeCategory::Dark, &[], None),
        Ok(())
    );

    for valid in ["#000000", "#ffffff", "#AaBbCc", "#123456"] {
        assert!(is_opaque_hex_color(valid), "{valid:?} accepted");
    }
    for invalid in [
        "",
        "#abc",
        "#12345",
        "#1234567",
        "#12345678",
        "123456",
        "#12345g",
        " #123456",
        "#123456 ",
        "##12345",
    ] {
        assert!(!is_opaque_hex_color(invalid), "{invalid:?} rejected");
    }

    // Unique names keep a free base, append 副本 and increase numbering, and respect the 64 cap.
    let long = "主".repeat(64);
    let copy = unique_theme_name(strings::THEME_STUDY_LIGHT, ThemeCategory::Light, &themes);
    assert_ne!(copy, strings::THEME_STUDY_LIGHT);
    assert_eq!(
        validate_custom_theme_name(&copy, ThemeCategory::Light, &themes, None),
        Ok(())
    );
    let mut reserved = vec![
        custom_theme("custom:a", &copy, ThemeCategory::Light),
        custom_theme("custom:b", "Aurora 副本", ThemeCategory::Light),
    ];
    let second_copy = unique_theme_name("Aurora", ThemeCategory::Light, &reserved);
    assert_ne!(second_copy, "Aurora 副本");
    assert_eq!(
        validate_custom_theme_name(&second_copy, ThemeCategory::Light, &reserved, None),
        Ok(())
    );
    let truncated = unique_theme_name(&long, ThemeCategory::Light, &reserved);
    assert!(truncated.chars().count() <= 64);
    assert_eq!(
        validate_custom_theme_name(&truncated, ThemeCategory::Light, &reserved, None),
        Ok(())
    );
    let untrimmed = unique_theme_name("  极光  ", ThemeCategory::Light, &themes);
    assert_eq!(
        validate_custom_theme_name(&untrimmed, ThemeCategory::Light, &themes, None),
        Ok(()),
        "unique_theme_name trims leading/trailing whitespace before validating"
    );
    assert_eq!(untrimmed, "极光");
    let controlled = unique_theme_name("Au\u{7}rora", ThemeCategory::Light, &themes);
    assert!(
        validate_custom_theme_name(&controlled, ThemeCategory::Light, &themes, None).is_ok(),
        "unique_theme_name strips control characters instead of looping forever"
    );
    assert!(!controlled.chars().any(char::is_control));
    let all_control = unique_theme_name(" \t\u{7} ", ThemeCategory::Light, &themes);
    assert!(validate_custom_theme_name(&all_control, ThemeCategory::Light, &themes, None).is_ok());
    reserved.push(custom_theme("custom:c", &truncated, ThemeCategory::Light));
    let next_id = next_custom_theme_id(&reserved);
    assert!(next_id.starts_with("custom:"));
    assert!(builtin_preset(&next_id).is_none());
    assert!(reserved.iter().all(|theme| theme.id != next_id));

    // Custom collection upsert/delete persist changed real bytes and roll back slots on delete.
    let store = MemorySettings::new();
    let mut settings = AppSettings::default();
    let new_theme = custom_theme("custom:new", "新主题", ThemeCategory::Light);
    settings
        .upsert_custom_theme(new_theme.clone(), &store)
        .unwrap();
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(std::slice::from_ref(&new_theme)).as_str())
    );
    let renamed = CustomTheme::new(
        "custom:new",
        "改名",
        ThemeCategory::Light,
        new_theme.palette,
        new_theme.syntax,
    );
    settings
        .upsert_custom_theme(renamed.clone(), &store)
        .unwrap();
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(std::slice::from_ref(&renamed)).as_str())
    );
    settings.upsert_custom_theme(dark.clone(), &store).unwrap();
    settings
        .set_theme_slot_checked(ThemeCategory::Light, &renamed.id, &store)
        .unwrap();
    settings
        .set_theme_slot_checked(ThemeCategory::Dark, &dark.id, &store)
        .unwrap();
    settings.delete_custom_theme(&renamed.id, &store).unwrap();
    assert_eq!(settings.light_theme, STUDY_LIGHT_ID);
    assert_eq!(settings.dark_theme, dark.id);
    assert_eq!(store.get(KEY_THEME_LIGHT).as_deref(), Some(STUDY_LIGHT_ID));
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(dark.id.as_str()));

    // Store write failure keeps every in-memory collection/slot mutation.
    let initial_store = MemorySettings::new();
    let another = custom_theme("custom:another", "另一主题", ThemeCategory::Dark);
    settings
        .upsert_custom_theme(another.clone(), &FailingStore)
        .unwrap_err();
    settings
        .set_theme_slot_checked(ThemeCategory::Dark, &another.id, &FailingStore)
        .unwrap_err();
    assert!(
        settings
            .custom_themes
            .iter()
            .any(|theme| theme.id == another.id)
    );
    assert_eq!(settings.dark_theme, another.id);
    settings
        .delete_custom_theme(&another.id, &FailingStore)
        .unwrap_err();
    assert!(
        settings
            .custom_themes
            .iter()
            .all(|theme| theme.id != another.id)
    );
    assert_eq!(settings.dark_theme, STUDY_DARK_ID);
    assert_eq!(initial_store.get(KEY_CUSTOM_THEMES), None);
}
