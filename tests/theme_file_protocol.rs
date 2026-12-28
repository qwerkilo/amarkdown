//! Supplementary protocol tests for ticket 07's versioned single-theme JSON file schema:
//! exact round-trip serialization, strict field/type/colour/name/id/category/schema/version
//! validation, the 64 KiB raw byte cap, UTF-8/JSON rejection, deterministic same-name copy and
//! ID-collision import preparation, and sanitized/default/unique suggested export filenames.

use rune::Color;
use rune_json::Value as Json;

use amarkdown::strings;
use amarkdown::theme::{
    CustomTheme, StudyPalette, ThemeCategory, ThemeNameError, ThemeSyntaxPalette, builtin_presets,
    study_kit,
};
use amarkdown::theme_file::{
    DEFAULT_EXPORT_FILENAME, MAX_THEME_FILE_BYTES, THEME_FILE_SCHEMA, THEME_FILE_VERSION,
    ThemeFileError, ThemeFileIdError, parse_theme_file_bytes, prepare_imported_theme,
    suggested_theme_filename, theme_file_to_json,
};

const PALETTE_KEYS: [&str; 13] = [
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

const SYNTAX_KEYS: [&str; 17] = [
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

fn fixture_hex(seed: u8, index: usize) -> String {
    let i = index as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        seed.wrapping_add(i.wrapping_mul(7)),
        seed.wrapping_add(i.wrapping_mul(11)).wrapping_add(0x20),
        seed.wrapping_add(i.wrapping_mul(13)).wrapping_add(0x40)
    )
}

fn fixture_color(seed: u8, index: usize) -> Color {
    rune::color::hex(&fixture_hex(seed, index)).expect("valid fixture hex")
}

fn fixture_syntax(seed: u8) -> ThemeSyntaxPalette {
    let mut syntax = ThemeSyntaxPalette::from_kit(&study_kit(true));
    syntax.keyword = fixture_color(seed, 0);
    syntax.string = fixture_color(seed, 1);
    syntax.number = fixture_color(seed, 2);
    syntax.comment = fixture_color(seed, 3);
    syntax.type_ = fixture_color(seed, 4);
    syntax.function = fixture_color(seed, 5);
    syntax.property = fixture_color(seed, 6);
    syntax.punctuation = fixture_color(seed, 7);
    syntax.inserted = fixture_color(seed, 8);
    syntax.deleted = fixture_color(seed, 9);
    syntax.parameter = fixture_color(seed, 10);
    syntax.heading = fixture_color(seed, 11);
    syntax.link = fixture_color(seed, 12);
    syntax.operator = fixture_color(seed, 13);
    syntax.regex = fixture_color(seed, 14);
    syntax.attribute = fixture_color(seed, 15);
    syntax.variable = fixture_color(seed, 16);
    syntax
}

fn fixture_theme(id: &str, name: &str, category: ThemeCategory) -> CustomTheme {
    let seed = if category == ThemeCategory::Dark {
        0x60
    } else {
        0x20
    };
    let palette =
        StudyPalette::from_token_colors(std::array::from_fn(|index| fixture_color(seed, index)));
    CustomTheme::new(
        id,
        name,
        category,
        palette,
        fixture_syntax(seed.wrapping_add(0x40)),
    )
}

fn json_string(theme: &CustomTheme) -> String {
    theme_file_to_json(theme)
}

fn parsed_json(theme: &CustomTheme) -> Json {
    rune_json::parse_owned(&theme_file_to_json(theme)).expect("exported theme JSON parses")
}

fn serialize(value: &Json) -> Vec<u8> {
    rune_json::to_string(value)
        .expect("mutated fixture JSON serializes")
        .into_bytes()
}

fn parse_err(bytes: &[u8]) -> ThemeFileError {
    parse_theme_file_bytes(bytes).expect_err("fixture JSON must be rejected")
}

#[test]
fn theme_file_schema_roundtrips_all_fields_and_uses_versioned_schema() {
    for (id, name, category) in [
        ("custom:aurora-light", "极光浅色", ThemeCategory::Light),
        ("custom:midnight-dark", "夜岚", ThemeCategory::Dark),
    ] {
        let theme = fixture_theme(id, name, category);
        let text = json_string(&theme);
        assert!(text.len() <= MAX_THEME_FILE_BYTES);
        let value = rune_json::parse_owned(&text).expect("exported JSON parses");
        let entries = value.as_object().expect("theme file is an object");
        let keys: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "schema", "version", "id", "name", "category", "palette", "syntax"
            ],
            "exact schema field order"
        );
        assert_eq!(
            value.get("schema").and_then(Json::as_str),
            Some(THEME_FILE_SCHEMA)
        );
        assert_eq!(
            value.get("version").and_then(Json::as_u64),
            Some(THEME_FILE_VERSION)
        );
        assert_eq!(THEME_FILE_SCHEMA, "amarkdown-theme");
        assert_eq!(THEME_FILE_VERSION, 1);
        for (section, keys) in [("palette", &PALETTE_KEYS[..]), ("syntax", &SYNTAX_KEYS[..])] {
            let object = value
                .get(section)
                .and_then(Json::as_object)
                .unwrap_or_else(|| panic!("{section} is an object"));
            assert_eq!(
                object.len(),
                keys.len(),
                "{section} has the exact colour field set"
            );
            for (index, key) in keys.iter().enumerate() {
                assert_eq!(object[index].0, *key, "{section} colour order");
                let raw = object[index].1.as_str().expect("colour is a string");
                assert_eq!(raw.len(), 7, "{section}.{key} is #rrggbb");
                assert!(raw.starts_with('#'));
                assert!(raw[1..].bytes().all(|byte| byte.is_ascii_hexdigit()));
            }
        }
        let parsed = parse_theme_file_bytes(text.as_bytes()).expect("round-trip parses");
        assert_eq!(
            parsed, theme,
            "all fields, colours and syntax colours round-trip"
        );
    }

    // Uppercase hex digits are valid opaque #rrggbb colours and round-trip to lowercase.
    let mut upper = parsed_json(&fixture_theme("custom:upper", "大写", ThemeCategory::Light));
    let canvas = upper
        .get_mut("palette")
        .and_then(|palette| palette.get_mut("canvas"))
        .expect("palette.canvas");
    *canvas = Json::String("#ABCDEF".to_owned());
    let parsed = parse_theme_file_bytes(&serialize(&upper)).expect("uppercase hex accepted");
    assert_eq!(parsed.palette.canvas, rune::color::hex("#abcdef").unwrap());
}

