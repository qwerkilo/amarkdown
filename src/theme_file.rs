//! Versioned single-theme JSON file schema and the injectable [`ThemeFileIo`] platform seam.
//!
//! The exported document is a single JSON object with the exact fields `schema`, `version`,
//! `id`, `name`, `category`, `palette` (13 opaque `#rrggbb` semantic colours) and `syntax` (17
//! opaque `#rrggbb` syntax colours). Import validates the raw byte cap, UTF-8, JSON syntax,
//! duplicate/unknown/missing fields, types, schema/version, category, id/name shape and every
//! colour before any state changes; errors map to readable zh-CN copy from `strings.rs`.
//! Host/headless builds default to [`UnavailableThemeFileIo`] (tests inject a fake); Android
//! implements the same seam over the Kotlin SAF bridge.

use rune::Color;
use rune_json::Value as Json;

use crate::strings;
use crate::theme::{
    self, CustomTheme, StudyPalette, ThemeCategory, ThemeNameError, ThemeSyntaxPalette,
};
use crate::wire::theme_file as wire;

/// Schema identifier stored in every exported theme file.
pub const THEME_FILE_SCHEMA: &str = "amarkdown-theme";
/// Current schema version stored in exported theme files and accepted on import.
pub const THEME_FILE_VERSION: u64 = 1;
/// Raw file byte cap (64 KiB) enforced before decoding/parsing.
pub const MAX_THEME_FILE_BYTES: usize = 64 * 1024;
/// Suggested filename when a theme name sanitizes to an empty filename base.
pub const DEFAULT_EXPORT_FILENAME: &str = "amarkdown-theme.json";

const ROOT_FIELDS: [&str; 7] = [
    "schema", "version", "id", "name", "category", "palette", "syntax",
];

/// Why a theme file's embedded ID is invalid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeFileIdError {
    /// ID is empty.
    Empty,
    /// ID exceeds 64 bytes.
    TooLong,
    /// ID has surrounding whitespace, internal whitespace or control characters.
    Shape,
    /// ID is reserved by a built-in preset.
    Reserved,
}

/// Every whole-file import rejection reason, rendered to readable copy via [`Self::message`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeFileError {
    /// Raw file bytes exceed [`MAX_THEME_FILE_BYTES`].
    TooLarge,
    /// File bytes are not valid UTF-8.
    InvalidUtf8,
    /// File content is not valid JSON.
    InvalidJson { line: usize, col: usize },
    /// Top-level JSON value is not an object.
    NotObject,
    /// An object contains the same field twice.
    DuplicateField { field: String },
    /// A required field is absent.
    MissingField { field: String },
    /// An object contains a field outside the schema.
    UnknownField { field: String },
    /// A field has the wrong JSON type.
    WrongType { field: String },
    /// The `schema` identifier is not [`THEME_FILE_SCHEMA`].
    UnsupportedSchema { value: String },
    /// The `version` is not [`THEME_FILE_VERSION`].
    UnsupportedVersion { version: u64 },
    /// The `category` is neither `light` nor `dark`.
    InvalidCategory { value: String },
    /// The `id` violates custom-theme ID rules.
    InvalidId { kind: ThemeFileIdError },
    /// The `name` violates the shared custom-theme name shape rules.
    InvalidName { error: ThemeNameError },
    /// A palette/syntax colour is not opaque `#rrggbb`.
    InvalidColor { field: String },
}

/// Sanitizes untrusted JSON-derived names before placing them in a readable zh-CN notice:
/// control characters become spaces and the echoed fragment is trimmed/capped to 32 chars.
fn safe_echo(raw: &str) -> String {
    const MAX_CHARS: usize = 32;
    let mut out = String::new();
    let mut truncated = false;
    for (count, ch) in raw.chars().enumerate() {
        if count >= MAX_CHARS {
            truncated = true;
            break;
        }
        out.push(if ch.is_control() { ' ' } else { ch });
    }
    let mut out = out.trim().to_owned();
    if truncated {
        out.push('…');
    }
    out
}

