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
