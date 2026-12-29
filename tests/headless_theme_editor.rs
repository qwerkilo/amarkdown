//! Ticket 06 acceptance tests through the single headless app seam: custom-theme creation
//! (blank category choice or copying the current theme), the live editor preview and contrast
//! warnings, inline validation, save/rename/delete/apply, persistence/fallback and geometry/a11y.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{
    KEY_APPEARANCE, KEY_CUSTOM_THEMES, KEY_THEME_DARK, KEY_THEME_LIGHT, MemorySettings,
    SettingsError, SettingsStore,
};
use amarkdown::strings;
use amarkdown::theme::{
    CustomTheme, STUDY_DARK_ID, STUDY_LIGHT_ID, StudyPalette, ThemeCategory, ThemePreset,
    ThemeSyntaxPalette, custom_themes_from_json, custom_themes_to_json, study_kit,
};
use rune::{ElementInfo, Key, Runtime, TouchPhase};

fn fixture() -> TempRoot {
    let root = TempRoot::new("theme-editor");
    root.file("山间小记.md", "# 山间小记\n\n清晨出发，沿溪而行。\n");
    root
}

fn launch_with_store(
    root: &TempRoot,
    store: impl SettingsStore + 'static,
    dark: bool,
    size: (f32, f32),
) -> Runtime<State> {
    let state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
    launch_state_in(state, dark, size)
}

fn custom_theme(
    id: &str,
    name: &str,
    category: ThemeCategory,
    canvas: &str,
    paper: &str,
    ink: &str,
    accent: &str,
) -> CustomTheme {
    let mut palette = StudyPalette::for_theme(category == ThemeCategory::Dark);
    palette.canvas = color(canvas);
    palette.paper = color(paper);
    palette.ink = color(ink);
    palette.muted = color(if category == ThemeCategory::Dark {
        "#a7b4c8"
    } else {
        "#5b6478"
    });
    palette.border = color(if category == ThemeCategory::Dark {
        "#2b3a55"
    } else {
        "#c3cde0"
    });
    palette.accent = color(accent);
    palette.accent_surface = palette.paper;
    palette.on_accent = color(if category == ThemeCategory::Dark {
        "#06121f"
    } else {
        "#ffffff"
    });
    palette.code_bg = color(if category == ThemeCategory::Dark {
        "#070c16"
    } else {
        "#15213a"
    });
    let syntax = ThemeSyntaxPalette::from_kit(&study_kit(true));
    CustomTheme::new(id, name, category, palette, syntax)
}

fn aurora_light() -> CustomTheme {
    custom_theme(
        "custom:aurora",
        "极光",
        ThemeCategory::Light,
        "#dbe4ff",
        "#f6f8ff",
        "#18213a",
        "#1d4ed8",
    )
}

fn midnight_dark() -> CustomTheme {
    custom_theme(
        "custom:midnight",
        "夜岚",
        ThemeCategory::Dark,
        "#0b1220",
        "#111b2e",
        "#e6edf7",
        "#38bdf8",
    )
}

fn seeded_themes(themes: &[CustomTheme]) -> MemorySettings {
    let store = MemorySettings::new();
    store
        .set(KEY_CUSTOM_THEMES, &custom_themes_to_json(themes))
        .unwrap();
    store
}

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    a11y_states_for(rt, role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|value| value == state)
}

fn assert_checked(rt: &Runtime<State>, name: &str, checked: bool) {
    let state = if checked { "checked" } else { "unchecked" };
    assert!(
        states_has(rt, "radio-button", name, state),
        "radio {name:?} should be {state}"
    );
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
        "theme selector should open as an independent sheet"
    );
}

fn open_new_blank_editor(rt: &mut Runtime<State>) {
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "editor should not be open before pressing 新建空白"
    );
    tap_button(rt, strings::THEME_NEW_BLANK);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok(),
        "theme editor should open for a new blank theme"
    );
}

fn cancel_click(rt: &mut Runtime<State>, path: &str) {
    rt.click(path);
    pump(rt);
}

fn clear_text_input(rt: &mut Runtime<State>, label: &str) {
    focus_textbox(rt, label);
    select_all(rt);
    press_key(rt, Key::Backspace);
    advance(rt, 0.1);
}

fn assert_no_custom_theme_saved(store: &MemorySettings, what: &str) {
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES),
        None,
        "{what}: invalid input must not save any theme"
    );
}

