//! User preferences: appearance mode, document font size and preview code-block wrapping,
//! backed by a tiny platform settings store (in-memory on host/tests, SharedPreferences on
//! Android).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::wire::settings as settings_wire;

/// Setting-store keys shared with the Android `SettingsBridge`.
pub const KEY_APPEARANCE: &str = "appearance";
pub const KEY_FONT_SIZE: &str = "font_size";
pub const KEY_WRAP_CODE: &str = "wrap_code";

/// Appearance override: follow the system or force light/dark for the whole app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppearanceMode {
    #[default]
    System,
    Light,
    Dark,
}

impl AppearanceMode {
    /// Wire/storage value written to the settings store.
    pub fn as_str(self) -> &'static str {
        match self {
            AppearanceMode::System => "system",
            AppearanceMode::Light => "light",
            AppearanceMode::Dark => "dark",
        }
    }

    /// Parses a stored value; unknown values return `None` so callers fall back to the default.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(AppearanceMode::System),
            "light" => Some(AppearanceMode::Light),
            "dark" => Some(AppearanceMode::Dark),
            _ => None,
        }
    }

    /// Resolves the effective dark appearance, following `system_dark` only in `System` mode.
    pub fn effective_dark(self, system_dark: bool) -> bool {
        match self {
            AppearanceMode::System => system_dark,
            AppearanceMode::Light => false,
            AppearanceMode::Dark => true,
        }
    }
}

/// Document font size for preview content and the source editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontSize {
    #[default]
    Standard,
    Large,
    ExtraLarge,
}

impl FontSize {
    /// Wire/storage value written to the settings store.
    pub fn as_str(self) -> &'static str {
        match self {
            FontSize::Standard => "standard",
            FontSize::Large => "large",
            FontSize::ExtraLarge => "extra_large",
        }
    }

    /// Parses a stored value; unknown values return `None` so callers fall back to the default.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "standard" => Some(FontSize::Standard),
            "large" => Some(FontSize::Large),
            "extra_large" => Some(FontSize::ExtraLarge),
            _ => None,
        }
    }

    /// Document typography scale applied to preview content and the source editor.
    pub fn scale(self) -> f32 {
        match self {
            FontSize::Standard => 1.0,
            FontSize::Large => 1.15,
            FontSize::ExtraLarge => 1.30,
        }
    }
}

/// The persisted settings with documented defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppSettings {
    /// Follow the system appearance or force light/dark.
    pub appearance: AppearanceMode,
    /// Preview document and source editor font size.
    pub font_size: FontSize,
    /// Wrap long lines in preview code blocks (built-in and enhanced).
    pub wrap_code: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::System,
            font_size: FontSize::Standard,
            wrap_code: true,
        }
    }
}