#[test]
fn theme_file_rejects_missing_unknown_duplicate_and_wrong_type_fields() {
    let theme = fixture_theme("custom:fields", "字段", ThemeCategory::Light);

    for field in [
        "schema", "version", "id", "name", "category", "palette", "syntax",
    ] {
        let mut value = parsed_json(&theme);
        let entries = value.as_object_mut().expect("object");
        entries.retain(|(key, _)| key != field);
        assert_eq!(
            parse_err(&serialize(&value)),
            ThemeFileError::MissingField {
                field: field.to_owned()
            },
            "missing top-level {field}"
        );
    }
    for (section, keys) in [("palette", &PALETTE_KEYS[..]), ("syntax", &SYNTAX_KEYS[..])] {
        for key in keys {
            let mut value = parsed_json(&theme);
            let entries = value
                .get_mut(section)
                .and_then(Json::as_object_mut)
                .expect("section object");
            entries.retain(|(name, _)| name != key);
            assert_eq!(
                parse_err(&serialize(&value)),
                ThemeFileError::MissingField {
                    field: format!("{section}.{key}")
                },
                "missing {section}.{key}"
            );
        }
    }

    let mut value = parsed_json(&theme);
    value
        .as_object_mut()
        .unwrap()
        .push(("extra".to_owned(), Json::String("x".to_owned())));
    assert_eq!(
        parse_err(&serialize(&value)),
        ThemeFileError::UnknownField {
            field: "extra".to_owned()
        }
    );
    for section in ["palette", "syntax"] {
        let mut value = parsed_json(&theme);
        value
            .get_mut(section)
            .and_then(Json::as_object_mut)
            .unwrap()
            .push(("extra".to_owned(), Json::String("#000000".to_owned())));
        assert_eq!(
            parse_err(&serialize(&value)),
            ThemeFileError::UnknownField {
                field: format!("{section}.extra")
            }
        );
    }

    let raw = json_string(&theme);
    let duplicate_root = raw.replacen('{', "{\"name\":\"重复\",", 1);
    assert_eq!(
        parse_err(duplicate_root.as_bytes()),
        ThemeFileError::DuplicateField {
            field: "name".to_owned()
        }
    );
    let escaped_duplicate = raw.replacen("\"name\":", "\"name\":\"重复\",\"\\u006eame\":", 1);
    assert_eq!(
        parse_err(escaped_duplicate.as_bytes()),
        ThemeFileError::DuplicateField {
            field: "name".to_owned()
        }
    );
    let duplicate_palette = raw.replacen("\"canvas\":", "\"canvas\":\"#000000\",\"canvas\":", 1);
    assert_eq!(
        parse_err(duplicate_palette.as_bytes()),
        ThemeFileError::DuplicateField {
            field: "palette.canvas".to_owned()
        }
    );
    let duplicate_syntax = raw.replacen("\"keyword\":", "\"keyword\":\"#000000\",\"keyword\":", 1);
    assert_eq!(
        parse_err(duplicate_syntax.as_bytes()),
        ThemeFileError::DuplicateField {
            field: "syntax.keyword".to_owned()
        }
    );

    for (field, replacement) in [
        ("schema", Json::Uint(1)),
        ("version", Json::String("1".to_owned())),
        ("id", Json::Bool(true)),
        ("name", Json::Array(vec![Json::String("x".to_owned())])),
        ("category", Json::Null),
        ("palette", Json::Array(Vec::new())),
        ("syntax", Json::String("x".to_owned())),
    ] {
        let mut value = parsed_json(&theme);
        *value.get_mut(field).expect("top field") = replacement;
        let error = parse_err(&serialize(&value));
        assert_eq!(
            error,
            ThemeFileError::WrongType {
                field: field.to_owned()
            },
            "wrong type {field}"
        );
        assert!(error.message().contains(field));
    }
    for (path, section, key) in [
        ("palette.canvas", "palette", "canvas"),
        ("syntax.keyword", "syntax", "keyword"),
    ] {
        let mut value = parsed_json(&theme);
        *value
            .get_mut(section)
            .and_then(|object| object.get_mut(key))
            .expect("colour field") = Json::Uint(1);
        assert_eq!(
            parse_err(&serialize(&value)),
            ThemeFileError::WrongType {
                field: path.to_owned()
            }
        );
    }
    for raw in ["[]", "\"theme\"", "null", "42"] {
        assert_eq!(
            parse_err(raw.as_bytes()),
            ThemeFileError::NotObject,
            "root {raw} is not an object"
        );
    }
}