fn drag_picker(rt: &mut Runtime<State>, x: f32, from_y: f32, to_y: f32) {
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

/// Scrolls the open theme selector until the named element is inside its visible clip area.
fn reveal_picker_element(rt: &mut Runtime<State>, role: &str, name: &str, viewport: (f32, f32)) {
    for _ in 0..160 {
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        let element = rt
            .find_by_role(role, name)
            .unwrap_or_else(|err| panic!("theme selector {role} {name:?}: {err}"));
        let element_bottom = element.rect[1] + element.rect[3];
        let selector_bottom = selector.rect[1] + selector.rect[3];
        let safe_top = selector.rect[1] + 64.0;
        let safe_bottom = selector_bottom - 14.0;
        if element.rect[1] >= safe_top
            && element_bottom <= safe_bottom
            && element.rect[1] >= 0.0
            && element_bottom <= viewport.1 + 0.5
        {
            return;
        }
        let x = selector.rect[0] + selector.rect[2] / 2.0;
        let center = selector.rect[1] + selector.rect[3] / 2.0;
        let element_center = element.rect[1] + element.rect[3] / 2.0;
        if element_center > center {
            drag_picker(rt, x, center + 100.0, center - 100.0);
        } else {
            drag_picker(rt, x, center - 100.0, center + 100.0);
        }
    }
    let selector = rt.find_by_role("dialog", strings::THEME).expect("selector");
    let element = rt
        .find_by_role(role, name)
        .unwrap_or_else(|_| panic!("theme selector element vanished"));
    panic!(
        "theme selector {role} {name:?} not reachable by scrolling: element={:?} selector={:?} viewport={viewport:?}",
        element.rect, selector.rect
    );
}

/// Scrolls the open theme selector until the named card is inside its visible clip area.
fn reveal_picker_card(rt: &mut Runtime<State>, name: &str, viewport: (f32, f32)) {
    reveal_picker_element(rt, "radio", name, viewport);
}

fn opaque_color(value: rune::Color) -> rune::Color {
    color(&value.hex()[..7])
}

fn is_hex6(raw: &str) -> bool {
    raw.len() == 7 && raw.starts_with('#') && raw[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn has_ancestor_fill(elements: &[ElementInfo], index: usize, fill: rune::Color) -> bool {
    let mut current = elements[index].parent;
    while let Some(parent) = current {
        if elements[parent].fill == fill {
            return true;
        }
        current = elements[parent].parent;
    }
    false
}

fn text_with_ancestor_fill(elements: &[ElementInfo], text: &str, fill: rune::Color) -> bool {
    elements.iter().enumerate().any(|(index, element)| {
        !element.exiting
            && element.text.as_deref() == Some(text)
            && has_ancestor_fill(elements, index, fill)
    })
}

fn sample_token(tokens: &[(&str, rune::Color)], elements: &[ElementInfo]) -> bool {
    tokens.iter().all(|(text, expected)| {
        let element = text_exact(elements, text);
        element.text_color == Some(*expected)
    })
}

fn syntax_sample_tokens(syntax: &ThemeSyntaxPalette) -> Vec<(&'static str, rune::Color)> {
    vec![
        (
            strings::THEME_SAMPLE_CODE_KEYWORD,
            opaque_color(syntax.keyword),
        ),
        (
            strings::THEME_SAMPLE_CODE_STRING,
            opaque_color(syntax.string),
        ),
        (
            strings::THEME_SAMPLE_CODE_NUMBER,
            opaque_color(syntax.number),
        ),
        (
            strings::THEME_SAMPLE_CODE_COMMENT,
            opaque_color(syntax.comment),
        ),
        (strings::THEME_SAMPLE_CODE_TYPE, opaque_color(syntax.type_)),
        (
            strings::THEME_SAMPLE_CODE_FUNCTION,
            opaque_color(syntax.function),
        ),
        (
            strings::THEME_SAMPLE_CODE_PROPERTY,
            opaque_color(syntax.property),
        ),
        (
            strings::THEME_SAMPLE_CODE_PUNCTUATION,
            opaque_color(syntax.punctuation),
        ),
        (
            strings::THEME_SAMPLE_CODE_INSERTED,
            opaque_color(syntax.inserted),
        ),
        (
            strings::THEME_SAMPLE_CODE_DELETED,
            opaque_color(syntax.deleted),
        ),
        (
            strings::THEME_SAMPLE_CODE_PARAMETER,
            opaque_color(syntax.parameter),
        ),
        (
            strings::THEME_SAMPLE_CODE_HEADING,
            opaque_color(syntax.heading),
        ),
        (strings::THEME_SAMPLE_CODE_LINK, opaque_color(syntax.link)),
        (
            strings::THEME_SAMPLE_CODE_OPERATOR,
            opaque_color(syntax.operator),
        ),
        (strings::THEME_SAMPLE_CODE_REGEX, opaque_color(syntax.regex)),
        (
            strings::THEME_SAMPLE_CODE_ATTRIBUTE,
            opaque_color(syntax.attribute),
        ),
        (
            strings::THEME_SAMPLE_CODE_VARIABLE,
            opaque_color(syntax.variable),
        ),
    ]
}

fn assert_sample_card_colors(
    rt: &Runtime<State>,
    palette: &StudyPalette,
    syntax: &ThemeSyntaxPalette,
    what: &str,
) {
    let card = rt
        .find_by_role("region", strings::THEME_EDITOR_PREVIEW_LABEL)
        .unwrap_or_else(|err| panic!("{what}: sample card region: {err}"));
    let paper = opaque_color(palette.paper);
    let ink = opaque_color(palette.ink);
    let muted = opaque_color(palette.muted);
    let border = opaque_color(palette.border);
    let canvas = opaque_color(palette.canvas);
    let accent = opaque_color(palette.accent);
    let accent_surface = opaque_color(palette.accent_surface);
    let on_accent = opaque_color(palette.on_accent);
    let code_bg = opaque_color(palette.code_bg);
    let code_ink = opaque_color(palette.code_ink);
    let code_muted = opaque_color(palette.code_muted);
    let code_highlight = opaque_color(palette.code_highlight);
    let diff_removed = opaque_color(palette.diff_removed);
    assert_eq!(card.fill, paper, "{what}: card paper");
    assert_eq!(card.border_color, Some(border), "{what}: card border");
    let elements = rt.elements();
    let card_index = elements
        .iter()
        .position(|element| element.path == card.path)
        .expect("sample card index");
    assert!(
        has_ancestor_fill(&elements, card_index, canvas),
        "{what}: preview canvas surrounds sample card"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_HEADING).text_color,
        Some(ink),
        "{what}: heading ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_BODY).text_color,
        Some(ink),
        "{what}: body ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_MUTED).text_color,
        Some(muted),
        "{what}: muted ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_LINK).text_color,
        Some(accent),
        "{what}: link accent"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_ACCENT_BUTTON).text_color,
        Some(on_accent),
        "{what}: accent button ink"
    );
    assert!(
        text_with_ancestor_fill(&elements, strings::THEME_SAMPLE_ACCENT_BUTTON, accent),
        "{what}: accent button surface"
    );
    assert!(
        text_with_ancestor_fill(&elements, strings::THEME_SAMPLE_BADGE, accent_surface),
        "{what}: accent surface badge"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_LIST_1).text_color,
        Some(ink),
        "{what}: list ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_LIST_2).text_color,
        Some(ink),
        "{what}: list second ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_CODE_HEADER).text_color,
        Some(code_ink),
        "{what}: code header ink"
    );
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_CODE_MUTED).text_color,
        Some(code_muted),
        "{what}: code muted ink"
    );
    assert!(
        text_with_ancestor_fill(&elements, strings::THEME_SAMPLE_CODE_HEADER, code_bg),
        "{what}: code block background"
    );
    assert!(
        text_with_ancestor_fill(
            &elements,
            strings::THEME_SAMPLE_CODE_KEYWORD,
            code_highlight
        ),
        "{what}: highlighted code row"
    );
    assert!(
        text_with_ancestor_fill(&elements, strings::THEME_SAMPLE_DIFF, diff_removed),
        "{what}: diff removed row"
    );
    assert!(
        sample_token(&syntax_sample_tokens(syntax), &elements),
        "{what}: every syntax token is reflected in the sample code block"
    );
}