impl AppSettings {
    /// Loads each setting from `store`, falling back independently to its default when the key
    /// is missing or holds an unknown value.
    pub fn load(store: &dyn SettingsStore) -> Self {
        let default = Self::default();
        let appearance = store
            .get(KEY_APPEARANCE)
            .as_deref()
            .and_then(AppearanceMode::parse)
            .unwrap_or(default.appearance);
        let font_size = store
            .get(KEY_FONT_SIZE)
            .as_deref()
            .and_then(FontSize::parse)
            .unwrap_or(default.font_size);
        let wrap_code = store
            .get(KEY_WRAP_CODE)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.wrap_code);
        Self {
            appearance,
            font_size,
            wrap_code,
        }
    }

    /// Resolves the effective dark appearance for `system_dark`.
    pub fn effective_dark(&self, system_dark: bool) -> bool {
        self.appearance.effective_dark(system_dark)
    }

    /// Serialized boolean value for [`Self::wrap_code`].
    pub fn wrap_code_value(&self) -> &'static str {
        if self.wrap_code { "true" } else { "false" }
    }

    /// Selects the appearance mode in memory and persists it; a store failure keeps the
    /// in-memory choice and never blocks the UI.
    pub fn set_appearance_mode(&mut self, mode: AppearanceMode, store: &dyn SettingsStore) {
        self.appearance = mode;
        let _ = store.set(KEY_APPEARANCE, mode.as_str());
    }

    /// Selects the document font size in memory and persists it; store failures keep the
    /// in-memory choice.
    pub fn set_font_size(&mut self, font_size: FontSize, store: &dyn SettingsStore) {
        self.font_size = font_size;
        let _ = store.set(KEY_FONT_SIZE, font_size.as_str());
    }

    /// Toggles preview code wrapping in memory and persists it; store failures keep the
    /// in-memory choice.
    pub fn set_wrap_code(&mut self, wrap_code: bool, store: &dyn SettingsStore) {
        self.wrap_code = wrap_code;
        let _ = store.set(KEY_WRAP_CODE, self.wrap_code_value());
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Why a settings-store write failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsError {
    /// The platform settings store is not bound/available.
    Unavailable,
    /// The platform rejected the write.
    Failed,
}

/// Narrow settings persistence seam (SharedPreferences on Android, memory in host/tests).
pub trait SettingsStore {
    /// Reads a raw stored value; `None` when absent/unavailable.
    fn get(&self, key: &str) -> Option<String>;
    /// Writes and persists one setting value.
    fn set(&self, key: &str, value: &str) -> Result<(), SettingsError>;
}

/// Maps a `SettingsBridge.setSetting` wire result to [`SettingsError`]; unknown codes fail safely.
pub fn settings_result_from_wire(code: &str) -> Result<(), SettingsError> {
    match code {
        settings_wire::RESULT_OK => Ok(()),
        settings_wire::RESULT_UNAVAILABLE => Err(SettingsError::Unavailable),
        _ => Err(SettingsError::Failed),
    }
}

/// Cloneable in-memory settings store shared by host launches and tests.
#[derive(Clone, Default)]
pub struct MemorySettings {
    entries: Arc<Mutex<HashMap<String, String>>>,
}

impl MemorySettings {
    /// Creates an empty settings store.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SettingsStore for MemorySettings {
    fn get(&self, key: &str) -> Option<String> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(key)
            .cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SettingsError> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults_and_enum_parse_serialize_roundtrip() {
        let default = AppSettings::default();
        assert_eq!(default.appearance, AppearanceMode::System);
        assert_eq!(default.font_size, FontSize::Standard);
        assert!(default.wrap_code);
        assert_eq!(default.wrap_code_value(), "true");

        for (mode, raw, forced_dark) in [
            (AppearanceMode::System, "system", false),
            (AppearanceMode::Light, "light", false),
            (AppearanceMode::Dark, "dark", true),
        ] {
            assert_eq!(mode.as_str(), raw);
            assert_eq!(AppearanceMode::parse(raw), Some(mode));
            assert_eq!(
                mode.effective_dark(true),
                mode == AppearanceMode::Dark || mode == AppearanceMode::System
            );
            assert_eq!(
                mode.effective_dark(false),
                forced_dark && mode == AppearanceMode::Dark
            );
        }
        for unknown in ["", " ", "System", "dark ", "light\n"] {
            assert_eq!(AppearanceMode::parse(unknown), None, "{unknown:?}");
        }
        assert!(AppearanceMode::System.effective_dark(true));
        assert!(!AppearanceMode::System.effective_dark(false));
        assert!(!AppearanceMode::Light.effective_dark(true));
        assert!(AppearanceMode::Dark.effective_dark(false));

        for (size, raw, scale) in [
            (FontSize::Standard, "standard", 1.0),
            (FontSize::Large, "large", 1.15),
            (FontSize::ExtraLarge, "extra_large", 1.30),
        ] {
            assert_eq!(size.as_str(), raw);
            assert_eq!(FontSize::parse(raw), Some(size));
            assert!((size.scale() - scale).abs() < f32::EPSILON);
        }
        for unknown in ["", " ", "ExtraLarge", "extra-large", "large "] {
            assert_eq!(FontSize::parse(unknown), None, "{unknown:?}");
        }
    }

    #[test]
    fn settings_load_falls_back_per_field_for_missing_invalid_and_blank_values() {
        let store = MemorySettings::new();
        assert_eq!(AppSettings::load(&store), AppSettings::default());

        store.set(KEY_APPEARANCE, "dark").unwrap();
        store.set(KEY_FONT_SIZE, "bogus").unwrap();
        store.set(KEY_WRAP_CODE, "false").unwrap();
        let loaded = AppSettings::load(&store);
        assert_eq!(loaded.appearance, AppearanceMode::Dark);
        assert_eq!(
            loaded.font_size,
            FontSize::Standard,
            "invalid font falls back only"
        );
        assert!(!loaded.wrap_code);
        assert_eq!(loaded.wrap_code_value(), "false");

        store.set(KEY_APPEARANCE, "  ").unwrap();
        store.set(KEY_FONT_SIZE, "extra_large").unwrap();
        store.set(KEY_WRAP_CODE, "TRUE").unwrap();
        let loaded = AppSettings::load(&store);
        assert_eq!(loaded.appearance, AppearanceMode::System);
        assert_eq!(loaded.font_size, FontSize::ExtraLarge);
        assert!(loaded.wrap_code, "unknown bool value falls back to default");

        store.set(KEY_APPEARANCE, "light").unwrap();
        store.set(KEY_FONT_SIZE, "").unwrap();
        store.set(KEY_WRAP_CODE, "false").unwrap();
        let loaded = AppSettings::load(&store);
        assert_eq!(loaded.appearance, AppearanceMode::Light);
        assert_eq!(loaded.font_size, FontSize::Standard);
        assert!(!loaded.wrap_code);
    }

    #[test]
    fn memory_settings_share_values_and_failing_store_keeps_in_memory_changes() {
        let store = MemorySettings::new();
        store.set(KEY_APPEARANCE, "dark").unwrap();
        let clone = store.clone();
        assert_eq!(clone.get(KEY_APPEARANCE).as_deref(), Some("dark"));
        clone.set(KEY_FONT_SIZE, "large").unwrap();
        assert_eq!(store.get(KEY_FONT_SIZE).as_deref(), Some("large"));

        struct FailingStore;
        impl SettingsStore for FailingStore {
            fn get(&self, _key: &str) -> Option<String> {
                None
            }
            fn set(&self, _key: &str, _value: &str) -> Result<(), SettingsError> {
                Err(SettingsError::Failed)
            }
        }
        // Regression for ticket 04: production AppSettings setters must keep the selected
        // in-memory values even when the settings store rejects persistence.
        let mut settings = AppSettings::default();
        settings.set_appearance_mode(AppearanceMode::Dark, &FailingStore);
        settings.set_font_size(FontSize::ExtraLarge, &FailingStore);
        settings.set_wrap_code(false, &FailingStore);
        assert_eq!(settings.appearance, AppearanceMode::Dark);
        assert_eq!(settings.font_size, FontSize::ExtraLarge);
        assert!(!settings.wrap_code);
        assert_eq!(AppSettings::load(&FailingStore), AppSettings::default());
    }

    #[test]
    fn settings_wire_result_maps_known_and_unknown_codes_safely() {
        assert_eq!(settings_result_from_wire("ok"), Ok(()));
        assert_eq!(
            settings_result_from_wire("unavailable"),
            Err(SettingsError::Unavailable)
        );
        assert_eq!(
            settings_result_from_wire("failed"),
            Err(SettingsError::Failed)
        );
        for unknown in ["", "unknown", "OK", " ok "] {
            assert_eq!(
                settings_result_from_wire(unknown),
                Err(SettingsError::Failed),
                "{unknown:?}"
            );
        }
    }
}