#[test]
fn theme_file_rejects_invalid_colours_in_every_palette_and_syntax_field() {
    let theme = fixture_theme("custom:colors", "颜色", ThemeCategory::Light);
    for (section, keys, labels) in [
        (
            "palette",
            &PALETTE_KEYS[..],
            &strings::THEME_COLOR_LABELS[..],
        ),
        (
            "syntax",
            &SYNTAX_KEYS[..],
            &strings::THEME_SYNTAX_LABELS[..],
        ),
    ] {
        for (index, key) in keys.iter().enumerate() {
            let path = format!("{section}.{key}");
            for invalid in [
                "",
                "#123",
                "#1234567",
                "#12345g",
                "#GGGGGG",
                "123456",
                "#12345678",
                " #123456",
                "#123456 ",
                "red",
            ] {
                let mut value = parsed_json(&theme);
                *value
                    .get_mut(section)
                    .and_then(|object| object.get_mut(key))
                    .expect("colour field") = Json::String(invalid.to_owned());
                let error = parse_err(&serialize(&value));
                assert_eq!(
                    error,
                    ThemeFileError::InvalidColor {
                        field: path.clone()
                    },
                    "{path} rejects {invalid:?}"
                );
                let message = error.message();
                assert!(
                    message.contains(&path) && message.contains(labels[index]),
                    "readable colour error for {path}: {message}"
                );
            }
        }
    }
}