#[test]
fn blank_editor_has_all_fields_live_sample_reset_and_saves_a_custom_theme() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    // Selector actions are discoverable; built-in cards expose no edit/delete affordance.
    let copy = rt
        .find_by_role("button", strings::THEME_COPY_CURRENT)
        .expect("copy current action");
    assert!(copy.focusable);
    assert_eq!(copy.help.as_deref(), Some(strings::THEME_COPY_CURRENT_HELP));
    let new_blank = rt
        .find_by_role("button", strings::THEME_NEW_BLANK)
        .expect("new blank action");
    assert!(new_blank.focusable);
    assert_eq!(
        new_blank.help.as_deref(),
        Some(strings::THEME_NEW_BLANK_HELP)
    );
    for preset in [
        ThemePreset::study(ThemeCategory::Light),
        ThemePreset::study(ThemeCategory::Dark),
    ] {
        assert!(
            rt.find_by_role("button", &strings::theme_edit_label(&preset.name))
                .is_err(),
            "built-in {} has no edit affordance",
            preset.name
        );
        assert!(
            rt.find_by_role("button", &strings::theme_delete_label(&preset.name))
                .is_err(),
            "built-in {} has no delete affordance",
            preset.name
        );
    }

    open_new_blank_editor(&mut rt);
    let editor = rt
        .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
        .expect("editor dialog");
    assert_eq!(
        editor.accessible_name.as_deref(),
        Some(strings::THEME_EDITOR_TITLE)
    );
    let heading = rt
        .find_by_role_in(&editor.path, "heading", strings::THEME_EDITOR_TITLE)
        .expect("editor heading");
    assert_eq!(heading.level, Some(2));

    assert_eq!(
        input_text(&rt, strings::NAME_LABEL),
        strings::THEME_DEFAULT_NAME
    );
    let light_label = strings::theme_category_label(strings::THEME_GROUP_LIGHT);
    let dark_label = strings::theme_category_label(strings::THEME_GROUP_DARK);
    let light_radio = rt
        .find_by_role("radio", &light_label)
        .expect("blank category light radio");
    assert!(light_radio.focusable);
    let dark_radio = rt
        .find_by_role("radio", &dark_label)
        .expect("blank category dark radio");
    assert!(dark_radio.focusable);
    assert_checked(&rt, &light_label, true);
    assert_checked(&rt, &dark_label, false);

    let mut initial_palette = Vec::new();
    for label in strings::THEME_COLOR_LABELS {
        let field = rt
            .find_by_role("textbox", label)
            .unwrap_or_else(|err| panic!("missing palette field {label:?}: {err}"));
        assert!(field.focusable, "palette field {label:?} focusable");
        let value = input_text(&rt, label);
        assert!(
            is_hex6(&value),
            "palette field {label:?} starts opaque: {value:?}"
        );
        initial_palette.push(value);
    }
    let mut initial_syntax = Vec::new();
    for label in strings::THEME_SYNTAX_LABELS {
        let field = rt
            .find_by_role("textbox", label)
            .unwrap_or_else(|err| panic!("missing syntax field {label:?}: {err}"));
        assert!(field.focusable, "syntax field {label:?} focusable");
        let value = input_text(&rt, label);
        assert!(
            is_hex6(&value),
            "syntax field {label:?} starts opaque: {value:?}"
        );
        initial_syntax.push(value);
    }

    let light_preset = ThemePreset::study(ThemeCategory::Light);
    let elements = rt.elements();
    for text in [
        strings::THEME_SAMPLE_HEADING,
        strings::THEME_SAMPLE_BODY,
        strings::THEME_SAMPLE_MUTED,
        strings::THEME_SAMPLE_ACCENT_BUTTON,
        strings::THEME_SAMPLE_LINK,
        strings::THEME_SAMPLE_LIST_1,
        strings::THEME_SAMPLE_LIST_2,
        strings::THEME_SAMPLE_CODE_HEADER,
        strings::THEME_SAMPLE_DIFF,
    ] {
        assert!(has_text(&elements, text), "sample card shows {text:?}");
    }
    assert_sample_card_colors(
        &rt,
        &light_preset.palette,
        &light_preset.syntax,
        "blank default",
    );
    let status_ok = rt
        .find_by_role("status", strings::THEME_CONTRAST_OK)
        .expect("healthy contrast status");
    assert!(!status_ok.focusable);
    assert!(
        rt.find_by_role("alert", strings::THEME_CONTRAST_TEXT_WARNING)
            .is_err()
    );
    assert!(
        rt.find_by_role("alert", strings::THEME_CONTRAST_BORDER_WARNING)
            .is_err()
    );

    // Live preview updates as semantic and syntax colours are typed.
    let edited_canvas = "#123456";
    let edited_ink = "#654321";
    let edited_keyword = "#abcdef";
    replace_text_input(&mut rt, strings::THEME_COLOR_CANVAS, edited_canvas);
    advance(&mut rt, 0.1);
    let card = rt
        .find_by_role("region", strings::THEME_EDITOR_PREVIEW_LABEL)
        .expect("sample card");
    let elements = rt.elements();
    let card_index = elements
        .iter()
        .position(|element| element.path == card.path)
        .expect("card index");
    assert!(
        has_ancestor_fill(&elements, card_index, color(edited_canvas)),
        "preview canvas follows the edited colour live"
    );
    replace_text_input(&mut rt, strings::THEME_COLOR_INK, edited_ink);
    advance(&mut rt, 0.1);
    let elements = rt.elements();
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_HEADING).text_color,
        Some(color(edited_ink)),
        "heading follows edited ink live"
    );
    replace_text_input(&mut rt, strings::THEME_SYNTAX_KEYWORD, edited_keyword);
    advance(&mut rt, 0.1);
    let elements = rt.elements();
    assert_eq!(
        text_exact(&elements, strings::THEME_SAMPLE_CODE_KEYWORD).text_color,
        Some(color(edited_keyword)),
        "syntax token follows edited syntax colour live"
    );

    // Restore defaults returns every field to the base palette/syntax.
    tap_button(&mut rt, strings::THEME_EDITOR_RESET);
    for (label, expected) in strings::THEME_COLOR_LABELS
        .into_iter()
        .zip(initial_palette.iter())
    {
        assert_eq!(&input_text(&rt, label), expected, "reset palette {label}");
    }
    for (label, expected) in strings::THEME_SYNTAX_LABELS
        .into_iter()
        .zip(initial_syntax.iter())
    {
        assert_eq!(&input_text(&rt, label), expected, "reset syntax {label}");
    }
    assert_sample_card_colors(
        &rt,
        &light_preset.palette,
        &light_preset.syntax,
        "after reset",
    );

    // Edit semantic and syntax fields, save, and confirm the collection persisted as real JSON.
    let edited_paper = "#f0f1f2";
    replace_text_input(&mut rt, strings::THEME_COLOR_CANVAS, edited_canvas);
    replace_text_input(&mut rt, strings::THEME_COLOR_PAPER, edited_paper);
    replace_text_input(&mut rt, strings::THEME_SYNTAX_KEYWORD, edited_keyword);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "save closes the editor back to the selector"
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let new_blank = rt
        .find_by_role("button", strings::THEME_NEW_BLANK)
        .expect("new blank action after save");
    assert!(
        new_blank.focused,
        "closing the editor returns focus to its opener"
    );
    let raw = store
        .get(KEY_CUSTOM_THEMES)
        .expect("custom theme collection written to store");
    let saved = custom_themes_from_json(&raw).expect("stored custom collection is valid");
    assert_eq!(saved.len(), 1);
    let theme = &saved[0];
    assert_eq!(theme.name, strings::THEME_DEFAULT_NAME);
    assert_eq!(theme.category, ThemeCategory::Light);
    assert_eq!(theme.palette.canvas, color(edited_canvas));
    assert_eq!(theme.palette.paper, color(edited_paper));
    assert_eq!(theme.syntax.keyword, color(edited_keyword));
    assert_ne!(theme.id, STUDY_LIGHT_ID);
    assert_ne!(theme.id, STUDY_DARK_ID);
    assert_eq!(
        store.get(KEY_THEME_LIGHT),
        None,
        "save does not steal the slot"
    );

    reveal_picker_card(&mut rt, &theme.name, WINDOW);
    tap_role(&mut rt, "radio", &theme.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    let settings = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings after applying custom theme");
    assert_eq!(settings.fill, theme.palette.paper);
    let elements = rt.elements();
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "group"
                && element.fill == theme.palette.canvas
                && near(element.rect[0], 0.0)
                && near(element.rect[1], 0.0)
                && near(element.rect[2], WINDOW.0)
                && near(element.rect[3], WINDOW.1)
        }),
        "applying the custom card repaints the canvas"
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(theme.id.as_str())
    );
}

