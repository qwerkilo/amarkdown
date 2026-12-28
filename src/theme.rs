//! The selected visual style, default variant C 「书房」 (Study): light sage canvas, white
//! paper cards, one deep-green accent and dark ink-green code panels, plus the theme preset
//! model (category, slots and custom themes) that resolves the active preset for each frame.
//!
//! Rune kit components read every colour from semantic `Kit` tokens, so the app only maps the
//! resolved palette onto `Kit` and derives `MarkdownStyle` from it.

use rune::color::hex;
use rune::{Color, TextStyle};
use rune_json::Value as Json;
use rune_kit::search::Fold;
use rune_kit::syntax::{Syntax, SyntaxTheme};
use rune_kit::{Kit, MarkdownStyle, Radius, TextAreaMetrics};

use crate::settings::{AppSettings, FontSize};
use crate::strings;

fn c(hex_color: &str) -> Color {
    hex(hex_color).expect("study palette colour is valid hex")
}

/// The Study palette's raw colours (design doc: 色板（明 / 暗）).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StudyPalette {
    /// Canvas behind the paper.
    pub canvas: Color,
    /// White paper cards.
    pub paper: Color,
    /// Body ink.
    pub ink: Color,
    /// Secondary text.
    pub muted: Color,
    /// Hairline card border.
    pub border: Color,
    /// The single deep-green accent.
    pub accent: Color,
    /// Tinted accent surface (pills, inline code, badges).
    pub accent_surface: Color,
    /// Text/icon ink on top of the accent.
    pub on_accent: Color,
    /// Dark code panel background.
    pub code_bg: Color,
    /// Code panel body ink.
    pub code_ink: Color,
    /// Code panel quiet ink.
    pub code_muted: Color,
    /// Highlighted code line / chip background.
    pub code_highlight: Color,
    /// Removed-line tint inside diff panels.
    pub diff_removed: Color,
}

impl StudyPalette {
    /// Light palette (the default for the interface).
    pub fn light() -> Self {
        Self {
            canvas: c("#edf0eb"),
            paper: c("#fbfcf9"),
            ink: c("#14201b"),
            muted: c("#69766f"),
            border: c("#dde4dc"),
            accent: c("#0e6b4f"),
            accent_surface: c("#e1eee7"),
            on_accent: c("#ffffff"),
            code_bg: c("#10231c"),
            code_ink: c("#e6f1ea"),
            code_muted: c("#8fae9f"),
            code_highlight: c("#1c3d30"),
            diff_removed: c("#3a2320"),
        }
    }

    /// Dark palette; follows Android's system dark appearance.
    pub fn dark() -> Self {
        Self {
            canvas: c("#0c120f"),
            paper: c("#111914"),
            ink: c("#e9f1eb"),
            muted: c("#93a49b"),
            border: c("#22312a"),
            accent: c("#45c092"),
            accent_surface: c("#173329"),
            on_accent: c("#06150f"),
            code_bg: c("#0a100d"),
            code_ink: c("#dfece3"),
            code_muted: c("#7e9588"),
            code_highlight: c("#17362b"),
            diff_removed: c("#33201d"),
        }
    }

    pub fn for_theme(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    /// Semantic palette colours in stable JSON/swatch order.
    pub fn token_colors(self) -> [Color; 13] {
        [
            self.canvas,
            self.paper,
            self.ink,
            self.muted,
            self.border,
            self.accent,
            self.accent_surface,
            self.on_accent,
            self.code_bg,
            self.code_ink,
            self.code_muted,
            self.code_highlight,
            self.diff_removed,
        ]
    }

    /// Builds a palette from [`Self::token_colors`] order.
    pub fn from_token_colors(colors: [Color; 13]) -> Self {
        Self {
            canvas: colors[0],
            paper: colors[1],
            ink: colors[2],
            muted: colors[3],
            border: colors[4],
            accent: colors[5],
            accent_surface: colors[6],
            on_accent: colors[7],
            code_bg: colors[8],
            code_ink: colors[9],
            code_muted: colors[10],
            code_highlight: colors[11],
            diff_removed: colors[12],
        }
    }
}

/// Stable ID of the built-in 书房浅色 preset (default light theme slot).
pub const STUDY_LIGHT_ID: &str = "study-light";
/// Stable ID of the built-in 书房深色 preset (default dark theme slot).
pub const STUDY_DARK_ID: &str = "study-dark";
/// Schema version of the persisted custom-theme collection.
pub const CUSTOM_THEMES_VERSION: u64 = 1;

/// Whether a theme preset belongs to the light or dark category (and matching theme slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeCategory {
    Light,
    Dark,
}

