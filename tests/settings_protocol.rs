//! Supplementary P4 protocol tests (listed in docs/amarkdown-audit.md): settings
//! parse/serialize/fallback, in-memory store sharing, and Rust wire-result mappings matching
//! the Kotlin bridge literals.

use amarkdown::settings::{
    AppSettings, AppearanceMode, FontSize, KEY_APPEARANCE, KEY_FONT_SIZE, KEY_WRAP_CODE,
    MemorySettings, SettingsError, SettingsStore, settings_result_from_wire,
};
use amarkdown::share::{ShareError, Sharer, UnavailableSharer, share_result_from_wire};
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
