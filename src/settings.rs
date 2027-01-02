//! User preferences: appearance mode, document font size, preview code-block wrapping, light
//! and dark theme slots, custom themes and theme motion settings, backed by a tiny platform
//! settings store (in-memory on host/tests, SharedPreferences on Android).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::theme::{self, CustomTheme, ThemeCategory};
use crate::wire::settings as settings_wire;

/// Setting-store keys shared with the Android `SettingsBridge`.
pub const KEY_APPEARANCE: &str = "appearance";
pub const KEY_FONT_SIZE: &str = "font_size";
pub const KEY_WRAP_CODE: &str = "wrap_code";
pub const KEY_AUTOSAVE: &str = "autosave";
pub const KEY_THEME_LIGHT: &str = "theme_light";
pub const KEY_THEME_DARK: &str = "theme_dark";
pub const KEY_CUSTOM_THEMES: &str = "custom_themes";
pub const KEY_THEME_MOTION_INTENSITY: &str = "theme_motion_intensity";
pub const KEY_THEME_MOTION_RESPECT_REDUCED_MOTION: &str = "theme_motion_respect_reduced_motion";
pub const KEY_THEME_MOTION_PAUSE_TYPING: &str = "theme_motion_pause_typing";
pub const KEY_THEME_MOTION_PAUSE_BACKGROUND: &str = "theme_motion_pause_background";
pub const KEY_THEME_MOTION_DISABLE_LARGE_FILES: &str = "theme_motion_disable_large_files";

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

/// Theme motion intensity (Gentle is the default; ticket 08 owns runtime playback).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMotionIntensity {
    #[default]
    Gentle,
    Full,
    Off,
}

impl ThemeMotionIntensity {
    /// Wire/storage value written to the settings store.
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMotionIntensity::Gentle => "gentle",
            ThemeMotionIntensity::Full => "full",
            ThemeMotionIntensity::Off => "off",
        }
    }

    /// Parses a stored intensity; unknown values return `None` so callers use the default.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "gentle" => Some(ThemeMotionIntensity::Gentle),
            "full" => Some(ThemeMotionIntensity::Full),
            "off" => Some(ThemeMotionIntensity::Off),
            _ => None,
        }
    }
}

/// Large-file motion threshold: documents at or above 64 KiB disable theme motion.
pub const MOTION_LARGE_FILE_BYTES: u64 = 64 * 1024;
/// Large-file motion threshold: documents with at least 30,000 characters disable motion.
pub const MOTION_LARGE_FILE_CHARS: usize = 30_000;
/// Seconds after the last input before input-paused theme motion resumes.
pub const MOTION_TYPING_PAUSE_SECONDS: f64 = 1.5;

/// Theme motion intensity plus four protection switches. The large-file disable switch is off by
/// default (large documents keep theme motion; virtualized preview keeps it cheap), while the
/// accessibility/typing/background protections are enabled by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeMotionSettings {
    /// Gentle / Full / Off intensity.
    pub intensity: ThemeMotionIntensity,
    /// Respect the system's reduced-motion setting.
    pub respect_reduced_motion: bool,
    /// Pause motion while typing and resume 1.5s after the last input.
    pub pause_while_typing: bool,
    /// Pause motion while the app is in the background.
    pub pause_in_background: bool,
    /// Disable motion for large documents (≥64 KiB or ≥30,000 characters).
    pub disable_large_files: bool,
}

impl Default for ThemeMotionSettings {
    fn default() -> Self {
        Self {
            intensity: ThemeMotionIntensity::Gentle,
            respect_reduced_motion: true,
            pause_while_typing: true,
            pause_in_background: true,
            disable_large_files: false,
        }
    }
}

impl ThemeMotionSettings {
    /// Loads each motion setting independently, falling back to its default when missing or
    /// unknown.
    pub fn load(store: &dyn SettingsStore) -> Self {
        let default = Self::default();
        let intensity = store
            .get(KEY_THEME_MOTION_INTENSITY)
            .as_deref()
            .and_then(ThemeMotionIntensity::parse)
            .unwrap_or(default.intensity);
        let respect_reduced_motion = store
            .get(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.respect_reduced_motion);
        let pause_while_typing = store
            .get(KEY_THEME_MOTION_PAUSE_TYPING)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.pause_while_typing);
        let pause_in_background = store
            .get(KEY_THEME_MOTION_PAUSE_BACKGROUND)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.pause_in_background);
        let disable_large_files = store
            .get(KEY_THEME_MOTION_DISABLE_LARGE_FILES)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.disable_large_files);
        Self {
            intensity,
            respect_reduced_motion,
            pause_while_typing,
            pause_in_background,
            disable_large_files,
        }
    }
}