impl ThemeCategory {
    /// Wire/storage value for the theme category.
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeCategory::Light => "light",
            ThemeCategory::Dark => "dark",
        }
    }

    /// Parses a stored category; unknown values return `None`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "light" => Some(ThemeCategory::Light),
            "dark" => Some(ThemeCategory::Dark),
            _ => None,
        }
    }
}

/// The default (书房) theme preset ID for a slot category.
pub fn study_id(category: ThemeCategory) -> &'static str {
    match category {
        ThemeCategory::Light => STUDY_LIGHT_ID,
        ThemeCategory::Dark => STUDY_DARK_ID,
    }
}

/// The complete syntax-highlighting colour group (one opaque colour per Rune syntax kind).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeSyntaxPalette {
    pub keyword: Color,
    pub string: Color,
    pub number: Color,
    pub comment: Color,
    pub type_: Color,
    pub function: Color,
    pub property: Color,
    pub punctuation: Color,
    pub inserted: Color,
    pub deleted: Color,
    pub parameter: Color,
    pub heading: Color,
    pub link: Color,
    pub operator: Color,
    pub regex: Color,
    pub attribute: Color,
    pub variable: Color,
}

impl ThemeSyntaxPalette {
    /// Captures every syntax kind colour from a resolved Rune kit theme.
    pub fn from_kit(kit: &Kit) -> Self {
        let theme = SyntaxTheme::from_kit(kit);
        let color = |kind: Syntax| theme.color(kind);
        Self {
            keyword: color(Syntax::Keyword),
            string: color(Syntax::String),
            number: color(Syntax::Number),
            comment: color(Syntax::Comment),
            type_: color(Syntax::Type),
            function: color(Syntax::Function),
            property: color(Syntax::Property),
            punctuation: color(Syntax::Punctuation),
            inserted: color(Syntax::Inserted),
            deleted: color(Syntax::Deleted),
            parameter: color(Syntax::Parameter),
            heading: color(Syntax::Heading),
            link: color(Syntax::Link),
            operator: color(Syntax::Operator),
            regex: color(Syntax::Regex),
            attribute: color(Syntax::Attribute),
            variable: color(Syntax::Variable),
        }
    }

    pub(crate) fn from_colors(colors: [Color; 17]) -> Self {
        Self {
            keyword: colors[0],
            string: colors[1],
            number: colors[2],
            comment: colors[3],
            type_: colors[4],
            function: colors[5],
            property: colors[6],
            punctuation: colors[7],
            inserted: colors[8],
            deleted: colors[9],
            parameter: colors[10],
            heading: colors[11],
            link: colors[12],
            operator: colors[13],
            regex: colors[14],
            attribute: colors[15],
            variable: colors[16],
        }
    }

    pub(crate) fn colors(self) -> [Color; 17] {
        [
            self.keyword,
            self.string,
            self.number,
            self.comment,
            self.type_,
            self.function,
            self.property,
            self.punctuation,
            self.inserted,
            self.deleted,
            self.parameter,
            self.heading,
            self.link,
            self.operator,
            self.regex,
            self.attribute,
            self.variable,
        ]
    }

    /// Builds Rune's syntax theme with this colour group applied to every syntax kind.
    pub fn to_syntax_theme(self, dark: bool) -> SyntaxTheme {
        let theme = SyntaxTheme::neutral(dark);
        let apply = |theme: SyntaxTheme, kind: Syntax, color: Color| theme.with(kind, color);
        let theme = apply(theme, Syntax::Keyword, self.keyword);
        let theme = apply(theme, Syntax::String, self.string);
        let theme = apply(theme, Syntax::Number, self.number);
        let theme = apply(theme, Syntax::Comment, self.comment);
        let theme = apply(theme, Syntax::Type, self.type_);
        let theme = apply(theme, Syntax::Function, self.function);
        let theme = apply(theme, Syntax::Property, self.property);
        let theme = apply(theme, Syntax::Punctuation, self.punctuation);
        let theme = apply(theme, Syntax::Inserted, self.inserted);
        let theme = apply(theme, Syntax::Deleted, self.deleted);
        let theme = apply(theme, Syntax::Parameter, self.parameter);
        let theme = apply(theme, Syntax::Heading, self.heading);
        let theme = apply(theme, Syntax::Link, self.link);
        let theme = apply(theme, Syntax::Operator, self.operator);
        let theme = apply(theme, Syntax::Regex, self.regex);
        let theme = apply(theme, Syntax::Attribute, self.attribute);
        apply(theme, Syntax::Variable, self.variable)
    }
}