impl ThemeFileError {
    /// Readable zh-CN message for a non-blocking notice, with untrusted echoed fields
    /// sanitized/truncated so hostile JSON cannot inject control characters or blow out layout.
    pub fn message(&self) -> String {
        match self {
            ThemeFileError::TooLarge => strings::THEME_FILE_TOO_LARGE.to_owned(),
            ThemeFileError::InvalidUtf8 => strings::THEME_FILE_INVALID_UTF8.to_owned(),
            ThemeFileError::InvalidJson { line, col } => {
                strings::theme_file_invalid_json(*line, *col)
            }
            ThemeFileError::NotObject => strings::THEME_FILE_NOT_OBJECT.to_owned(),
            ThemeFileError::DuplicateField { field } => {
                strings::theme_file_duplicate_field(&safe_echo(field))
            }
            ThemeFileError::MissingField { field } => {
                strings::theme_file_missing_field(&safe_echo(field))
            }
            ThemeFileError::UnknownField { field } => {
                strings::theme_file_unknown_field(&safe_echo(field))
            }
            ThemeFileError::WrongType { field } => {
                strings::theme_file_wrong_type(&safe_echo(field))
            }
            ThemeFileError::UnsupportedSchema { value } => {
                strings::theme_file_unsupported_schema(&safe_echo(value))
            }
            ThemeFileError::UnsupportedVersion { version } => {
                strings::theme_file_unsupported_version(*version)
            }
            ThemeFileError::InvalidCategory { value } => {
                strings::theme_file_invalid_category(&safe_echo(value))
            }
            ThemeFileError::InvalidId { kind } => match kind {
                ThemeFileIdError::Empty => strings::THEME_FILE_ID_EMPTY.to_owned(),
                ThemeFileIdError::TooLong => strings::THEME_FILE_ID_TOO_LONG.to_owned(),
                ThemeFileIdError::Shape => strings::THEME_FILE_ID_SHAPE.to_owned(),
                ThemeFileIdError::Reserved => strings::THEME_FILE_ID_RESERVED.to_owned(),
            },
            ThemeFileError::InvalidName { error } => {
                let reason = match error {
                    ThemeNameError::Empty => strings::THEME_NAME_EMPTY,
                    ThemeNameError::Untrimmed => strings::THEME_NAME_UNTRIMMED,
                    ThemeNameError::Control => strings::THEME_NAME_CONTROL,
                    ThemeNameError::TooLong => strings::THEME_NAME_TOO_LONG,
                    ThemeNameError::Duplicate => strings::THEME_NAME_DUPLICATE,
                };
                strings::theme_file_invalid_name(reason)
            }
            ThemeFileError::InvalidColor { field } => {
                let field = safe_echo(field);
                let label = color_label(&field).unwrap_or(&field);
                strings::theme_file_invalid_color(&field, label)
            }
        }
    }
}

fn color_label(field: &str) -> Option<&'static str> {
    if let Some(key) = field.strip_prefix("palette.") {
        theme::PALETTE_FIELDS
            .iter()
            .position(|expected| *expected == key)
            .map(|index| strings::THEME_COLOR_LABELS[index])
    } else if let Some(key) = field.strip_prefix("syntax.") {
        theme::SYNTAX_FIELDS
            .iter()
            .position(|expected| *expected == key)
            .map(|index| strings::THEME_SYNTAX_LABELS[index])
    } else {
        None
    }
}

fn field_path(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_owned()
    } else {
        format!("{prefix}.{key}")
    }
}

fn exact_fields<'a>(
    value: &'a Json,
    keys: &[&'static str],
    prefix: &str,
) -> Result<Vec<(&'static str, &'a Json)>, ThemeFileError> {
    let entries = match value {
        Json::Object(entries) => entries,
        _ => {
            return Err(if prefix.is_empty() {
                ThemeFileError::NotObject
            } else {
                ThemeFileError::WrongType {
                    field: prefix.to_owned(),
                }
            });
        }
    };
    let mut seen: Vec<&str> = Vec::with_capacity(entries.len());
    for (key, _) in entries {
        if seen.iter().any(|existing| *existing == key) {
            return Err(ThemeFileError::DuplicateField {
                field: field_path(prefix, key),
            });
        }
        seen.push(key);
    }
    for (key, _) in entries {
        if !keys.contains(&key.as_str()) {
            return Err(ThemeFileError::UnknownField {
                field: field_path(prefix, key),
            });
        }
    }
    let mut out = Vec::with_capacity(keys.len());
    for key in keys {
        let Some((_, value)) = entries.iter().find(|(name, _)| name == key) else {
            return Err(ThemeFileError::MissingField {
                field: field_path(prefix, key),
            });
        };
        out.push((*key, value));
    }
    Ok(out)
}