#[test]
fn invalid_name_and_colour_fields_show_inline_errors_without_partial_saves() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);

    // Empty name.
    clear_text_input(&mut rt, strings::NAME_LABEL);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_EMPTY).is_ok(),
        "empty name shows an inline alert"
    );
    assert_no_custom_theme_saved(&store, "empty name");

    // Leading/trailing whitespace is rejected because persisted names must be trimmed.
    replace_text_input(&mut rt, strings::NAME_LABEL, " 晨光");
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_UNTRIMMED)
            .is_ok(),
        "untrimmed name shows an inline alert"
    );
    assert_no_custom_theme_saved(&store, "untrimmed name");

    // Over 64 Unicode scalar values.
    let long_name = "主".repeat(65);
    replace_text_input(&mut rt, strings::NAME_LABEL, &long_name);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_TOO_LONG)
            .is_ok(),
        "overlong name shows an inline alert"
    );
    assert_no_custom_theme_saved(&store, "overlong name");

    // Valid name but required and opaque-hex colour validation for palette and syntax fields.
    replace_text_input(&mut rt, strings::NAME_LABEL, "晨光");
    clear_text_input(&mut rt, strings::THEME_COLOR_CANVAS);
    tap_button(&mut rt, strings::SAVE);
    let required = strings::theme_color_required(strings::THEME_COLOR_CANVAS);
    assert!(
        rt.find_by_role("alert", &required).is_ok(),
        "empty palette colour shows a required inline alert"
    );
    assert_no_custom_theme_saved(&store, "empty palette colour");

    replace_text_input(&mut rt, strings::THEME_COLOR_CANVAS, "#123456");
    replace_text_input(&mut rt, strings::THEME_SYNTAX_KEYWORD, "#12345678");
    tap_button(&mut rt, strings::SAVE);
    let invalid_syntax = strings::theme_color_invalid(strings::THEME_SYNTAX_KEYWORD);
    assert!(
        rt.find_by_role("alert", &invalid_syntax).is_ok(),
        "8-digit hex in syntax colour shows an invalid inline alert"
    );
    assert_no_custom_theme_saved(&store, "alpha syntax colour");

    replace_text_input(&mut rt, strings::THEME_SYNTAX_KEYWORD, "abcdef");
    replace_text_input(&mut rt, strings::THEME_COLOR_INK, "#abc");
    tap_button(&mut rt, strings::SAVE);
    let invalid_palette = strings::theme_color_invalid(strings::THEME_COLOR_INK);
    assert!(
        rt.find_by_role("alert", &invalid_palette).is_ok(),
        "short hex in palette colour shows an invalid inline alert"
    );
    assert_no_custom_theme_saved(&store, "short palette colour");

    // Fixing fields clears their inline errors and allows one complete save.
    replace_text_input(&mut rt, strings::THEME_COLOR_INK, "#102030");
    replace_text_input(&mut rt, strings::THEME_SYNTAX_KEYWORD, "#405060");
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("alert", &invalid_palette).is_err());
    assert!(rt.find_by_role("alert", &invalid_syntax).is_err());
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    let raw = store
        .get(KEY_CUSTOM_THEMES)
        .expect("valid theme saved after fixing errors");
    let saved = custom_themes_from_json(&raw).expect("valid stored collection");
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "晨光");
    assert_eq!(saved[0].palette.canvas, color("#123456"));
    assert_eq!(saved[0].palette.ink, color("#102030"));
    assert_eq!(saved[0].syntax.keyword, color("#405060"));
}

#[test]
fn duplicate_names_are_rejected_per_category_using_unicode_fold() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);

    replace_text_input(&mut rt, strings::NAME_LABEL, &aurora.name);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_DUPLICATE)
            .is_ok(),
        "duplicate same-category custom name is rejected"
    );
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(&[aurora.clone(), midnight.clone()]).as_str()),
        "duplicate name never overwrites or partially updates the collection"
    );

    // Built-in names are reserved in their category too.
    replace_text_input(&mut rt, strings::NAME_LABEL, strings::THEME_STUDY_LIGHT);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_DUPLICATE)
            .is_ok(),
        "built-in same-category name is rejected"
    );
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(&[aurora, midnight.clone()]).as_str())
    );

    // Unicode case folding: a seeded ASCII name blocks a different-case variant.
    let ascii = custom_theme(
        "custom:aurora-ascii",
        "Aurora",
        ThemeCategory::Light,
        "#eef2fa",
        "#fafcff",
        "#18213a",
        "#1d4ed8",
    );
    let ascii_store = seeded_themes(&[ascii.clone(), midnight.clone()]);
    let mut rt = launch_with_store(&root, ascii_store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);
    replace_text_input(&mut rt, strings::NAME_LABEL, "AURORA");
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_DUPLICATE)
            .is_ok(),
        "case-folded duplicate name is rejected"
    );
    assert_eq!(
        ascii_store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(&[ascii.clone(), midnight.clone()]).as_str())
    );

    // The same name is allowed in the other category (category-scoped uniqueness).
    let other_store = seeded_themes(&[ascii.clone(), midnight.clone()]);
    let mut rt = launch_with_store(&root, other_store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);
    replace_text_input(&mut rt, strings::NAME_LABEL, &midnight.name);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "same name in another category is accepted"
    );
    let raw = other_store
        .get(KEY_CUSTOM_THEMES)
        .expect("saved light theme with dark theme's name");
    let saved = custom_themes_from_json(&raw).expect("stored collection valid");
    assert_eq!(saved.len(), 3);
    assert_eq!(
        saved
            .iter()
            .filter(|theme| theme.name == midnight.name)
            .count(),
        2
    );
}

#[test]
fn live_contrast_warnings_are_non_blocking_and_blank_category_updates_palette() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);

    let paper = input_text(&rt, strings::THEME_COLOR_PAPER);
    assert!(
        rt.find_by_role("status", strings::THEME_CONTRAST_OK)
            .is_ok()
    );
    replace_text_input(&mut rt, strings::THEME_COLOR_INK, &paper);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("alert", strings::THEME_CONTRAST_TEXT_WARNING)
            .is_ok(),
        "low-contrast text shows a live warning"
    );
    assert!(
        rt.find_by_role("alert", strings::THEME_CONTRAST_BORDER_WARNING)
            .is_err()
    );
    replace_text_input(&mut rt, strings::THEME_COLOR_BORDER, &paper);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("alert", strings::THEME_CONTRAST_BORDER_WARNING)
            .is_ok(),
        "low-contrast border shows a live warning"
    );
    assert!(
        rt.find_by_role("status", strings::THEME_CONTRAST_OK)
            .is_err()
    );
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "warnings still allow saving"
    );
    assert!(store.get(KEY_CUSTOM_THEMES).is_some());
    assert!(has_role_name(&rt, "radio", strings::THEME_DEFAULT_NAME));

    // Blank category selection switches the base palette and persists the category.
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    open_new_blank_editor(&mut rt);
    let typed_name = "未命名主题 用户命名";
    replace_text_input(&mut rt, strings::NAME_LABEL, typed_name);
    advance(&mut rt, 0.1);
    let dark_label = strings::theme_category_label(strings::THEME_GROUP_DARK);
    let light_label = strings::theme_category_label(strings::THEME_GROUP_LIGHT);
    tap_role(&mut rt, "radio", &dark_label);
    pump(&mut rt);
    assert_eq!(
        input_text(&rt, strings::NAME_LABEL),
        typed_name,
        "explicitly typed default-prefixed name survives a blank category switch"
    );
    assert_checked(&rt, &dark_label, true);
    assert_checked(&rt, &light_label, false);
    assert_sample_card_colors(
        &rt,
        &StudyPalette::dark(),
        &ThemePreset::study(ThemeCategory::Dark).syntax,
        "blank switched to dark",
    );
    tap_button(&mut rt, strings::SAVE);
    let raw = store.get(KEY_CUSTOM_THEMES).expect("dark blank saved");
    let saved = custom_themes_from_json(&raw).expect("valid collection");
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].category, ThemeCategory::Dark);
    assert_eq!(saved[0].name, typed_name);
    assert_eq!(saved[0].palette, StudyPalette::dark());
    let selector = rt.find_by_role("dialog", strings::THEME).expect("selector");
    let dark_heading = rt
        .find_by_role_in(&selector.path, "heading", strings::THEME_GROUP_DARK)
        .expect("dark group heading");
    let card = rt
        .find_by_role("radio", &saved[0].name)
        .expect("saved dark custom card");
    assert!(
        card.rect[1] >= dark_heading.rect[1] - 0.5,
        "new dark custom card appears in the dark group"
    );
}