/// Self-authored decorative SVG ornaments available to the 17 featured built-in presets.
/// Discriminants index the embedded asset table in [`crate::theme_motion`].
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeOrnament {
    /// Pine branch with drifting blossoms (松风明月).
    PineBranch = 0,
    /// Violet petals and a diary ribbon (暮紫日记).
    VioletDiary = 1,
    /// Begonia blossoms and letter sprig (海棠花笺).
    BegoniaLetter = 2,
    /// Paper plane, envelope fold and airmail stripes (晴空航邮).
    Airmail = 3,
    /// Sakura branch with breeze petals (落樱春信).
    SakuraBreeze = 4,
    /// Crescent moon and night sakura petals (月下樱笺).
    MoonlitSakura = 5,
    /// Orbiting planets and atlas rings (行星图志).
    PlanetaryAtlas = 6,
    /// Dawn rays and drifting leaves (木叶初晴).
    KonohaDawn = 7,
    /// Rolled scroll and leaf seal (木叶忍卷).
    KonohaScroll = 8,
    /// Star orbit and comet trails (星轨夜航).
    NightOrbit = 9,
    /// Theatre arch, curtains and mask silhouettes (鎏金剧场).
    GrandTheatre = 10,
    /// Ringed planet with solar flares (赤曜行星).
    CelestialPlanet = 11,
    /// Spiral galaxy arms and stars (星河旋臂).
    SpiralGalaxy = 12,
    /// Night cloud bank and red moon (晓夜鸦影).
    AkatsukiNight = 13,
    /// Spiral arms over a night sky (旋臂之夜).
    SpiralNight = 14,
    /// Zodiac wheel and constellation stars (星辰十二宫).
    ZodiacCosmos = 15,
    /// Crescent moon and petal disc (晓月写轮).
    AkatsukiMoon = 16,
}

impl ThemeOrnament {
    /// All 17 ornaments in discriminant/asset-table order.
    pub const ALL: [ThemeOrnament; 17] = [
        ThemeOrnament::PineBranch,
        ThemeOrnament::VioletDiary,
        ThemeOrnament::BegoniaLetter,
        ThemeOrnament::Airmail,
        ThemeOrnament::SakuraBreeze,
        ThemeOrnament::MoonlitSakura,
        ThemeOrnament::PlanetaryAtlas,
        ThemeOrnament::KonohaDawn,
        ThemeOrnament::KonohaScroll,
        ThemeOrnament::NightOrbit,
        ThemeOrnament::GrandTheatre,
        ThemeOrnament::CelestialPlanet,
        ThemeOrnament::SpiralGalaxy,
        ThemeOrnament::AkatsukiNight,
        ThemeOrnament::SpiralNight,
        ThemeOrnament::ZodiacCosmos,
        ThemeOrnament::AkatsukiMoon,
    ];
}

/// Optional native motion descriptor bundled with a featured built-in theme preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeFeaturedMotion {
    /// Static ornament drawn on rendered document surfaces.
    pub ornament: ThemeOrnament,
}

/// A named light- or dark-category colour scheme supplying palette and syntax colours.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemePreset {
    /// Stable built-in or custom preset ID.
    pub id: String,
    /// User-visible display name.
    pub name: String,
    /// Light or dark category (only matching-category presets fit a slot).
    pub category: ThemeCategory,
    /// The 13 semantic StudyPalette colours.
    pub palette: StudyPalette,
    /// The syntax-highlighting colour group.
    pub syntax: ThemeSyntaxPalette,
    /// Optional native motion descriptor; only featured built-in presets carry one.
    pub featured_motion: Option<ThemeFeaturedMotion>,
}

impl ThemePreset {
    /// The built-in 书房 preset for `category` (default for that category's slot).
    pub fn study(category: ThemeCategory) -> Self {
        let dark = category == ThemeCategory::Dark;
        Self {
            id: study_id(category).to_owned(),
            name: match category {
                ThemeCategory::Light => strings::THEME_STUDY_LIGHT,
                ThemeCategory::Dark => strings::THEME_STUDY_DARK,
            }
            .to_owned(),
            category,
            palette: StudyPalette::for_theme(dark),
            // Code panels stay dark in both themes, so the highlighter follows the dark Study kit.
            syntax: ThemeSyntaxPalette::from_kit(&study_kit(true)),
            featured_motion: None,
        }
    }

    /// Whether this preset carries featured theme motion.
    pub fn has_featured_motion(&self) -> bool {
        self.featured_motion.is_some()
    }
}