fn string_field<'a>(value: &'a Json, field: &str) -> Result<&'a str, ThemeFileError> {
    value.as_str().ok_or_else(|| ThemeFileError::WrongType {
        field: field.to_owned(),
    })
}

fn parse_palette_file(value: &Json) -> Result<StudyPalette, ThemeFileError> {
    let entries = exact_fields(value, &theme::PALETTE_FIELDS, "palette")?;
    let mut colors = [Color::BLACK; 13];
    for (index, (key, value)) in entries.into_iter().enumerate() {
        let field = format!("palette.{key}");
        let raw = string_field(value, &field)?;
        colors[index] =
            theme::parse_opaque_hex(raw).ok_or(ThemeFileError::InvalidColor { field })?;
    }
    Ok(StudyPalette::from_token_colors(colors))
}

fn parse_syntax_file(value: &Json) -> Result<ThemeSyntaxPalette, ThemeFileError> {
    let entries = exact_fields(value, &theme::SYNTAX_FIELDS, "syntax")?;
    let mut colors = [Color::BLACK; 17];
    for (index, (key, value)) in entries.into_iter().enumerate() {
        let field = format!("syntax.{key}");
        let raw = string_field(value, &field)?;
        colors[index] =
            theme::parse_opaque_hex(raw).ok_or(ThemeFileError::InvalidColor { field })?;
    }
    Ok(ThemeSyntaxPalette::from_colors(colors))
}

fn validate_file_id(id: &str) -> Result<(), ThemeFileIdError> {
    if id.is_empty() {
        return Err(ThemeFileIdError::Empty);
    }
    if id.len() > 64 {
        return Err(ThemeFileIdError::TooLong);
    }
    if id.trim() != id || id.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err(ThemeFileIdError::Shape);
    }
    if theme::builtin_preset(id).is_some() {
        return Err(ThemeFileIdError::Reserved);
    }
    Ok(())
}

fn palette_value(palette: StudyPalette) -> Json {
    Json::Object(
        theme::PALETTE_FIELDS
            .iter()
            .zip(palette.token_colors())
            .map(|(key, color)| ((*key).to_owned(), Json::String(theme::opaque_hex(color))))
            .collect(),
    )
}

fn syntax_value(syntax: ThemeSyntaxPalette) -> Json {
    Json::Object(
        theme::SYNTAX_FIELDS
            .iter()
            .zip(syntax.colors())
            .map(|(key, color)| ((*key).to_owned(), Json::String(theme::opaque_hex(color))))
            .collect(),
    )
}

/// Serializes one custom theme as the versioned, losslessly re-importable single-theme JSON file.
pub fn theme_file_to_json(theme: &CustomTheme) -> String {
    let value = Json::Object(vec![
        (
            "schema".to_owned(),
            Json::String(THEME_FILE_SCHEMA.to_owned()),
        ),
        ("version".to_owned(), Json::Uint(THEME_FILE_VERSION)),
        ("id".to_owned(), Json::String(theme.id.clone())),
        ("name".to_owned(), Json::String(theme.name.clone())),
        (
            "category".to_owned(),
            Json::String(theme.category.as_str().to_owned()),
        ),
        ("palette".to_owned(), palette_value(theme.palette)),
        ("syntax".to_owned(), syntax_value(theme.syntax)),
    ]);
    rune_json::to_string_pretty(&value).expect("theme file JSON values are always serializable")
}