#[test]
fn theme_file_rejects_schema_version_category_id_and_name_rules() {
    let theme = fixture_theme("custom:rules", "规则", ThemeCategory::Light);
    let with = |field: &str, replacement: Json| -> Vec<u8> {
        let mut value = parsed_json(&theme);
        *value.get_mut(field).expect("top field") = replacement;
        serialize(&value)
    };

    assert_eq!(
        parse_err(&with("schema", Json::String("other-theme".to_owned()))),
        ThemeFileError::UnsupportedSchema {
            value: "other-theme".to_owned()
        }
    );
    for version in [0, 2, 999] {
        let error = parse_err(&with("version", Json::Uint(version)));
        assert_eq!(error, ThemeFileError::UnsupportedVersion { version });
        assert!(error.message().contains(&version.to_string()));
    }
    assert_eq!(
        parse_err(&with("category", Json::String("sepia".to_owned()))),
        ThemeFileError::InvalidCategory {
            value: "sepia".to_owned()
        }
    );
    assert_eq!(
        parse_err(&with("category", Json::String("Light".to_owned()))),
        ThemeFileError::InvalidCategory {
            value: "Light".to_owned()
        }
    );

    let long_id = "a".repeat(65);
    let long_control_id = format!("id{}", '\u{1}');
    for (id, expected) in [
        ("", ThemeFileIdError::Empty),
        (" custom:id", ThemeFileIdError::Shape),
        ("custom:id ", ThemeFileIdError::Shape),
        ("custom id", ThemeFileIdError::Shape),
        (long_control_id.as_str(), ThemeFileIdError::Shape),
        (long_id.as_str(), ThemeFileIdError::TooLong),
        ("study-light", ThemeFileIdError::Reserved),
        ("nord", ThemeFileIdError::Reserved),
        ("begonia-letter", ThemeFileIdError::Reserved),
        ("akatsuki-moon", ThemeFileIdError::Reserved),
    ] {
        let error = parse_err(&with("id", Json::String(id.to_owned())));
        assert_eq!(
            error,
            ThemeFileError::InvalidId { kind: expected },
            "id {id:?}"
        );
        assert!(!error.message().is_empty());
    }
    // Every built-in stable ID (all 52 presets) is reserved against theme files.
    for preset in builtin_presets() {
        let error = parse_err(&with("id", Json::String(preset.id.clone())));
        assert_eq!(
            error,
            ThemeFileError::InvalidId {
                kind: ThemeFileIdError::Reserved
            },
            "built-in id {}",
            preset.id
        );
    }
    assert!(parse_theme_file_bytes(&with("id", Json::String("custom:ok".to_owned()))).is_ok());

    let long_name = "名".repeat(65);
    let ok_name = "名".repeat(64);
    let control_name = format!("名{}称", '\u{7}');
    for (name, expected) in [
        ("", ThemeNameError::Empty),
        ("   ", ThemeNameError::Empty),
        (" 名", ThemeNameError::Untrimmed),
        ("名 ", ThemeNameError::Untrimmed),
        (control_name.as_str(), ThemeNameError::Control),
        (long_name.as_str(), ThemeNameError::TooLong),
    ] {
        let error = parse_err(&with("name", Json::String(name.to_owned())));
        assert_eq!(error, ThemeFileError::InvalidName { error: expected });
        assert!(!error.message().is_empty());
    }
    assert!(
        parse_theme_file_bytes(&with("name", Json::String(ok_name))).is_ok(),
        "64-character name is accepted"
    );

    // Untrusted field/value echoes are control-free and bounded before reaching the notice row.
    let mut control_field = parsed_json(&theme);
    control_field
        .as_object_mut()
        .unwrap()
        .push((format!("bad{}key", '\u{1}'), Json::Null));
    let mut long_field = parsed_json(&theme);
    long_field.as_object_mut().unwrap().push((
        format!("junk{}", "x".repeat(2000)),
        Json::String("x".repeat(2000)),
    ));
    for error in [
        parse_err(&serialize(&control_field)),
        parse_err(&serialize(&long_field)),
        parse_err(&with(
            "schema",
            Json::String(format!("evil{}", "\n".repeat(500))),
        )),
        parse_err(&with(
            "category",
            Json::String(format!("cat{}", "\u{7}".repeat(500))),
        )),
    ] {
        let message = error.message();
        assert!(
            message.chars().count() <= 96,
            "notice error message stays bounded: {message:?}"
        );
        assert!(
            !message.chars().any(char::is_control),
            "notice error message strips control characters: {message:?}"
        );
    }
    assert!(
        parse_theme_file_bytes(&with(
            "name",
            Json::String(strings::THEME_STUDY_LIGHT.to_owned())
        ))
        .is_ok(),
        "same-name built-in imports are accepted and resolved as copies later"
    );
}