/// A locally stored custom theme preset (versioned JSON persistence, static colours only).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomTheme {
    pub id: String,
    pub name: String,
    pub category: ThemeCategory,
    pub palette: StudyPalette,
    pub syntax: ThemeSyntaxPalette,
}

impl CustomTheme {
    /// Creates a custom theme from its validated fields.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        category: ThemeCategory,
        palette: StudyPalette,
        syntax: ThemeSyntaxPalette,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            category,
            palette,
            syntax,
        }
    }

    /// Resolves this custom theme as a shared [`ThemePreset`].
    pub fn preset(&self) -> ThemePreset {
        ThemePreset {
            id: self.id.clone(),
            name: self.name.clone(),
            category: self.category,
            palette: self.palette,
            syntax: self.syntax,
            featured_motion: None,
        }
    }
}

/// The built-in theme catalog: the two 书房 presets plus all 50 upstream presets
/// (18 light + 32 dark: 35 prior static + 15 featured themes added in ticket 09), with 书房
/// first in each category.
pub fn builtin_presets() -> Vec<ThemePreset> {
    let upstream = crate::theme_builtin::upstream_presets();
    let mut presets = Vec::with_capacity(52);
    presets.push(ThemePreset::study(ThemeCategory::Light));
    presets.extend(
        upstream
            .iter()
            .filter(|preset| preset.category == ThemeCategory::Light)
            .cloned(),
    );
    presets.push(ThemePreset::study(ThemeCategory::Dark));
    presets.extend(
        upstream
            .into_iter()
            .filter(|preset| preset.category == ThemeCategory::Dark),
    );
    presets
}

/// Looks up a built-in preset by its reserved stable ID.
pub fn builtin_preset(id: &str) -> Option<ThemePreset> {
    match id {
        STUDY_LIGHT_ID => Some(ThemePreset::study(ThemeCategory::Light)),
        STUDY_DARK_ID => Some(ThemePreset::study(ThemeCategory::Dark)),
        _ => crate::theme_builtin::upstream_preset(id),
    }
}

/// Built-in presets followed by custom presets that belong to `category`.
pub fn presets_for_category(
    category: ThemeCategory,
    custom_themes: &[CustomTheme],
) -> Vec<ThemePreset> {
    let mut presets: Vec<ThemePreset> = builtin_presets()
        .into_iter()
        .filter(|preset| preset.category == category)
        .collect();
    presets.extend(
        custom_themes
            .iter()
            .filter(|theme| theme.category == category)
            .map(CustomTheme::preset),
    );
    presets
}

/// Whether `slot_id` names a valid built-in or custom preset for `category`.
pub fn slot_accepts(slot_id: &str, category: ThemeCategory, custom_themes: &[CustomTheme]) -> bool {
    if let Some(preset) = builtin_preset(slot_id) {
        return preset.category == category;
    }
    custom_themes
        .iter()
        .any(|theme| theme.id == slot_id && theme.category == category)
}

/// Resolves a slot ID to its preset, falling back to the 书房 preset of `category` whenever the
/// ID is missing, unknown, reserved by the other category or points at a removed custom theme.
pub fn resolve_preset(
    category: ThemeCategory,
    slot_id: &str,
    custom_themes: &[CustomTheme],
) -> ThemePreset {
    if let Some(preset) = builtin_preset(slot_id) {
        if preset.category == category {
            return preset;
        }
        return ThemePreset::study(category);
    }
    if let Some(theme) = custom_themes
        .iter()
        .find(|theme| theme.id == slot_id && theme.category == category)
    {
        return theme.preset();
    }
    ThemePreset::study(category)
}

pub(crate) const PALETTE_FIELDS: [&str; 13] = [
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

pub(crate) const SYNTAX_FIELDS: [&str; 17] = [
    "keyword",
    "string",
    "number",
    "comment",
    "type",
    "function",
    "property",
    "punctuation",
    "inserted",
    "deleted",
    "parameter",
    "heading",
    "link",
    "operator",
    "regex",
    "attribute",
    "variable",
];

pub(crate) fn opaque_hex(color: Color) -> String {
    // `Color::hex` renders `#rrggbbaa`; persisted theme colours are opaque `#rrggbb` only.
    color.hex()[..7].to_owned()
}

/// Whether `raw` is an opaque `#rrggbb` colour accepted by the custom-theme model.
pub fn is_opaque_hex_color(raw: &str) -> bool {
    parse_opaque_hex(raw).is_some()
}

pub(crate) fn parse_opaque_hex(raw: &str) -> Option<Color> {
    let digits = raw.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |index: usize| u8::from_str_radix(&digits[index..index + 2], 16).ok();
    Some(Color::srgb_u8(channel(0)?, channel(2)?, channel(4)?))
}

fn exact_object<'a>(value: &'a Json, keys: &[&str]) -> Option<&'a [(String, Json)]> {
    let entries = value.as_object()?;
    if entries.len() != keys.len() {
        return None;
    }
    for key in keys {
        if !entries.iter().any(|(name, _)| name == key) {
            return None;
        }
    }
    Some(entries)
}