#[test]
fn edit_renames_and_updates_custom_theme_while_preserving_id_and_slot() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let store = seeded_themes(&[aurora.clone(), midnight.clone()]);
    let initial_raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    store.set(KEY_THEME_LIGHT, &aurora.id).unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    let edit_label = strings::theme_edit_label(&aurora.name);
    reveal_picker_element(&mut rt, "button", &edit_label, WINDOW);
    tap_button(&mut rt, &edit_label);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok()
    );
    assert_eq!(input_text(&rt, strings::NAME_LABEL), aurora.name);
    assert!(has_text(
        &rt.elements(),
        &strings::theme_category_label(strings::THEME_GROUP_LIGHT)
    ));
    assert!(
        rt.find_by_role(
            "radio",
            &strings::theme_category_label(strings::THEME_GROUP_DARK)
        )
        .is_err(),
        "existing custom theme category is fixed"
    );
    assert_sample_card_colors(&rt, &aurora.palette, &aurora.syntax, "edit existing custom");
    let original_ink = input_text(&rt, strings::THEME_COLOR_INK);
    replace_text_input(&mut rt, strings::THEME_COLOR_INK, "#010203");
    advance(&mut rt, 0.1);
    assert_ne!(input_text(&rt, strings::THEME_COLOR_INK), original_ink);
    tap_button(&mut rt, strings::THEME_EDITOR_RESET);
    advance(&mut rt, 0.1);
    assert_eq!(
        input_text(&rt, strings::THEME_COLOR_INK),
        original_ink,
        "reset restores the opened base palette in edit mode"
    );
    assert_sample_card_colors(&rt, &aurora.palette, &aurora.syntax, "edit reset to base");

    // Cancelling leaves the saved theme and slot untouched and returns focus to the edit button.
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let edit_button = rt.find_by_role("button", &edit_label).expect("edit button");
    assert!(edit_button.focused, "Esc returns focus to edit affordance");
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(initial_raw.as_str())
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );

    // Re-opening and saving with the same name must not conflict with itself; rename + recolour.
    reveal_picker_element(&mut rt, "button", &edit_label, WINDOW);
    tap_button(&mut rt, &edit_label);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "saving an unchanged name is allowed"
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());

    let edit_label = strings::theme_edit_label(&aurora.name);
    reveal_picker_element(&mut rt, "button", &edit_label, WINDOW);
    tap_button(&mut rt, &edit_label);
    let renamed = "极光·改";
    let new_accent = "#0f766e";
    replace_text_input(&mut rt, strings::NAME_LABEL, renamed);
    replace_text_input(&mut rt, strings::THEME_COLOR_ACCENT, new_accent);
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let renamed_edit = rt
        .find_by_role("button", &strings::theme_edit_label(renamed))
        .expect("rename keeps the edit affordance keyed by stable id");
    assert!(
        renamed_edit.focused,
        "saving edit returns focus to the opener affordance"
    );
    let raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    let saved = custom_themes_from_json(&raw).expect("valid collection");
    assert_eq!(saved.len(), 2);
    let edited = saved
        .iter()
        .find(|theme| theme.id == aurora.id)
        .expect("edited theme keeps stable id");
    assert_eq!(edited.name, renamed);
    assert_eq!(edited.category, ThemeCategory::Light);
    assert_eq!(edited.palette.accent, color(new_accent));
    let untouched = saved
        .iter()
        .find(|theme| theme.id == midnight.id)
        .expect("other custom theme survives");
    assert_eq!(untouched.name, midnight.name);
    assert_eq!(untouched.category, midnight.category);
    assert_eq!(untouched.palette, midnight.palette);
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );
    assert!(rt.find_by_role("radio", renamed).is_ok());
    assert!(rt.find_by_role("radio", &aurora.name).is_err());
    assert_checked(&rt, renamed, true);
}

#[test]
fn edit_rejects_duplicate_same_category_name_without_overwriting() {
    let root = fixture();
    let aurora = aurora_light();
    let second = custom_theme(
        "custom:mist",
        "晨雾",
        ThemeCategory::Light,
        "#eef2fa",
        "#fafcff",
        "#18213a",
        "#1d4ed8",
    );
    let store = seeded_themes(&[aurora.clone(), second.clone()]);
    let initial_raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    let edit_label = strings::theme_edit_label(&aurora.name);
    reveal_picker_element(&mut rt, "button", &edit_label, WINDOW);
    tap_button(&mut rt, &edit_label);
    replace_text_input(&mut rt, strings::NAME_LABEL, &second.name);
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("alert", strings::THEME_NAME_DUPLICATE)
            .is_ok()
    );
    assert_eq!(
        store.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(initial_raw.as_str())
    );
    assert_eq!(aurora.id, "custom:aurora");
    assert_eq!(second.id, "custom:mist");
}

#[test]
fn delete_confirms_cancels_with_focus_and_falls_back_selected_slots() {
    let root = fixture();
    let aurora = aurora_light();
    let midnight = midnight_dark();
    let unselected = custom_theme(
        "custom:mist",
        "晨雾",
        ThemeCategory::Light,
        "#eef2fa",
        "#fafcff",
        "#18213a",
        "#1d4ed8",
    );
    let store = seeded_themes(&[aurora.clone(), midnight.clone(), unselected.clone()]);
    store.set(KEY_THEME_LIGHT, &aurora.id).unwrap();
    store.set(KEY_THEME_DARK, &midnight.id).unwrap();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    // Cancel confirmation with Escape: focus returns to the delete affordance, nothing removed.
    let delete_aurora = strings::theme_delete_label(&aurora.name);
    reveal_picker_element(&mut rt, "button", &delete_aurora, WINDOW);
    tap_button(&mut rt, &delete_aurora);
    assert!(
        rt.find_by_role("dialog", strings::THEME_DELETE_TITLE)
            .is_ok()
    );
    assert!(has_text(
        &rt.elements(),
        &strings::theme_delete_body(&aurora.name)
    ));
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME_DELETE_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let delete_button = rt
        .find_by_role("button", &delete_aurora)
        .expect("delete button after cancel");
    assert!(
        delete_button.focused,
        "Esc returns focus to delete affordance"
    );
    assert_eq!(
        custom_themes_from_json(&store.get(KEY_CUSTOM_THEMES).unwrap())
            .unwrap()
            .len(),
        3
    );

    // Deleting a non-selected custom theme leaves both slots pointing at their current presets.
    let delete_unselected = strings::theme_delete_label(&unselected.name);
    reveal_picker_element(&mut rt, "button", &delete_unselected, WINDOW);
    tap_button(&mut rt, &delete_unselected);
    let confirm = rt
        .find_by_role("dialog", strings::THEME_DELETE_TITLE)
        .expect("delete confirmation");
    let confirm_button = rt
        .find_by_role_in(&confirm.path, "button", strings::THEME_DELETE_CONFIRM)
        .expect("confirm delete button");
    rt.click(&confirm_button.path);
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME_DELETE_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let copy_focus = rt
        .find_by_role("button", strings::THEME_COPY_CURRENT)
        .expect("copy current action");
    assert!(
        copy_focus.focused,
        "confirmed deletion focuses the stable copy action after the card is removed"
    );
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora.id.as_str())
    );
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );
    let remaining = custom_themes_from_json(&store.get(KEY_CUSTOM_THEMES).unwrap()).unwrap();
    assert_eq!(remaining.len(), 2);
    assert!(remaining.iter().all(|theme| theme.id != unselected.id));
    assert!(rt.find_by_role("radio", &unselected.name).is_err());

    // Deleting the selected active light custom theme falls back to 书房浅色 immediately.
    let delete_aurora = strings::theme_delete_label(&aurora.name);
    reveal_picker_element(&mut rt, "button", &delete_aurora, WINDOW);
    tap_button(&mut rt, &delete_aurora);
    let confirm = rt
        .find_by_role("dialog", strings::THEME_DELETE_TITLE)
        .expect("delete confirmation");
    let confirm_button = rt
        .find_by_role_in(&confirm.path, "button", strings::THEME_DELETE_CONFIRM)
        .expect("confirm delete button");
    rt.click(&confirm_button.path);
    pump(&mut rt);
    assert_eq!(store.get(KEY_THEME_LIGHT).as_deref(), Some(STUDY_LIGHT_ID));
    assert_eq!(
        store.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str())
    );
    let selector = rt.find_by_role("dialog", strings::THEME).expect("selector");
    assert_eq!(selector.fill, StudyPalette::light().paper);
    assert!(rt.find_by_role("radio", &aurora.name).is_err());

    // Deleting the still-selected (but currently inactive) dark theme falls back dark to 书房深色.
    let delete_midnight = strings::theme_delete_label(&midnight.name);
    reveal_picker_element(&mut rt, "button", &delete_midnight, WINDOW);
    tap_button(&mut rt, &delete_midnight);
    let confirm = rt
        .find_by_role("dialog", strings::THEME_DELETE_TITLE)
        .expect("delete confirmation");
    let confirm_button = rt
        .find_by_role_in(&confirm.path, "button", strings::THEME_DELETE_CONFIRM)
        .expect("confirm delete button");
    rt.click(&confirm_button.path);
    pump(&mut rt);
    assert_eq!(store.get(KEY_THEME_LIGHT).as_deref(), Some(STUDY_LIGHT_ID));
    assert_eq!(store.get(KEY_THEME_DARK).as_deref(), Some(STUDY_DARK_ID));
    let raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    assert!(custom_themes_from_json(&raw).unwrap().is_empty());
    assert!(rt.find_by_role("radio", &midnight.name).is_err());
}