/// Strictly parses and validates raw theme-file bytes; any error rejects the whole file.
pub fn parse_theme_file_bytes(bytes: &[u8]) -> Result<CustomTheme, ThemeFileError> {
    if bytes.len() > MAX_THEME_FILE_BYTES {
        return Err(ThemeFileError::TooLarge);
    }
    let raw = std::str::from_utf8(bytes).map_err(|_| ThemeFileError::InvalidUtf8)?;
    let value = rune_json::parse_owned(raw).map_err(|err| ThemeFileError::InvalidJson {
        line: err.line,
        col: err.col,
    })?;
    let root = exact_fields(&value, &ROOT_FIELDS, "")?;
    let root_value = |name: &str| {
        root.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
            .expect("exact root fields include every schema field")
    };

    let schema = string_field(root_value("schema"), "schema")?;
    if schema != THEME_FILE_SCHEMA {
        return Err(ThemeFileError::UnsupportedSchema {
            value: schema.to_owned(),
        });
    }
    let version = root_value("version")
        .as_u64()
        .ok_or_else(|| ThemeFileError::WrongType {
            field: "version".to_owned(),
        })?;
    if version != THEME_FILE_VERSION {
        return Err(ThemeFileError::UnsupportedVersion { version });
    }
    let id = string_field(root_value("id"), "id")?;
    validate_file_id(id).map_err(|kind| ThemeFileError::InvalidId { kind })?;
    let name = string_field(root_value("name"), "name")?;
    theme::validate_custom_name_shape(name)
        .map_err(|error| ThemeFileError::InvalidName { error })?;
    let category = string_field(root_value("category"), "category")?;
    let category =
        ThemeCategory::parse(category).ok_or_else(|| ThemeFileError::InvalidCategory {
            value: category.to_owned(),
        })?;
    let palette = parse_palette_file(root_value("palette"))?;
    let syntax = parse_syntax_file(root_value("syntax"))?;
    Ok(CustomTheme::new(id, name, category, palette, syntax))
}

/// Makes an imported theme safe to add to `existing`: same-name conflicts in the category get
/// deterministic `副本`/incrementing copy names, and colliding custom IDs get the next free ID.
pub fn prepare_imported_theme(parsed: CustomTheme, existing: &[CustomTheme]) -> CustomTheme {
    let name = theme::unique_theme_name(&parsed.name, parsed.category, existing);
    let id = if existing.iter().any(|theme| theme.id == parsed.id) {
        theme::next_custom_theme_id(existing)
    } else {
        parsed.id
    };
    CustomTheme::new(id, name, parsed.category, parsed.palette, parsed.syntax)
}

fn sanitize_filename_base(name: &str) -> String {
    let mut mapped = String::new();
    for ch in name.chars() {
        if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            mapped.push('_');
        } else if ch.is_whitespace() {
            mapped.push(' ');
        } else {
            mapped.push(ch);
        }
    }
    let collapsed = mapped.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(|ch: char| ch == '.' || ch == ' ' || ch == '_');
    let base: String = trimmed.chars().take(48).collect();
    let base = base.trim_matches(|ch: char| ch == '.' || ch == ' ' || ch == '_');
    if base.is_empty() {
        "amarkdown-theme".to_owned()
    } else {
        base.to_owned()
    }
}

/// Deterministic suggested `.json` filename for a theme: unsafe characters are sanitized, empty
/// bases fall back to [`DEFAULT_EXPORT_FILENAME`], and collisions within `all` get `-2`, `-3`…
pub fn suggested_theme_filename(theme: &CustomTheme, all: &[CustomTheme]) -> String {
    if !all.iter().any(|other| other.id == theme.id) {
        return format!("{}.json", sanitize_filename_base(&theme.name));
    }
    let mut used: Vec<String> = Vec::new();
    for other in all {
        let base = sanitize_filename_base(&other.name);
        let mut ordinal = 1usize;
        let candidate = loop {
            let candidate = if ordinal == 1 {
                format!("{base}.json")
            } else {
                format!("{base}-{ordinal}.json")
            };
            if !used
                .iter()
                .any(|other| theme::folded_names_equal(other, &candidate))
            {
                break candidate;
            }
            ordinal += 1;
        };
        used.push(candidate.clone());
        if other.id == theme.id {
            return candidate;
        }
    }
    format!("{}.json", sanitize_filename_base(&theme.name))
}

/// Platform/picker failure kinds surfaced by [`ThemeFileIo`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeFileIoError {
    /// No Android Activity is bound / system picker unavailable.
    Unavailable,
    /// Launching the document picker/create intent failed.
    Failed,
    /// Reading the chosen URI's bytes failed.
    ReadFailed,
    /// Writing the chosen new document failed.
    WriteFailed,
    /// Chosen file exceeds [`MAX_THEME_FILE_BYTES`].
    TooLarge,
}