fn parse_palette(value: &Json) -> Option<StudyPalette> {
    exact_object(value, &PALETTE_FIELDS)?;
    let mut colors = [Color::BLACK; 13];
    for (slot, key) in colors.iter_mut().zip(PALETTE_FIELDS) {
        *slot = parse_opaque_hex(value.get(key)?.as_str()?)?;
    }
    Some(StudyPalette::from_token_colors(colors))
}

fn parse_syntax_palette(value: &Json) -> Option<ThemeSyntaxPalette> {
    exact_object(value, &SYNTAX_FIELDS)?;
    let mut colors = [Color::BLACK; 17];
    for (slot, key) in colors.iter_mut().zip(SYNTAX_FIELDS) {
        *slot = parse_opaque_hex(value.get(key)?.as_str()?)?;
    }
    Some(ThemeSyntaxPalette::from_colors(colors))
}

fn valid_custom_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.trim() == id
        && !id.chars().any(|ch| ch.is_whitespace() || ch.is_control())
        && builtin_preset(id).is_none()
}

fn valid_custom_name(name: &str) -> bool {
    validate_custom_name_shape(name).is_ok()
}

/// Why a custom-theme display name is rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeNameError {
    /// Empty or whitespace-only.
    Empty,
    /// Leading or trailing whitespace (names are stored trimmed as typed).
    Untrimmed,
    /// Contains a control character.
    Control,
    /// More than 64 Unicode scalar values.
    TooLong,
    /// Another preset in the same category already uses this name (Unicode case-folded).
    Duplicate,
}

pub(crate) fn validate_custom_name_shape(name: &str) -> Result<(), ThemeNameError> {
    if name.trim().is_empty() {
        return Err(ThemeNameError::Empty);
    }
    if name.trim() != name {
        return Err(ThemeNameError::Untrimmed);
    }
    if name.chars().any(char::is_control) {
        return Err(ThemeNameError::Control);
    }
    if name.chars().count() > 64 {
        return Err(ThemeNameError::TooLong);
    }
    Ok(())
}

/// Case/width/accent-fold aware full-string comparison matching the library's shared rule
/// (`library::same_name`): both directions must fold to the whole string.
pub(crate) fn folded_names_equal(left: &str, right: &str) -> bool {
    if left == right {
        return true;
    }
    if left.is_empty() || right.is_empty() {
        return false;
    }
    let fold = Fold::for_language(strings::LANG);
    let full = |text: &str, query: &str| {
        fold.find(text, query)
            .iter()
            .any(|range| range.start == 0 && range.end == text.len())
    };
    full(left, right) && full(right, left)
}

/// Validates a custom-theme display name: non-empty, already trimmed, no control characters,
/// at most 64 characters, and unique by Unicode case folding among built-in and custom presets
/// in the same category (excluding `exclude_id`, the theme being renamed).
pub fn validate_custom_theme_name(
    name: &str,
    category: ThemeCategory,
    custom_themes: &[CustomTheme],
    exclude_id: Option<&str>,
) -> Result<(), ThemeNameError> {
    validate_custom_name_shape(name)?;
    for preset in presets_for_category(category, custom_themes) {
        if exclude_id == Some(preset.id.as_str()) {
            continue;
        }
        if folded_names_equal(name, &preset.name) {
            return Err(ThemeNameError::Duplicate);
        }
    }
    Ok(())
}

fn theme_name_available(
    name: &str,
    category: ThemeCategory,
    custom_themes: &[CustomTheme],
) -> bool {
    validate_custom_theme_name(name, category, custom_themes, None).is_ok()
}