#[test]
fn theme_file_enforces_64_kib_limit_utf8_json_syntax_and_error_messages() {
    assert_eq!(MAX_THEME_FILE_BYTES, 64 * 1024);
    let theme = fixture_theme("custom:limits", "限制", ThemeCategory::Light);
    let text = json_string(&theme);

    let mut exact = text.clone().into_bytes();
    exact.resize(MAX_THEME_FILE_BYTES, b' ');
    assert_eq!(exact.len(), MAX_THEME_FILE_BYTES);
    assert!(
        parse_theme_file_bytes(&exact).is_ok(),
        "exactly 64 KiB is accepted"
    );
    let mut too_large = exact.clone();
    too_large.push(b' ');
    let error = parse_err(&too_large);
    assert_eq!(error, ThemeFileError::TooLarge);
    assert_eq!(error.message(), strings::THEME_FILE_TOO_LARGE);

    assert_eq!(parse_err(b"{\xff}"), ThemeFileError::InvalidUtf8);
    assert_eq!(
        ThemeFileError::InvalidUtf8.message(),
        strings::THEME_FILE_INVALID_UTF8
    );
    // Size limit takes precedence over UTF-8 decoding.
    let mut over_and_invalid = vec![0xff; MAX_THEME_FILE_BYTES + 1];
    assert_eq!(parse_err(&over_and_invalid), ThemeFileError::TooLarge);
    over_and_invalid.truncate(8);
    assert_eq!(parse_err(&over_and_invalid), ThemeFileError::InvalidUtf8);

    for malformed in ["", "{", "{\"schema\":", "{} trailing", "{\"a\":1,}"] {
        let error = parse_err(malformed.as_bytes());
        assert!(
            matches!(error, ThemeFileError::InvalidJson { line: _, col: _ }),
            "malformed JSON {malformed:?} -> InvalidJson, got {error:?}"
        );
        let message = error.message();
        assert!(
            message.contains("JSON") && message.contains('行') && message.contains('列'),
            "readable JSON error: {message}"
        );
    }

    let duplicate = ThemeFileError::DuplicateField {
        field: "name".to_owned(),
    };
    assert_eq!(
        duplicate.message(),
        strings::theme_file_duplicate_field("name")
    );
    let missing = ThemeFileError::MissingField {
        field: "syntax.link".to_owned(),
    };
    assert_eq!(
        missing.message(),
        strings::theme_file_missing_field("syntax.link")
    );
    let unknown = ThemeFileError::UnknownField {
        field: "extra".to_owned(),
    };
    assert_eq!(
        unknown.message(),
        strings::theme_file_unknown_field("extra")
    );
    assert!(ThemeFileError::NotObject.message().contains("JSON 对象"));
    assert!(
        ThemeFileError::InvalidId {
            kind: ThemeFileIdError::Reserved
        }
        .message()
        .contains("内置")
    );
}