#[test]
fn custom_theme_persists_across_restart_and_write_failure_keeps_memory_with_notice() {
    let root = fixture();
    let store = MemorySettings::new();
    {
        let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
        open_settings(&mut rt);
        open_picker(&mut rt);
        open_new_blank_editor(&mut rt);
        replace_text_input(&mut rt, strings::NAME_LABEL, "持久主题");
        replace_text_input(&mut rt, strings::THEME_COLOR_CANVAS, "#cfe3ff");
        replace_text_input(&mut rt, strings::THEME_COLOR_PAPER, "#f2f8ff");
        advance(&mut rt, 0.1);
        tap_button(&mut rt, strings::SAVE);
        assert!(
            rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
                .is_err()
        );
        let raw = store.get(KEY_CUSTOM_THEMES).unwrap();
        let saved = custom_themes_from_json(&raw).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "持久主题");
    }
    let raw = store.get(KEY_CUSTOM_THEMES).unwrap();
    let saved = custom_themes_from_json(&raw).unwrap();

    // Restart reloads the custom collection and can apply it into the persisted slot.
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    assert!(rt.find_by_role("radio", "持久主题").is_ok());
    reveal_picker_card(&mut rt, "持久主题", WINDOW);
    tap_role(&mut rt, "radio", "持久主题");
    pump(&mut rt);
    assert_eq!(
        store.get(KEY_THEME_LIGHT).as_deref(),
        Some(saved[0].id.as_str())
    );
    let second_rt = launch_with_store(&root, store.clone(), false, WINDOW);
    let elements = second_rt.elements();
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "group"
                && element.fill == saved[0].palette.canvas
                && near(element.rect[0], 0.0)
                && near(element.rect[1], 0.0)
                && near(element.rect[2], WINDOW.0)
                && near(element.rect[3], WINDOW.1)
        }),
        "restart applies the persisted custom slot palette"
    );
    drop(second_rt);

    // Save failure: in-memory collection and slot remain usable with a non-blocking notice.
    let backing = MemorySettings::new();
    let mut failing = launch_with_store(
        &root,
        FailingWrites {
            backing: backing.clone(),
        },
        false,
        WINDOW,
    );
    open_settings(&mut failing);
    open_picker(&mut failing);
    open_new_blank_editor(&mut failing);
    replace_text_input(&mut failing, strings::NAME_LABEL, "内存主题");
    replace_text_input(&mut failing, strings::THEME_COLOR_CANVAS, "#dbe7ff");
    replace_text_input(&mut failing, strings::THEME_COLOR_PAPER, "#f7faff");
    advance(&mut failing, 0.1);
    tap_button(&mut failing, strings::SAVE);
    assert!(
        failing
            .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err(),
        "failed store write still closes editor after in-memory save"
    );
    assert!(
        failing
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_ok(),
        "failed write reports a non-blocking alert"
    );
    assert!(failing.find_by_role("radio", "内存主题").is_ok());
    assert_eq!(backing.get(KEY_CUSTOM_THEMES), None);
    assert_eq!(backing.get(KEY_THEME_LIGHT), None);
    reveal_picker_card(&mut failing, "内存主题", WINDOW);
    tap_role(&mut failing, "radio", "内存主题");
    pump(&mut failing);
    assert!(failing.find_by_role("dialog", strings::THEME).is_err());
    assert!(failing.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_eq!(backing.get(KEY_THEME_LIGHT), None);
    assert!(
        failing
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_ok(),
        "slot write failure notice remains visible in settings after selector closes"
    );
    let settings_dialog = failing
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings open after slot failure");
    let close_settings = failing
        .find_by_role_in(&settings_dialog.path, "button", strings::CLOSE)
        .expect("settings close button");
    failing.click(&close_settings.path);
    pump(&mut failing);
    assert!(
        failing
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_err(),
        "closing settings clears the theme write notice"
    );
    open_settings(&mut failing);
    assert!(
        failing
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_err(),
        "cleared theme notice does not reappear on reopening settings"
    );
    let paper = color("#f7faff");
    let canvas = color("#dbe7ff");
    let elements = failing.elements();
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "group"
                && element.fill == canvas
                && near(element.rect[2], WINDOW.0)
                && near(element.rect[3], WINDOW.1)
        }),
        "in-memory custom theme palette still repaints the app"
    );
    let settings = failing
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings open");
    assert_eq!(settings.fill, paper);

    // Delete failure: in-memory removal + slot fallback still happen with a notice.
    let seeded = seeded_themes(&[aurora_light()]);
    seeded.set(KEY_THEME_LIGHT, &aurora_light().id).unwrap();
    let mut failing_delete = launch_with_store(
        &root,
        FailingWrites {
            backing: seeded.clone(),
        },
        false,
        WINDOW,
    );
    open_settings(&mut failing_delete);
    open_picker(&mut failing_delete);
    let delete_label = strings::theme_delete_label(&aurora_light().name);
    reveal_picker_element(&mut failing_delete, "button", &delete_label, WINDOW);
    tap_button(&mut failing_delete, &delete_label);
    let confirm = failing_delete
        .find_by_role("dialog", strings::THEME_DELETE_TITLE)
        .expect("delete confirmation");
    let confirm_button = failing_delete
        .find_by_role_in(&confirm.path, "button", strings::THEME_DELETE_CONFIRM)
        .expect("confirm delete");
    failing_delete.click(&confirm_button.path);
    pump(&mut failing_delete);
    assert!(
        failing_delete
            .find_by_role("dialog", strings::THEME_DELETE_TITLE)
            .is_err()
    );
    assert!(
        failing_delete
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_ok()
    );
    assert!(
        failing_delete
            .find_by_role("radio", &aurora_light().name)
            .is_err()
    );
    let selector = failing_delete
        .find_by_role("dialog", strings::THEME)
        .expect("selector after failed delete");
    assert_eq!(selector.fill, StudyPalette::light().paper);
    assert_eq!(
        seeded.get(KEY_CUSTOM_THEMES).as_deref(),
        Some(custom_themes_to_json(&[aurora_light()]).as_str()),
        "failed delete leaves persisted collection untouched"
    );
    assert_eq!(
        seeded.get(KEY_THEME_LIGHT).as_deref(),
        Some(aurora_light().id.as_str())
    );
    let selector = failing_delete
        .find_by_role("dialog", strings::THEME)
        .expect("selector after delete failure");
    let close_selector = failing_delete
        .find_by_role_in(&selector.path, "button", strings::CLOSE)
        .expect("selector close button");
    failing_delete.click(&close_selector.path);
    pump(&mut failing_delete);
    assert!(
        failing_delete
            .find_by_role("dialog", strings::THEME)
            .is_err()
    );
    assert!(
        failing_delete
            .find_by_role("dialog", strings::SETTINGS)
            .is_ok()
    );
    assert!(
        failing_delete
            .find_by_role("alert", strings::THEME_WRITE_FAILED)
            .is_err(),
        "closing the selector clears its stale theme write notice"
    );

    // A screen change discards an open editor draft/delete state and its transient notice.
    let transition_store = MemorySettings::new();
    let mut transition = launch_with_store(&root, transition_store.clone(), false, WINDOW);
    open_settings(&mut transition);
    open_picker(&mut transition);
    open_new_blank_editor(&mut transition);
    replace_text_input(&mut transition, strings::NAME_LABEL, "残留草稿");
    advance(&mut transition, 0.1);
    assert!(transition.state.open_note("山间小记.md"));
    transition.update(|s, tx| s.back_to_library(tx));
    advance(&mut transition, 0.2);
    assert!(
        transition
            .find_by_role("dialog", strings::SETTINGS)
            .is_err()
    );
    open_settings(&mut transition);
    open_picker(&mut transition);
    open_new_blank_editor(&mut transition);
    assert_eq!(
        input_text(&transition, strings::NAME_LABEL),
        strings::THEME_DEFAULT_NAME,
        "screen transition clears any stale theme editor draft"
    );
    tap_button(&mut transition, strings::SAVE);
    let raw = transition_store
        .get(KEY_CUSTOM_THEMES)
        .expect("default-name theme saved");
    let transition_saved = custom_themes_from_json(&raw).expect("valid collection");
    assert_eq!(transition_saved[0].name, strings::THEME_DEFAULT_NAME);
}