/// A unique display name in `category`, keeping `base` when available and otherwise appending
/// the `副本` suffix (numbered for further collisions) while respecting the 64-character limit.
pub fn unique_theme_name(
    base: &str,
    category: ThemeCategory,
    custom_themes: &[CustomTheme],
) -> String {
    let cleaned: String = base.chars().filter(|ch| !ch.is_control()).collect();
    let trimmed = cleaned.trim();
    let base = if trimmed.is_empty() {
        strings::THEME_DEFAULT_NAME
    } else {
        trimmed
    };
    if theme_name_available(base, category, custom_themes) {
        return base.to_owned();
    }
    let base_chars: Vec<char> = base.chars().collect();
    for ordinal in 1usize.. {
        let suffix = strings::theme_copy_suffix(ordinal);
        let suffix_len = suffix.chars().count();
        let keep = base_chars.len().min(64usize.saturating_sub(suffix_len));
        let prefix: String = base_chars[..keep].iter().collect();
        let candidate = format!("{}{suffix}", prefix.trim_end());
        if theme_name_available(&candidate, category, custom_themes) {
            return candidate;
        }
    }
    unreachable!("unique theme name loop always terminates under the 64-char cap")
}

/// Allocates a valid custom-theme ID that does not collide with built-ins or existing customs.
pub fn next_custom_theme_id(custom_themes: &[CustomTheme]) -> String {
    for ordinal in 1usize.. {
        let candidate = format!("custom:{ordinal}");
        if valid_custom_id(&candidate) && !custom_themes.iter().any(|theme| theme.id == candidate) {
            return candidate;
        }
    }
    unreachable!("custom theme id loop always terminates")
}

fn parse_custom_theme(value: &Json) -> Option<CustomTheme> {
    exact_object(value, &["id", "name", "category", "palette", "syntax"])?;
    let id = value.get("id")?.as_str()?;
    let name = value.get("name")?.as_str()?;
    let category = ThemeCategory::parse(value.get("category")?.as_str()?)?;
    if !valid_custom_id(id) || !valid_custom_name(name) {
        return None;
    }
    let palette = parse_palette(value.get("palette")?)?;
    let syntax = parse_syntax_palette(value.get("syntax")?)?;
    Some(CustomTheme::new(id, name, category, palette, syntax))
}

fn hex_colors_value(fields: &[&str], colors: &[Color]) -> Json {
    Json::Object(
        fields
            .iter()
            .zip(colors)
            .map(|(key, color)| ((*key).to_owned(), Json::String(opaque_hex(*color))))
            .collect(),
    )
}

fn custom_theme_value(theme: &CustomTheme) -> Json {
    Json::Object(vec![
        ("id".to_owned(), Json::String(theme.id.clone())),
        ("name".to_owned(), Json::String(theme.name.clone())),
        (
            "category".to_owned(),
            Json::String(theme.category.as_str().to_owned()),
        ),
        (
            "palette".to_owned(),
            hex_colors_value(&PALETTE_FIELDS, &theme.palette.token_colors()),
        ),
        (
            "syntax".to_owned(),
            hex_colors_value(&SYNTAX_FIELDS, &theme.syntax.colors()),
        ),
    ])
}

/// Serializes the custom-theme collection as versioned JSON for the settings store.
pub fn custom_themes_to_json(themes: &[CustomTheme]) -> String {
    let value = Json::Object(vec![
        ("version".to_owned(), Json::Uint(CUSTOM_THEMES_VERSION)),
        (
            "themes".to_owned(),
            Json::Array(themes.iter().map(custom_theme_value).collect()),
        ),
    ]);
    rune_json::to_string(&value)
        .unwrap_or_else(|_| format!("{{\"version\":{CUSTOM_THEMES_VERSION},\"themes\":[]}}"))
}

/// Strictly parses the versioned custom-theme collection; any malformed field rejects the whole
/// collection so callers fall back to the empty collection.
pub fn custom_themes_from_json(raw: &str) -> Option<Vec<CustomTheme>> {
    let value = rune_json::parse_owned(raw).ok()?;
    exact_object(&value, &["version", "themes"])?;
    if value.get("version")?.as_u64()? != CUSTOM_THEMES_VERSION {
        return None;
    }
    let items = value.get("themes")?.as_array()?;
    let mut themes: Vec<CustomTheme> = Vec::with_capacity(items.len());
    for item in items {
        let theme = parse_custom_theme(item)?;
        if themes.iter().any(|existing| existing.id == theme.id) {
            return None;
        }
        themes.push(theme);
    }
    Some(themes)
}