#[test]
fn imported_theme_names_copy_increment_and_ids_collide_safely() {
    let existing = fixture_theme("custom:aurora", "极光", ThemeCategory::Light);
    let mut incoming = fixture_theme("custom:aurora", "极光", ThemeCategory::Light);
    incoming.palette.canvas = rune::color::hex("#123456").unwrap();
    incoming.syntax.variable = rune::color::hex("#234567").unwrap();

    let first = prepare_imported_theme(incoming.clone(), std::slice::from_ref(&existing));
    assert_eq!(first.name, "极光 副本");
    assert_eq!(first.id, "custom:1", "colliding ID uses next free custom:N");
    assert_eq!(first.palette.canvas, incoming.palette.canvas);
    assert_eq!(first.syntax.variable, incoming.syntax.variable);
    assert_eq!(first.category, ThemeCategory::Light);

    let mut collection = vec![existing.clone(), first.clone()];
    let second = prepare_imported_theme(incoming.clone(), &collection);
    assert_eq!(second.name, "极光 副本 2");
    assert_eq!(second.id, "custom:2");
    collection.push(second);

    let third = prepare_imported_theme(incoming.clone(), &collection);
    assert_eq!(third.name, "极光 副本 3");

    // Free IDs and names are preserved exactly, including cross-category same names.
    let fresh = fixture_theme("custom:fresh", "新主题", ThemeCategory::Dark);
    let imported = prepare_imported_theme(fresh.clone(), &collection);
    assert_eq!(imported, fresh, "fresh id and name stay stable");

    let mut cross = fixture_theme("custom:cross", "极光", ThemeCategory::Dark);
    cross.name = "极光".to_owned();
    let imported_cross = prepare_imported_theme(cross.clone(), &collection);
    assert_eq!(imported_cross.name, "极光");
    assert_eq!(imported_cross.id, "custom:cross");

    // Case-fold collision against an existing name in the same category.
    let existing_ascii = fixture_theme("custom:ascii", "Aurora", ThemeCategory::Light);
    let mut incoming_lower = fixture_theme("custom:lower", "aurora", ThemeCategory::Light);
    incoming_lower.name = "aurora".to_owned();
    let imported_lower =
        prepare_imported_theme(incoming_lower, std::slice::from_ref(&existing_ascii));
    assert_eq!(imported_lower.name, "aurora 副本");

    // Built-in preset names are reserved in their category and resolved as copies too.
    let mut builtin_named = fixture_theme(
        "custom:study-copy",
        strings::THEME_STUDY_LIGHT,
        ThemeCategory::Light,
    );
    builtin_named.name = strings::THEME_STUDY_LIGHT.to_owned();
    let imported_builtin = prepare_imported_theme(builtin_named, &[]);
    assert_eq!(
        imported_builtin.name,
        format!("{} 副本", strings::THEME_STUDY_LIGHT)
    );

    // Long names stay within the 64-character rule after appending the copy suffix.
    let long = "长".repeat(64);
    let long_existing = fixture_theme("custom:long", &long, ThemeCategory::Light);
    let mut long_incoming = fixture_theme("custom:long-in", &long, ThemeCategory::Light);
    long_incoming.name = long;
    let imported_long = prepare_imported_theme(long_incoming, std::slice::from_ref(&long_existing));
    assert!(imported_long.name.chars().count() <= 64);
    assert!(imported_long.name.ends_with(" 副本"));
    assert_ne!(imported_long.id, "custom:long");

    // A colon custom ID that is not reserved stays usable while collisions are deterministic.
    let occupied_one = fixture_theme("custom:1", "占位一", ThemeCategory::Light);
    let occupied_two = fixture_theme("custom:2", "占位二", ThemeCategory::Light);
    let colliding = fixture_theme("custom:2", "撞号", ThemeCategory::Light);
    let resolved = prepare_imported_theme(colliding, &[occupied_one, occupied_two]);
    assert_eq!(resolved.id, "custom:3");
}