/// The persisted settings with documented defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct AppSettings {
    /// Follow the system appearance or force light/dark.
    pub appearance: AppearanceMode,
    /// Preview document and source editor font size.
    pub font_size: FontSize,
    /// Wrap long lines in preview code blocks (built-in and enhanced).
    pub wrap_code: bool,
    /// Automatically write edits after the debounce; off by default, with explicit manual save.
    pub autosave: bool,
    /// Theme preset ID stored in the light theme slot (default 书房浅色).
    pub light_theme: String,
    /// Theme preset ID stored in the dark theme slot (default 书房深色).
    pub dark_theme: String,
    /// Locally stored custom themes persisted as versioned JSON.
    pub custom_themes: Vec<CustomTheme>,
    /// Theme motion intensity and protection switches.
    pub theme_motion: ThemeMotionSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::System,
            font_size: FontSize::Standard,
            wrap_code: true,
            autosave: false,
            light_theme: theme::STUDY_LIGHT_ID.to_owned(),
            dark_theme: theme::STUDY_DARK_ID.to_owned(),
            custom_themes: Vec::new(),
            theme_motion: ThemeMotionSettings::default(),
        }
    }
}

fn load_theme_slot(
    stored: Option<&str>,
    category: ThemeCategory,
    custom_themes: &[CustomTheme],
) -> String {
    match stored {
        Some(id) if theme::slot_accepts(id, category, custom_themes) => id.to_owned(),
        _ => theme::study_id(category).to_owned(),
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
        let autosave = store
            .get(KEY_AUTOSAVE)
            .as_deref()
            .and_then(parse_bool)
            .unwrap_or(default.autosave);
        let custom_themes = store
            .get(KEY_CUSTOM_THEMES)
            .as_deref()
            .and_then(theme::custom_themes_from_json)
            .unwrap_or_default();
        let light_theme = load_theme_slot(
            store.get(KEY_THEME_LIGHT).as_deref(),
            ThemeCategory::Light,
            &custom_themes,
        );
        let dark_theme = load_theme_slot(
            store.get(KEY_THEME_DARK).as_deref(),
            ThemeCategory::Dark,
            &custom_themes,
        );
        let theme_motion = ThemeMotionSettings::load(store);
        Self {
            appearance,
            font_size,
            wrap_code,
            autosave,
            light_theme,
            dark_theme,
            custom_themes,
            theme_motion,
        }
    }

    /// Resolves the effective dark appearance for `system_dark`.
    pub fn effective_dark(&self, system_dark: bool) -> bool {
        self.appearance.effective_dark(system_dark)
    }

    /// The selected preset ID for the category's theme slot.
    pub fn slot_id(&self, category: ThemeCategory) -> &str {
        match category {
            ThemeCategory::Light => &self.light_theme,
            ThemeCategory::Dark => &self.dark_theme,
        }
    }

    /// Selects a theme preset for the category's slot in memory and persists it; an invalid or
    /// wrong-category preset falls back to the matching 书房 preset, and a store failure keeps
    /// the in-memory choice without blocking the UI.
    pub fn set_theme_slot(
        &mut self,
        category: ThemeCategory,
        preset_id: &str,
        store: &dyn SettingsStore,
    ) {
        let _ = self.set_theme_slot_checked(category, preset_id, store);
    }

    /// [`Self::set_theme_slot`] returning the store write result while always retaining the
    /// in-memory selection (including the documented invalid/cross-category fallback).
    pub fn set_theme_slot_checked(
        &mut self,
        category: ThemeCategory,
        preset_id: &str,
        store: &dyn SettingsStore,
    ) -> Result<(), SettingsError> {
        let selected = if theme::slot_accepts(preset_id, category, &self.custom_themes) {
            preset_id
        } else {
            theme::study_id(category)
        };
        match category {
            ThemeCategory::Light => self.light_theme = selected.to_owned(),
            ThemeCategory::Dark => self.dark_theme = selected.to_owned(),
        }
        let key = match category {
            ThemeCategory::Light => KEY_THEME_LIGHT,
            ThemeCategory::Dark => KEY_THEME_DARK,
        };
        store.set(key, selected)
    }

    /// Selects a theme card from the picker. When the chosen category differs from the category
    /// currently driving the UI (`current_dark`), switches the fixed appearance mode to that
    /// category so the chosen theme takes effect immediately and persists across restarts. A
    /// matching category keeps the existing appearance mode (including follow-system).
    pub fn select_theme_card(
        &mut self,
        category: ThemeCategory,
        preset_id: &str,
        current_dark: bool,
        store: &dyn SettingsStore,
    ) -> Result<(), SettingsError> {
        let slot = self.set_theme_slot_checked(category, preset_id, store);
        let selected_dark = category == ThemeCategory::Dark;
        let appearance = if current_dark != selected_dark {
            let mode = if selected_dark {
                AppearanceMode::Dark
            } else {
                AppearanceMode::Light
            };
            self.appearance = mode;
            store.set(KEY_APPEARANCE, mode.as_str())
        } else {
            Ok(())
        };
        slot.and(appearance)
    }

    /// Inserts or replaces a custom theme in memory and persists the versioned collection; the
    /// in-memory collection keeps the change when the store rejects the write.
    pub fn upsert_custom_theme(
        &mut self,
        theme: CustomTheme,
        store: &dyn SettingsStore,
    ) -> Result<(), SettingsError> {
        if let Some(existing) = self
            .custom_themes
            .iter_mut()
            .find(|existing| existing.id == theme.id)
        {
            *existing = theme;
        } else {
            self.custom_themes.push(theme);
        }
        store.set(
            KEY_CUSTOM_THEMES,
            &theme::custom_themes_to_json(&self.custom_themes),
        )
    }

    /// Removes a custom theme, falls back its category slot to the matching 书房 preset when it
    /// was selected, and persists both changes; all in-memory changes survive store failures.
    pub fn delete_custom_theme(
        &mut self,
        id: &str,
        store: &dyn SettingsStore,
    ) -> Result<(), SettingsError> {
        let Some(index) = self.custom_themes.iter().position(|theme| theme.id == id) else {
            return Ok(());
        };
        let category = self.custom_themes.remove(index).category;
        let collection = store.set(
            KEY_CUSTOM_THEMES,
            &theme::custom_themes_to_json(&self.custom_themes),
        );
        let slot = if self.slot_id(category) == id {
            let study = theme::study_id(category).to_owned();
            let (key, slot, study) = match category {
                ThemeCategory::Light => (KEY_THEME_LIGHT, &mut self.light_theme, study),
                ThemeCategory::Dark => (KEY_THEME_DARK, &mut self.dark_theme, study),
            };
            *slot = study.clone();
            store.set(key, &study)
        } else {
            Ok(())
        };
        collection.and(slot)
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

    /// Serialized boolean value for [`Self::autosave`].
    pub fn autosave_value(&self) -> &'static str {
        bool_str(self.autosave)
    }

    /// Enables or disables debounced autosave in memory and persists it.
    pub fn set_autosave(&mut self, autosave: bool, store: &dyn SettingsStore) {
        self.autosave = autosave;
        let _ = store.set(KEY_AUTOSAVE, self.autosave_value());
    }

    /// Selects the theme motion intensity in memory and persists it; store failures keep the
    /// in-memory choice and never block the UI.
    pub fn set_theme_motion_intensity(
        &mut self,
        intensity: ThemeMotionIntensity,
        store: &dyn SettingsStore,
    ) {
        self.theme_motion.intensity = intensity;
        let _ = store.set(KEY_THEME_MOTION_INTENSITY, intensity.as_str());
    }

    /// Enables or disables the reduced-motion protection in memory and persists it.
    pub fn set_theme_motion_respect_reduced_motion(&mut self, on: bool, store: &dyn SettingsStore) {
        self.theme_motion.respect_reduced_motion = on;
        let _ = store.set(KEY_THEME_MOTION_RESPECT_REDUCED_MOTION, bool_str(on));
    }

    /// Enables or disables the pause-while-typing protection in memory and persists it.
    pub fn set_theme_motion_pause_typing(&mut self, on: bool, store: &dyn SettingsStore) {
        self.theme_motion.pause_while_typing = on;
        let _ = store.set(KEY_THEME_MOTION_PAUSE_TYPING, bool_str(on));
    }

    /// Enables or disables the pause-in-background protection in memory and persists it.
    pub fn set_theme_motion_pause_background(&mut self, on: bool, store: &dyn SettingsStore) {
        self.theme_motion.pause_in_background = on;
        let _ = store.set(KEY_THEME_MOTION_PAUSE_BACKGROUND, bool_str(on));
    }

    /// Enables or disables the large-file motion protection in memory and persists it.
    pub fn set_theme_motion_disable_large_files(&mut self, on: bool, store: &dyn SettingsStore) {
        self.theme_motion.disable_large_files = on;
        let _ = store.set(KEY_THEME_MOTION_DISABLE_LARGE_FILES, bool_str(on));
    }
}

fn bool_str(value: bool) -> &'static str {
    if value { "true" } else { "false" }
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