#[test]
fn editor_fits_small_viewports_with_keyboard_scrolls_to_last_field_and_saves_by_keyboard() {
    for (viewport, keyboard) in [
        ((390.0, 844.0), 0.0),
        ((360.0, 640.0), 0.0),
        ((390.0, 844.0), 300.0),
        ((360.0, 640.0), 240.0),
    ] {
        let root = fixture();
        let store = MemorySettings::new();
        let mut rt = launch_with_store(&root, store.clone(), false, viewport);
        if keyboard > 0.0 {
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.1);
        }
        let visible = (viewport.0, viewport.1 - keyboard);
        open_settings(&mut rt);
        open_picker(&mut rt);
        open_new_blank_editor(&mut rt);

        let editor = rt
            .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .expect("editor dialog");
        assert_rect_inside_viewport(
            editor.rect,
            visible,
            &format!("theme editor {viewport:?} keyboard {keyboard}"),
        );
        let close = rt
            .find_by_role_in(&editor.path, "button", strings::CLOSE)
            .expect("editor close");
        assert!(close.focusable);
        assert_rect_inside_viewport(
            close.rect,
            visible,
            &format!("editor close {viewport:?} keyboard {keyboard}"),
        );
        let save = rt
            .find_by_role_in(&editor.path, "button", strings::SAVE)
            .expect("editor save");
        assert!(save.focusable);
        assert_rect_inside_viewport(
            save.rect,
            visible,
            &format!("editor save {viewport:?} keyboard {keyboard}"),
        );
        let name = rt
            .find_by_role("textbox", strings::NAME_LABEL)
            .expect("editor name");
        assert!(name.focusable);
        assert!(
            name.rect[0] >= editor.rect[0] - 0.5
                && name.rect[0] + name.rect[2] <= editor.rect[0] + editor.rect[2] + 0.5,
            "name field fits editor width {viewport:?} keyboard {keyboard}"
        );
        assert_rect_inside_viewport(
            name.rect,
            visible,
            &format!("editor name {viewport:?} keyboard {keyboard}"),
        );

        // Category radios respond to keyboard Return and keep the same checked state contract.
        let dark_label = strings::theme_category_label(strings::THEME_GROUP_DARK);
        let light_label = strings::theme_category_label(strings::THEME_GROUP_LIGHT);
        rt.focus_by_role("radio", &dark_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert_checked(&rt, &dark_label, true);
        assert_checked(&rt, &light_label, false);
        rt.focus_by_role("radio", &light_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert_checked(&rt, &light_label, true);

        // Scroll the editor body with real touch swipes until the final syntax field is visible.
        let last_label = *strings::THEME_SYNTAX_LABELS
            .last()
            .expect("last syntax label");
        let mut reached = false;
        for _ in 0..120 {
            let editor = rt
                .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
                .expect("editor dialog");
            let field = rt
                .find_by_role("textbox", last_label)
                .expect("last syntax field mounted");
            let top = editor.rect[1] + 48.0;
            let bottom = editor.rect[1] + editor.rect[3] - 48.0;
            if field.rect[1] >= top
                && field.rect[1] + field.rect[3] <= bottom
                && field.rect[1] >= 0.0
                && field.rect[1] + field.rect[3] <= visible.1 + 0.5
            {
                reached = true;
                break;
            }
            let cx = editor.rect[0] + editor.rect[2] / 2.0;
            let start_y = (editor.rect[1] + editor.rect[3] - 70.0).min(visible.1 - 50.0);
            let end_y = (editor.rect[1] + 70.0).max(40.0);
            swipe(&mut rt, (cx, start_y), (cx, end_y));
            pump(&mut rt);
        }
        assert!(
            reached,
            "last syntax field reachable by scrolling {viewport:?} keyboard {keyboard}"
        );
        let last_field = rt
            .find_by_role("textbox", last_label)
            .expect("last syntax field");
        assert!(last_field.focusable);
        assert_eq!(last_field.accessible_name.as_deref(), Some(last_label));
        focus_textbox(&mut rt, last_label);
        assert!(
            rt.find_by_role("textbox", last_label)
                .expect("last field")
                .focused,
            "last field receives focus {viewport:?} keyboard {keyboard}"
        );
        replace_text_input(&mut rt, last_label, "#234567");
        advance(&mut rt, 0.1);

        // Keyboard activation on Save closes the editor, persists and returns focus to opener.
        rt.focus_by_role("button", strings::SAVE);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert!(
            rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
                .is_err()
        );
        assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
        let new_blank = rt
            .find_by_role("button", strings::THEME_NEW_BLANK)
            .expect("new blank after keyboard save");
        assert!(new_blank.focused, "keyboard save returns focus to opener");
        let raw = store
            .get(KEY_CUSTOM_THEMES)
            .expect("saved collection after keyboard save");
        let saved = custom_themes_from_json(&raw).expect("valid collection");
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].syntax.variable, color("#234567"));
    }

    // At 360x640 with a 240pt keyboard, selector actions, custom-card actions and the delete
    // confirmation sheet stay within the visible viewport; built-in upstream cards have no
    // edit/delete affordances (only copy).
    let root = fixture();
    let store = seeded_themes(&[aurora_light()]);
    let mut rt = launch_with_store(&root, store.clone(), false, (360.0, 640.0));
    rt.set_keyboard_inset(240.0);
    advance(&mut rt, 0.1);
    let visible = (360.0, 400.0);
    open_settings(&mut rt);
    open_picker(&mut rt);
    for action in [strings::THEME_COPY_CURRENT, strings::THEME_NEW_BLANK] {
        let button = rt.find_by_role("button", action).expect("selector action");
        assert!(button.focusable, "{action} focusable");
        assert_rect_inside_viewport(button.rect, visible, &format!("selector action {action}"));
    }
    let delete_label = strings::theme_delete_label(&aurora_light().name);
    let edit_label = strings::theme_edit_label(&aurora_light().name);
    reveal_picker_element(&mut rt, "button", &edit_label, visible);
    for label in [&edit_label, &delete_label] {
        let button = rt
            .find_by_role("button", label)
            .unwrap_or_else(|_| panic!("custom action {label}"));
        assert!(button.focusable, "{label} focusable");
        assert_rect_inside_viewport(button.rect, visible, &format!("custom action {label}"));
    }
    tap_button(&mut rt, &delete_label);
    let confirm = rt
        .find_by_role("dialog", strings::THEME_DELETE_TITLE)
        .expect("delete confirmation sheet");
    assert_rect_inside_viewport(confirm.rect, visible, "delete confirmation sheet");
    let cancel = rt
        .find_by_role_in(&confirm.path, "button", strings::CANCEL)
        .expect("delete confirm cancel");
    assert_rect_inside_viewport(cancel.rect, visible, "delete confirm cancel");
    cancel_click(&mut rt, &cancel.path);
    // Reopen the selector at the top before checking an upstream built-in card (Ayu Light).
    let selector = rt
        .find_by_role("dialog", strings::THEME)
        .expect("selector after delete cancel");
    let close = rt
        .find_by_role_in(&selector.path, "button", strings::CLOSE)
        .expect("selector close");
    rt.click(&close.path);
    pump(&mut rt);
    open_picker(&mut rt);
    let upstream = amarkdown::theme::builtin_preset("ayu-light").expect("upstream built-in");
    reveal_picker_card(&mut rt, &upstream.name, visible);
    assert!(
        rt.find_by_role("button", &strings::theme_edit_label(&upstream.name))
            .is_err(),
        "upstream built-in has no edit affordance"
    );
    assert!(
        rt.find_by_role("button", &strings::theme_delete_label(&upstream.name))
            .is_err(),
        "upstream built-in has no delete affordance"
    );
}