#[test]
fn export_suggested_filename_is_sanitized_default_and_unique() {
    let unsafe_name = "极光/夜:测试?*\"<>|\\";
    let light = fixture_theme("custom:unsafe-light", unsafe_name, ThemeCategory::Light);
    let filename = suggested_theme_filename(&light, std::slice::from_ref(&light));
    assert!(filename.ends_with(".json"));
    assert!(
        !filename.chars().any(|ch| matches!(
            ch,
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
        ) || ch.is_control()),
        "sanitized filename has no unsafe characters: {filename:?}"
    );
    assert!(!filename.starts_with('.'));
    assert!(!filename.contains(".."));

    for name in ["...", "///", " ... ", "\u{1}"] {
        let mut theme = fixture_theme("custom:default", name, ThemeCategory::Light);
        theme.name = name.to_owned();
        assert_eq!(
            suggested_theme_filename(&theme, std::slice::from_ref(&theme)),
            DEFAULT_EXPORT_FILENAME,
            "name {name:?} falls back to the default suggested filename"
        );
    }
    assert_eq!(DEFAULT_EXPORT_FILENAME, "amarkdown-theme.json");

    // Same display name in two categories is allowed; suggested filenames stay unique.
    let light_same = fixture_theme("custom:same-light", "极光", ThemeCategory::Light);
    let dark_same = fixture_theme("custom:same-dark", "极光", ThemeCategory::Dark);
    let collection = vec![light_same.clone(), dark_same.clone()];
    let first = suggested_theme_filename(&light_same, &collection);
    let second = suggested_theme_filename(&dark_same, &collection);
    assert_ne!(first, second);
    assert!(first.ends_with(".json") && second.ends_with(".json"));
    assert_eq!(
        first,
        suggested_theme_filename(&light_same, &collection),
        "deterministic"
    );
    assert_eq!(
        second,
        suggested_theme_filename(&dark_same, &collection),
        "deterministic"
    );

    // Very long names are truncated while preserving extension and uniqueness.
    let long_a = fixture_theme("custom:long-a", &"名".repeat(64), ThemeCategory::Light);
    let long_b = fixture_theme("custom:long-b", &"名".repeat(64), ThemeCategory::Dark);
    let long_collection = vec![long_a.clone(), long_b.clone()];
    let long_a_file = suggested_theme_filename(&long_a, &long_collection);
    let long_b_file = suggested_theme_filename(&long_b, &long_collection);
    assert_ne!(long_a_file, long_b_file);
    assert!(long_a_file.ends_with(".json"));
    assert!(
        long_a_file.chars().count() <= 64,
        "long filename {:?}",
        long_a_file
    );
    assert!(
        long_b_file.chars().count() <= 64,
        "long filename {:?}",
        long_b_file
    );

    // Filename dedupe uses the same full Unicode fold as theme names (Straße == STRASSE).
    let fold_a = fixture_theme("custom:fold-a", "Straße", ThemeCategory::Light);
    let fold_b = fixture_theme("custom:fold-b", "STRASSE", ThemeCategory::Light);
    let fold_collection = vec![fold_a.clone(), fold_b.clone()];
    let fold_a_file = suggested_theme_filename(&fold_a, &fold_collection);
    let fold_b_file = suggested_theme_filename(&fold_b, &fold_collection);
    assert_ne!(
        fold_a_file, fold_b_file,
        "Unicode-fold-equivalent names get distinct suggested filenames"
    );
    assert!(
        fold_b_file.ends_with("-2.json"),
        "second folded filename increments suffix: {fold_b_file:?}"
    );
}