/// Outcome of asking the platform to open/read a theme JSON file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeFileOpenOutcome {
    /// User dismissed the picker.
    Cancelled,
    /// Android picker is open asynchronously; poll [`ThemeFileIo::take_open_result`].
    Pending,
    /// Raw file bytes are available for strict validation.
    Opened(Vec<u8>),
    /// Picker launch/read failed or the file exceeded the size cap.
    Failed(ThemeFileIoError),
}

/// Outcome of asking the platform to create/save a theme JSON file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeFileSaveOutcome {
    /// User dismissed the create-document screen.
    Cancelled,
    /// Android create-document screen is open; poll [`ThemeFileIo::take_save_result`].
    Pending,
    /// Bytes were written to the chosen new document.
    Saved,
    /// Picker launch or writing failed.
    Failed(ThemeFileIoError),
}

/// Single injectable theme-file seam: host/headless tests inject a fake, Android bridges Kotlin
/// SAF `ACTION_OPEN_DOCUMENT` / `ACTION_CREATE_DOCUMENT` (no storage permissions).
pub trait ThemeFileIo {
    /// Starts one import picker/read request.
    fn open(&mut self) -> ThemeFileOpenOutcome;
    /// Starts one export create-document request with a sanitized suggested filename and bytes.
    fn save(&mut self, suggested_name: &str, bytes: &[u8]) -> ThemeFileSaveOutcome;
    /// Takes the result of a previous [`ThemeFileOpenOutcome::Pending`] open.
    fn take_open_result(&mut self) -> Option<ThemeFileOpenOutcome> {
        None
    }
    /// Takes the result of a previous [`ThemeFileSaveOutcome::Pending`] save.
    fn take_save_result(&mut self) -> Option<ThemeFileSaveOutcome> {
        None
    }
}

/// Host/headless default when no theme file picker is bound.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableThemeFileIo;

impl ThemeFileIo for UnavailableThemeFileIo {
    fn open(&mut self) -> ThemeFileOpenOutcome {
        ThemeFileOpenOutcome::Failed(ThemeFileIoError::Unavailable)
    }

    fn save(&mut self, _suggested_name: &str, _bytes: &[u8]) -> ThemeFileSaveOutcome {
        ThemeFileSaveOutcome::Failed(ThemeFileIoError::Unavailable)
    }
}

/// Parsed one-shot status of `SafBridge.takeThemeOpenStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeOpenStatus {
    None,
    Pending,
    Picked,
    Cancelled,
    ReadFailed,
    TooLarge,
    Failed,
}

/// Parsed one-shot status of `SafBridge.takeThemeSaveStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeSaveStatus {
    None,
    Pending,
    Saved,
    Cancelled,
    WriteFailed,
    Failed,
}

/// Maps `openThemeFile`/`saveThemeFile` wire results; unknown codes fail safely.
pub fn parse_theme_file_launch(code: &str) -> Result<(), ThemeFileIoError> {
    match code {
        wire::PICK_OK => Ok(()),
        wire::PICK_UNAVAILABLE => Err(ThemeFileIoError::Unavailable),
        _ => Err(ThemeFileIoError::Failed),
    }
}

/// Maps `takeThemeOpenStatus` wire strings; unknown codes fail safely.
pub fn parse_theme_open_status(status: &str) -> ThemeOpenStatus {
    match status {
        wire::STATUS_NONE => ThemeOpenStatus::None,
        wire::STATUS_PENDING => ThemeOpenStatus::Pending,
        wire::STATUS_PICKED => ThemeOpenStatus::Picked,
        wire::STATUS_CANCELLED => ThemeOpenStatus::Cancelled,
        wire::STATUS_READ_ERROR => ThemeOpenStatus::ReadFailed,
        wire::STATUS_TOO_LARGE => ThemeOpenStatus::TooLarge,
        _ => ThemeOpenStatus::Failed,
    }
}

/// Maps `takeThemeSaveStatus` wire strings; unknown codes fail safely.
pub fn parse_theme_save_status(status: &str) -> ThemeSaveStatus {
    match status {
        wire::STATUS_NONE => ThemeSaveStatus::None,
        wire::STATUS_PENDING => ThemeSaveStatus::Pending,
        wire::STATUS_SAVED => ThemeSaveStatus::Saved,
        wire::STATUS_CANCELLED => ThemeSaveStatus::Cancelled,
        wire::STATUS_WRITE_ERROR => ThemeSaveStatus::WriteFailed,
        _ => ThemeSaveStatus::Failed,
    }
}