struct FailingWrites {
    backing: MemorySettings,
}

impl SettingsStore for FailingWrites {
    fn get(&self, key: &str) -> Option<String> {
        self.backing.get(key)
    }
    fn set(&self, _key: &str, _value: &str) -> Result<(), SettingsError> {
        Err(SettingsError::Failed)
    }
}

#[test]
fn copy_uses_current_theme_inherits_category_and_cancel_paths_restore_focus() {
    let root = fixture();
    let store = MemorySettings::new();
    let mut rt = launch_with_store(&root, store.clone(), false, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);

    tap_button(&mut rt, strings::THEME_COPY_CURRENT);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_ok()
    );
    assert!(
        has_text(
            &rt.elements(),
            &strings::theme_category_label(strings::THEME_GROUP_LIGHT)
        ),
        "copied current Study light theme inherits the light category"
    );
    assert!(
        rt.find_by_role(
            "radio",
            &strings::theme_category_label(strings::THEME_GROUP_DARK)
        )
        .is_err(),
        "copied theme category is inherited, not a blank selector"
    );
    let light = ThemePreset::study(ThemeCategory::Light);
    let copied_name = input_text(&rt, strings::NAME_LABEL);
    assert!(!copied_name.is_empty());
    assert_ne!(copied_name, light.name);
    assert_sample_card_colors(&rt, &light.palette, &light.syntax, "copy Study light");

    // Escape closes only the editor, keeps the selector open and returns focus to copy.
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let copy = rt
        .find_by_role("button", strings::THEME_COPY_CURRENT)
        .expect("copy action after escape");
    assert!(copy.focused, "Esc returns focus to the copy opener");
    assert_eq!(store.get(KEY_CUSTOM_THEMES), None, "cancel does not save");

    // Close button also returns focus to the opener.
    tap_button(&mut rt, strings::THEME_NEW_BLANK);
    let editor = rt
        .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
        .expect("blank editor");
    let close = rt
        .find_by_role_in(&editor.path, "button", strings::CLOSE)
        .expect("editor close button");
    rt.click(&close.path);
    advance(&mut rt, 0.35);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let new_blank = rt
        .find_by_role("button", strings::THEME_NEW_BLANK)
        .expect("new blank action after close");
    assert!(new_blank.focused, "close button returns focus to opener");

    // Scrim tap also closes the editor and returns focus.
    tap_button(&mut rt, strings::THEME_COPY_CURRENT);
    tap_scrim(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let copy = rt
        .find_by_role("button", strings::THEME_COPY_CURRENT)
        .expect("copy action after scrim");
    assert!(copy.focused, "scrim returns focus to opener");

    // Copying the current dark custom theme inherits dark and starts from its palette.
    let midnight = midnight_dark();
    let themed = seeded_themes(&[aurora_light(), midnight.clone()]);
    themed.set(KEY_APPEARANCE, "dark").unwrap();
    themed.set(KEY_THEME_DARK, &midnight.id).unwrap();
    let mut rt = launch_with_store(&root, themed.clone(), true, WINDOW);
    open_settings(&mut rt);
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_role(&mut rt, "radio", &midnight.name);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    open_picker(&mut rt);
    reveal_picker_card(&mut rt, &midnight.name, WINDOW);
    tap_button(&mut rt, strings::THEME_COPY_CURRENT);
    assert!(
        has_text(
            &rt.elements(),
            &strings::theme_category_label(strings::THEME_GROUP_DARK)
        ),
        "copied current dark custom theme inherits dark category"
    );
    assert_sample_card_colors(
        &rt,
        &midnight.palette,
        &midnight.syntax,
        "copy current dark custom theme",
    );
    tap_button(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::THEME).is_ok());
    let raw = themed
        .get(KEY_CUSTOM_THEMES)
        .expect("custom collection after dark copy save");
    let saved = custom_themes_from_json(&raw).expect("saved collection valid");
    assert_eq!(saved.len(), 3);
    let copy_theme = saved
        .iter()
        .find(|theme| theme.id != aurora_light().id && theme.id != midnight.id)
        .expect("new copied custom theme");
    assert_eq!(copy_theme.category, ThemeCategory::Dark);
    assert_eq!(copy_theme.palette.ink, opaque_color(midnight.palette.ink));
    assert_eq!(
        copy_theme.palette.accent,
        opaque_color(midnight.palette.accent)
    );
    assert_eq!(
        copy_theme.syntax.keyword,
        opaque_color(midnight.syntax.keyword)
    );
    assert_eq!(
        copy_theme.syntax.variable,
        opaque_color(midnight.syntax.variable)
    );
    assert_ne!(copy_theme.name, midnight.name);
    assert_ne!(copy_theme.name, aurora_light().name);
    assert_eq!(
        themed.get(KEY_THEME_DARK).as_deref(),
        Some(midnight.id.as_str()),
        "saving a copy does not change the selected dark slot"
    );
}