fn study_kit_for(palette: StudyPalette, dark: bool) -> Kit {
    let p = palette;
    let mut k = Kit::neutral(dark);
    k.dark = dark;
    let c = &mut k.c;
    // Surfaces: sage canvas, paper cards, tinted accent surfaces and dark code bands.
    c.page = p.canvas;
    c.bg_deep = p.canvas;
    c.bg_base = p.paper;
    c.layer_01 = p.paper;
    c.layer_02 = p.accent_surface;
    c.layer_03 = p.code_highlight;
    c.layer_04 = p.accent_surface;
    c.bg_inverse = p.ink;
    c.bg_contrast = p.ink;
    c.bg_button_neutral = p.paper;
    c.bg_icon_button_contrast = p.ink;
    c.surface_base = p.accent_surface;
    c.surface_weak = p.accent_surface;
    c.surface_hover = p.accent_surface;
    c.surface_raised = p.paper;
    c.surface_raised_base = p.paper;
    c.surface_raised_hover = p.accent_surface;
    c.surface_float = p.paper;
    c.surface_disabled = p.accent_surface;
    // Text.
    c.text_base = p.ink;
    c.text_strong = p.ink;
    c.text_muted = p.muted;
    c.text_faint = p.muted;
    c.text_weak = p.muted;
    c.text_inverse = p.paper;
    c.text_contrast = p.paper;
    c.text_invert_strong = p.paper;
    c.text_accent = p.accent;
    c.std_text = p.ink;
    // Icons.
    c.icon_base = p.ink;
    c.icon_muted = p.muted;
    c.icon_faint = p.muted;
    c.icon_weaker = p.muted;
    c.icon_inverse = p.paper;
    c.icon_contrast = p.paper;
    c.icon_accent = p.accent;
    c.std_icon = p.muted;
    c.std_icon_strong = p.ink;
    c.std_icon_invert = p.paper;
    // Borders and focus.
    c.border_base = p.border;
    c.border_muted = p.border;
    c.border_strong = p.border;
    c.border_weak = p.border;
    c.border_hover = p.accent;
    c.border_active = p.accent;
    c.border_disabled = p.border;
    c.border_focus = p.accent;
    c.std_border = p.border;
    // Accent and interaction overlays.
    c.bg_accent = p.accent;
    c.submit_fg = p.on_accent;
    c.submit_icon = p.on_accent;
    c.hover = p.ink.alpha(if dark { 0.08 } else { 0.05 });
    c.pressed = p.ink.alpha(if dark { 0.14 } else { 0.09 });
    c.contrast_hover = p.paper.alpha(0.12);
    c.contrast_pressed = p.paper.alpha(0.20);
    c.knob = p.on_accent;
    c.knob_on = p.on_accent;
    k.radius = Radius {
        xs: 6.0,
        sm: 10.0,
        md: 14.0,
        lg: 18.0,
        xl: 20.0,
    };
    k
}

/// Builds Rune kit's semantic tokens with the Study palette applied to both appearances, so no
/// component falls back to Rune's neutral blue-grey theme tokens.
pub fn study_kit(dark: bool) -> Kit {
    study_kit_for(StudyPalette::for_theme(dark), dark)
}

/// Source editor text padding inside the paper card (also reserved in the height budget).
pub const EDITOR_TEXT_PADDING: f32 = 12.0;
/// Standard source editor font size before document font-size scaling.
pub const EDITOR_FONT_SIZE: f32 = 13.5;
/// Standard source editor line height before document font-size scaling.
pub const EDITOR_LINE_HEIGHT: f32 = 24.0;
/// Standard code-block font size before document font-size scaling.
pub const CODE_FONT_SIZE: f32 = 13.0;
/// Standard code-block line height before document font-size scaling.
pub const CODE_LINE_HEIGHT: f32 = 20.0;
/// Code-block inner padding on both axes.
pub const CODE_BLOCK_PADDING: f32 = 12.0;
/// Built-in Markdown code-block corner radius and hairline border.
pub const CODE_BLOCK_RADIUS: f32 = 14.0;
pub const CODE_BLOCK_BORDER: f32 = 0.5;

/// The resolved 书房 appearance tokens for one active theme preset, effective appearance and
/// document font size, shared by the library, preview, editor, settings and slash palette. UI
/// chrome keeps fixed sizes; only preview document content and the source editor read
/// [`StudyTheme::font_scale`].
#[derive(Clone)]
pub struct StudyTheme {
    /// The resolved palette's raw colours.
    pub palette: StudyPalette,
    /// Rune kit's semantic tokens for surfaces and components.
    pub kit: Kit,
    /// Editor tokens: [`StudyTheme::kit`] with monospace `TextArea` metrics.
    pub editor_kit: Kit,
    /// The 书房 Markdown look (fonts, spacing, code panels, link/quote inks).
    pub markdown: MarkdownStyle,
    /// Syntax colours for the dark code panels.
    pub syntax: SyntaxTheme,
    /// Document font scale (1.0 standard, 1.15 large, 1.30 extra large).
    pub font_scale: f32,
    /// Optional featured theme motion descriptor for the resolved preset.
    pub featured_motion: Option<ThemeFeaturedMotion>,
}

impl StudyTheme {
    /// Resolves every appearance token for the given effective appearance with the standard
    /// document font size.
    pub fn for_theme(dark: bool) -> Self {
        Self::for_theme_with_font_size(dark, FontSize::Standard)
    }

    /// Resolves every appearance token for the given effective appearance and document font size.
    pub fn for_theme_with_font_size(dark: bool, font_size: FontSize) -> Self {
        let category = if dark {
            ThemeCategory::Dark
        } else {
            ThemeCategory::Light
        };
        Self::for_preset(&ThemePreset::study(category), font_size)
    }

    /// Resolves the active light/dark theme slot for the effective appearance (follow-system or
    /// forced) and scales document typography by the persisted font size.
    pub fn resolve(settings: &AppSettings, system_dark: bool) -> Self {
        let category = if settings.effective_dark(system_dark) {
            ThemeCategory::Dark
        } else {
            ThemeCategory::Light
        };
        let preset = resolve_preset(
            category,
            settings.slot_id(category),
            &settings.custom_themes,
        );
        Self::for_preset(&preset, settings.font_size)
    }

    /// Builds the complete per-frame theme from one resolved preset and document font size.
    pub fn for_preset(preset: &ThemePreset, font_size: FontSize) -> Self {
        let dark = preset.category == ThemeCategory::Dark;
        let palette = preset.palette;
        let kit = study_kit_for(palette, dark);
        let scale = font_size.scale();
        let mut editor_kit = kit.clone();
        editor_kit.metrics.text_area = Some(TextAreaMetrics {
            style: TextStyle::new(EDITOR_FONT_SIZE * scale, 400.0)
                .lh(EDITOR_LINE_HEIGHT * scale)
                .mono(),
            padding: EDITOR_TEXT_PADDING,
        });
        let syntax = preset.syntax.to_syntax_theme(dark);
        // `SyntaxTheme` is `Copy`, so markdown and the syntax field share the same theme by value.
        let markdown = markdown_style(&kit, palette, syntax, scale);
        Self {
            palette,
            kit,
            editor_kit,
            markdown,
            syntax,
            font_scale: scale,
            featured_motion: preset.featured_motion,
        }
    }

    /// The scaled source editor line height used by edit-screen height budgets.
    pub fn editor_line_height(&self) -> f32 {
        EDITOR_LINE_HEIGHT * self.font_scale
    }
}

/// The 书房 Markdown look: 15pt body with airy line height, 30/800 titles, deep-green link
/// ink, dark ink-green code/diff panels (with a dark-legible syntax palette) and tinted pills.
fn markdown_style(k: &Kit, p: StudyPalette, syntax: SyntaxTheme, scale: f32) -> MarkdownStyle {
    MarkdownStyle::from_kit(k)
        .syntax_theme(syntax)
        .body_font(TextStyle::new(15.0 * scale, 400.0).lh(26.7 * scale))
        .heading_font(1, TextStyle::new(30.0 * scale, 800.0).lh(36.0 * scale))
        .heading_font(2, TextStyle::new(20.0 * scale, 700.0).lh(28.0 * scale))
        .heading_font(3, TextStyle::new(17.0 * scale, 700.0).lh(24.0 * scale))
        .heading_font(4, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .heading_font(5, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .heading_font(6, TextStyle::new(13.0 * scale, 600.0).lh(20.0 * scale))
        .code_block_font(
            TextStyle::new(CODE_FONT_SIZE * scale, 400.0)
                .lh(CODE_LINE_HEIGHT * scale)
                .mono(),
        )
        .heading_margin(1, 4.0, 10.0)
        .heading_margin(2, 20.0, 8.0)
        .heading_margin(3, 16.0, 6.0)
        .paragraph_margin(0.0, 14.0)
        .link(p.accent)
        .strong_weight(700.0)
        .inline_code_bg(p.accent_surface)
        .inline_code_text(p.ink)
        .quote(p.accent, 3.0, 12.0, p.muted)
        .code_block(p.code_bg, p.code_highlight)
        .code_block_radius(CODE_BLOCK_RADIUS)
        .code_block_padding(CODE_BLOCK_PADDING, CODE_BLOCK_PADDING)
        .code_block_text(p.code_ink)
        .diff(p.code_highlight, p.diff_removed)
        .diff_text(p.code_ink, p.code_ink)
        .diff_hunk(p.code_muted)
        .diagram_max_width(296.0)
}
