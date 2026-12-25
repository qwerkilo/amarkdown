//! P4 settings acceptance tests through the single headless app seam: the library settings
//! gear opens a themed 书房 dialog (appearance, document font size, code wrapping), every choice
//! applies and persists immediately, and malformed/missing/failed persistence stays safe.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::settings::{
    AppearanceMode, FontSize, KEY_APPEARANCE, KEY_FONT_SIZE, KEY_WRAP_CODE, MemorySettings,
    SettingsError, SettingsStore,
};
use amarkdown::strings;
use amarkdown::theme::StudyPalette;
use rune::{ElementInfo, Key, Runtime};

fn settings_fixture() -> TempRoot {
    let root = TempRoot::new("settings");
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

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    a11y_states_for(rt, role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|s| s == state)
}

fn open_settings(rt: &mut Runtime<State>) {
    tap_button(rt, strings::SETTINGS);
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_ok(),
        "settings dialog should be open and named"
    );
}

/// Observable library chrome colours for `palette`: title ink, primary new-button accent and
/// paper/border on the settings gear.
fn assert_library_theme(rt: &Runtime<State>, palette: &StudyPalette, what: &str) {
    assert_eq!(
        rt.find_by_role("heading", strings::LIB_TITLE)
            .unwrap_or_else(|err| panic!("{what}: library title: {err}"))
            .text_color,
        Some(palette.ink),
        "{what}: library title ink"
    );
    let new = rt
        .find_by_role("button", strings::NEW)
        .unwrap_or_else(|err| panic!("{what}: new button: {err}"));
    assert_eq!(new.fill, palette.accent, "{what}: new button accent");
    let gear = rt
        .find_by_role("button", strings::SETTINGS)
        .unwrap_or_else(|err| panic!("{what}: settings gear: {err}"));
    assert_eq!(gear.fill, palette.paper, "{what}: gear paper");
    assert_eq!(
        gear.border_color,
        Some(palette.border),
        "{what}: gear border"
    );
}

/// Observable settings-dialog colours for `palette`: paper panel, ink title, muted section
/// heading and selected radio accent.
fn assert_settings_theme(rt: &Runtime<State>, palette: &StudyPalette, what: &str) {
    let dialog = rt
        .find_by_role("dialog", strings::SETTINGS)
        .unwrap_or_else(|err| panic!("{what}: settings dialog: {err}"));
    assert_eq!(dialog.fill, palette.paper, "{what}: dialog paper");
    assert_eq!(
        rt.find_by_role("heading", strings::SETTINGS)
            .unwrap_or_else(|err| panic!("{what}: settings heading: {err}"))
            .text_color,
        Some(palette.ink),
        "{what}: heading ink"
    );
    assert_eq!(
        rt.find_by_role("heading", strings::SETTINGS_APPEARANCE)
            .unwrap_or_else(|err| panic!("{what}: appearance heading: {err}"))
            .text_color,
        Some(palette.muted),
        "{what}: section heading muted"
    );
}

#[test]
fn settings_gear_opens_themed_panel_and_close_paths_return_focus() {
    let root = settings_fixture();
    let mut rt = launch_with_store(&root, MemorySettings::new(), false, (390.0, 844.0));

    let gear = rt
        .find_by_role("button", strings::SETTINGS)
        .expect("settings gear button in library header");
    assert!(gear.focusable);
    assert_eq!(gear.help.as_deref(), Some(strings::SETTINGS_HELP));

    open_settings(&mut rt);
    let dialog = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings dialog");
    assert_eq!(dialog.accessible_name.as_deref(), Some(strings::SETTINGS));
    let heading = rt
        .find_by_role_in(&dialog.path, "heading", strings::SETTINGS)
        .expect("settings dialog heading");
    assert_eq!(heading.level, Some(2));
    for section in [
        strings::SETTINGS_APPEARANCE,
        strings::SETTINGS_DOCUMENT_FONT,
        strings::SETTINGS_WRAP,
    ] {
        let heading = rt
            .find_by_role_in(&dialog.path, "heading", section)
            .unwrap_or_else(|err| panic!("section heading {section}: {err}"));
        assert_eq!(heading.level, Some(3));
    }
    for option in [
        strings::APPEARANCE_SYSTEM,
        strings::APPEARANCE_LIGHT,
        strings::APPEARANCE_DARK,
    ] {
        let radio = rt
            .find_by_role_in(&dialog.path, "radio", option)
            .unwrap_or_else(|err| panic!("appearance radio {option}: {err}"));
        assert!(radio.focusable);
    }
    for option in [
        strings::FONT_STANDARD,
        strings::FONT_LARGE,
        strings::FONT_EXTRA_LARGE,
    ] {
        let radio = rt
            .find_by_role_in(&dialog.path, "radio", option)
            .unwrap_or_else(|err| panic!("font radio {option}: {err}"));
        assert!(radio.focusable);
    }
    let switch = rt
        .find_by_role_in(&dialog.path, "switch", strings::WRAP_CODE_LABEL)
        .expect("wrap switch");
    assert!(switch.focusable);

    // Defaults: follow system, standard font, wrap on.
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_SYSTEM,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::FONT_STANDARD,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "checked"
    ));

    // Escape closes and returns focus to the gear trigger.
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(
        rt.find_by_role("button", strings::SETTINGS)
            .expect("gear after close")
            .focused,
        "focus returns to settings gear after Escape"
    );

    // Scrim tap closes too.
    open_settings(&mut rt);
    tap_scrim(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(
        rt.find_by_role("button", strings::SETTINGS)
            .expect("gear after scrim")
            .focused,
        "focus returns to settings gear after scrim"
    );

    // Close round button closes and returns focus.
    open_settings(&mut rt);
    tap_button(&mut rt, strings::CLOSE);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(
        rt.find_by_role("button", strings::SETTINGS)
            .expect("gear after close button")
            .focused
    );

    // Keyboard: focus gear, Return opens; focus a radio, Return selects it.
    rt.focus_by_role("button", strings::SETTINGS);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    rt.focus_by_role("radio", strings::APPEARANCE_DARK);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_SYSTEM,
        "unchecked"
    ));
}

#[test]
fn appearance_radios_force_light_and_dark_immediately_and_theme_the_dialog() {
    let root = settings_fixture();

    // System mode follows the dark system appearance in dark mode.
    let mut rt = launch_with_store(&root, MemorySettings::new(), true, (390.0, 844.0));
    let dark = StudyPalette::dark();
    let light = StudyPalette::light();
    assert_library_theme(&rt, &dark, "system dark library");

    open_settings(&mut rt);
    assert_settings_theme(&rt, &dark, "system dark settings");

    // Force light while the system is dark: the open dialog repaints immediately, then the
    // library chrome behind it follows once closed.
    tap_role(&mut rt, "radio", strings::APPEARANCE_LIGHT);
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    assert_settings_theme(&rt, &light, "forced light settings");
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_SYSTEM,
        "unchecked"
    ));
    press_escape(&mut rt);
    assert_library_theme(&rt, &light, "forced light library overrides dark system");

    // Force dark while the system is light: dark overrides.
    let mut rt = launch_with_store(&root, MemorySettings::new(), false, (390.0, 844.0));
    open_settings(&mut rt);
    tap_role(&mut rt, "radio", strings::APPEARANCE_DARK);
    pump(&mut rt);
    assert_settings_theme(&rt, &dark, "forced dark settings");
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    press_escape(&mut rt);
    assert_library_theme(&rt, &dark, "forced dark library overrides light system");

    // Returning to follow-system follows the live system appearance again.
    open_settings(&mut rt);
    tap_role(&mut rt, "radio", strings::APPEARANCE_SYSTEM);
    pump(&mut rt);
    press_escape(&mut rt);
    assert_library_theme(&rt, &light, "system follow light");
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_library_theme(&rt, &dark, "system follow live dark");
}

#[test]
fn forced_appearance_overrides_system_on_preview_edit_outline_palette_and_notices() {
    let root = settings_fixture();
    for (forced_dark, system_dark) in [(false, true), (true, false)] {
        let p = StudyPalette::for_theme(forced_dark);
        let mode = if forced_dark {
            AppearanceMode::Dark
        } else {
            AppearanceMode::Light
        };
        let store = seeded(&[(KEY_APPEARANCE, mode.as_str())]);
        let state = State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store);
        let (mut rt, _clipboard) = launch_state_with_clipboard(state, system_dark, (390.0, 844.0));
        assert_library_theme(&rt, &p, &format!("{mode:?} forced library"));

        // Preview body ink and top-bar share button follow the forced appearance.
        open_card(&mut rt, "山间小记.md");
        let elements = rt.elements();
        let preview_text = text_containing(&elements, "清晨出发");
        assert_eq!(
            preview_text.text_color,
            Some(p.ink),
            "{mode:?}: preview body ink"
        );
        let share = rt
            .find_by_role("button", strings::SHARE)
            .expect("preview share button");
        assert_eq!(share.fill, p.paper, "{mode:?}: preview share paper");
        assert_eq!(
            share.border_color,
            Some(p.border),
            "{mode:?}: preview share border"
        );

        // Outline dialog follows the forced appearance.
        tap_button(&mut rt, strings::OUTLINE);
        assert_eq!(
            rt.find_by_role("dialog", strings::OUTLINE)
                .expect("outline dialog")
                .fill,
            p.paper,
            "{mode:?}: outline dialog"
        );
        press_escape(&mut rt);

        // Editor card, editor ink and slash palette follow the forced appearance.
        tap_button(&mut rt, strings::EDIT);
        let card = rt
            .find_by_role("region", strings::EDIT_CARD)
            .expect("editor card region");
        assert_eq!(card.fill, p.paper, "{mode:?}: editor card paper");
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor");
        assert_eq!(editor.text_color, Some(p.ink), "{mode:?}: editor text ink");
        tap_button(&mut rt, strings::PALETTE_OPEN);
        assert_eq!(
            rt.find_by_role("dialog", strings::PALETTE_TITLE)
                .expect("slash palette")
                .fill,
            p.paper,
            "{mode:?}: slash palette"
        );
        press_escape(&mut rt);

        // Copy success and share failure notices follow the forced appearance.
        tap_button(&mut rt, strings::SHARE);
        tap_button(&mut rt, strings::COPY_MARKDOWN);
        advance(&mut rt, 0.05);
        let notice = rt
            .find_by_role("status", strings::COPIED_MARKDOWN)
            .expect("copy notice");
        assert_eq!(notice.fill, p.accent_surface);
        assert_eq!(notice.border_color, Some(p.accent));
        tap_button(&mut rt, strings::SHARE);
        tap_button(&mut rt, strings::SHARE_MARKDOWN);
        advance(&mut rt, 0.05);
        let alert = rt
            .find_by_role("alert", strings::SHARE_FAILED)
            .expect("share failure notice");
        assert_eq!(alert.fill, p.accent_surface);
        assert_eq!(alert.border_color, Some(p.accent));
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    }
}

#[test]
fn settings_persist_across_reopen_and_invalid_values_fall_back_per_field() {
    let root = settings_fixture();
    let store = MemorySettings::new();
    {
        let mut rt = launch_with_store(&root, store.clone(), false, (390.0, 844.0));
        open_settings(&mut rt);
        tap_role(&mut rt, "radio", strings::APPEARANCE_DARK);
        tap_role(&mut rt, "radio", strings::FONT_LARGE);
        tap_role(&mut rt, "switch", strings::WRAP_CODE_LABEL);
        assert!(states_has(
            &rt,
            "radio-button",
            strings::APPEARANCE_DARK,
            "checked"
        ));
        assert!(states_has(
            &rt,
            "radio-button",
            strings::FONT_LARGE,
            "checked"
        ));
        assert!(states_has(
            &rt,
            "switch",
            strings::WRAP_CODE_LABEL,
            "unchecked"
        ));
        assert_eq!(store.get(KEY_APPEARANCE).as_deref(), Some("dark"));
        assert_eq!(store.get(KEY_FONT_SIZE).as_deref(), Some("large"));
        assert_eq!(store.get(KEY_WRAP_CODE).as_deref(), Some("false"));
    }

    // Reopening with the same store restores all three choices (against a light system).
    let mut rt = launch_with_store(&root, store.clone(), false, (390.0, 844.0));
    assert_library_theme(&rt, &StudyPalette::dark(), "restored dark appearance");
    open_settings(&mut rt);
    assert_settings_theme(&rt, &StudyPalette::dark(), "restored dark settings");
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::FONT_LARGE,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "unchecked"
    ));

    // Invalid/missing individual values fall back per field without discarding valid siblings.
    let partial = MemorySettings::new();
    partial.set(KEY_APPEARANCE, "neon").unwrap();
    partial.set(KEY_WRAP_CODE, "false").unwrap();
    // font_size stays missing.
    let mut rt = launch_with_store(&root, partial, true, (390.0, 844.0));
    open_settings(&mut rt);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_SYSTEM,
        "checked"
    ));
    assert_settings_theme(
        &rt,
        &StudyPalette::dark(),
        "invalid appearance falls back to follow-system",
    );
    assert!(states_has(
        &rt,
        "radio-button",
        strings::FONT_STANDARD,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "unchecked"
    ));

    let mixed = MemorySettings::new();
    mixed.set(KEY_APPEARANCE, "light").unwrap();
    mixed.set(KEY_FONT_SIZE, "giant").unwrap();
    mixed.set(KEY_WRAP_CODE, "maybe").unwrap();
    let mut rt = launch_with_store(&root, mixed, true, (390.0, 844.0));
    assert_library_theme(
        &rt,
        &StudyPalette::light(),
        "valid appearance survives invalid siblings",
    );
    open_settings(&mut rt);
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_LIGHT,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::FONT_STANDARD,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "checked"
    ));
}

/// Settings store whose writes always fail while reads consult `backing`.
#[derive(Clone)]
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
fn settings_write_failure_is_non_blocking_and_keeps_in_memory_choice() {
    let root = settings_fixture();
    let store = FailingWrites {
        backing: MemorySettings::new(),
    };
    let mut rt = launch_with_store(&root, store, false, (390.0, 844.0));
    open_settings(&mut rt);
    // Persistence fails, but appearance, font and wrapping still apply immediately.
    tap_role(&mut rt, "radio", strings::APPEARANCE_DARK);
    tap_role(&mut rt, "radio", strings::FONT_EXTRA_LARGE);
    tap_role(&mut rt, "switch", strings::WRAP_CODE_LABEL);
    assert_settings_theme(&rt, &StudyPalette::dark(), "write failure in-memory dark");
    assert!(states_has(
        &rt,
        "radio-button",
        strings::APPEARANCE_DARK,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "radio-button",
        strings::FONT_EXTRA_LARGE,
        "checked"
    ));
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "unchecked"
    ));
    // Dialog remains usable and closes normally.
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    // App still runs after a failed write (next frame fine).
    advance(&mut rt, 0.2);
    assert_library_theme(&rt, &StudyPalette::dark(), "after failed write");
    let _ = (AppearanceMode::Dark, FontSize::ExtraLarge);
}

fn seeded(pairs: &[(&str, &str)]) -> MemorySettings {
    let store = MemorySettings::new();
    for (key, value) in pairs {
        store.set(key, value).unwrap();
    }
    store
}

fn style_size(element: &ElementInfo, what: &str) -> (f32, f32) {
    let style = element
        .text_style
        .as_ref()
        .unwrap_or_else(|| panic!("{what}: no resolved text style"));
    (style.size, style.line_height)
}

fn assert_scaled_style(
    elements: &[ElementInfo],
    needle: &str,
    exact: bool,
    expected_size: f32,
    expected_lh: f32,
    what: &str,
) {
    let element = elements
        .iter()
        .find(|e| {
            !e.exiting
                && e.text.as_deref().is_some_and(|text| {
                    if exact {
                        text == needle
                    } else {
                        text.contains(needle)
                    }
                })
        })
        .unwrap_or_else(|| panic!("{what}: no live text element matching {needle:?}"));
    let (size, lh) = style_size(element, what);
    assert!(
        near(size, expected_size),
        "{what}: expected size {expected_size}, got {size} ({needle:?})"
    );
    assert!(
        near(lh, expected_lh),
        "{what}: expected line height {expected_lh}, got {lh} ({needle:?})"
    );
}

fn child_text<'a>(
    elements: &'a [ElementInfo],
    parent: &ElementInfo,
    text: &str,
) -> &'a ElementInfo {
    let prefix = format!("{}/", parent.path);
    elements
        .iter()
        .find(|e| !e.exiting && e.path.starts_with(&prefix) && e.text.as_deref() == Some(text))
        .unwrap_or_else(|| panic!("no child text {text:?} inside {}", parent.path))
}

fn scroll_settings_to_bottom(rt: &mut Runtime<State>) {
    let dialog = rt
        .find_by_role("dialog", strings::SETTINGS)
        .expect("settings dialog for scroll")
        .rect;
    let x = dialog[0] + dialog[2] / 2.0;
    let from = (x, dialog[1] + dialog[3] - 60.0);
    let to = (x, dialog[1] + 70.0);
    swipe(rt, from, to);
}

#[test]
fn document_font_size_scales_preview_content_and_editor_text() {
    let root = TempRoot::new("settings-font");
    root.file(
        "字体.md",
        "# 山间标题\n\n正文段落标记。\n\n- 列表项标记\n\n> 引用标记\n\n| 列甲 | 列乙 |\n| --- | --- |\n| 单元甲 | 单元乙 |\n\n```rust\nlet built_in_code = 1;\n```\n\n```rust title=\"增强.rs\" {1}\nlet enhanced_code = 1;\n```\n\n<!-- tabs -->\n# | 标签甲\n标签正文标记。\n\n# | 标签乙\n另一段。\n<!-- /tabs -->\n\n<!-- fold open -->\n**折叠摘要标记**\n\n折叠正文标记。\n<!-- /fold -->\n\n[TOC]\n",
    );

    for size in [FontSize::Standard, FontSize::Large, FontSize::ExtraLarge] {
        let scale = size.scale();
        let store = seeded(&[(KEY_FONT_SIZE, size.as_str())]);
        let mut rt = launch_with_store(&root, store, false, (390.0, 844.0));
        open_card(&mut rt, "字体.md");
        let elements = rt.elements();

        // Built-in Markdown body/heading/list/quote/table typography.
        assert_scaled_style(
            &elements,
            "正文段落标记。",
            true,
            15.0 * scale,
            26.7 * scale,
            "preview body",
        );
        assert_scaled_style(
            &elements,
            "山间标题",
            true,
            30.0 * scale,
            36.0 * scale,
            "preview h1",
        );
        assert_scaled_style(
            &elements,
            "列表项标记",
            true,
            15.0 * scale,
            26.7 * scale,
            "preview list item",
        );
        assert_scaled_style(
            &elements,
            "引用标记",
            true,
            15.0 * scale,
            26.7 * scale,
            "preview quote",
        );
        assert_scaled_style(
            &elements,
            "单元甲",
            true,
            15.0 * scale,
            26.7 * scale,
            "preview table cell",
        );
        assert_scaled_style(
            &elements,
            "let built_in_code",
            false,
            13.0 * scale,
            20.0 * scale,
            "built-in code block",
        );

        // App-owned enhanced code block, tabs pills/body, fold summary/body and [TOC] rows.
        assert_scaled_style(
            &elements,
            "增强.rs",
            true,
            12.5 * scale,
            18.0 * scale,
            "enhanced code title",
        );
        assert_scaled_style(
            &elements,
            "rust",
            true,
            11.0 * scale,
            14.0 * scale,
            "enhanced code language tag",
        );
        assert_scaled_style(
            &elements,
            "let enhanced_code = 1;",
            true,
            13.0 * scale,
            20.0 * scale,
            "enhanced code line",
        );
        assert_scaled_style(
            &elements,
            "标签甲",
            true,
            12.5 * scale,
            18.0 * scale,
            "tabs pill",
        );
        assert_scaled_style(
            &elements,
            "标签正文标记。",
            true,
            15.0 * scale,
            26.7 * scale,
            "tabs body",
        );
        assert_scaled_style(
            &elements,
            "折叠摘要标记",
            true,
            13.5 * scale,
            20.0 * scale,
            "fold summary",
        );
        assert_scaled_style(
            &elements,
            "折叠正文标记。",
            true,
            15.0 * scale,
            26.7 * scale,
            "fold body",
        );
        let toc_button = rt
            .find_by_role("button", "山间标题")
            .expect("TOC row button");
        let toc_text = child_text(&elements, &toc_button, "山间标题");
        let (toc_size, toc_lh) = style_size(toc_text, "TOC row");
        assert!(
            near(toc_size, 14.5 * scale) && near(toc_lh, 20.0 * scale),
            "TOC row scale {scale}: {toc_size} / {toc_lh}"
        );

        // Source editor text follows the same document font scale; UI chrome stays fixed.
        tap_button(&mut rt, strings::EDIT);
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor");
        let (editor_size, editor_lh) = style_size(&editor, "editor");
        assert!(
            near(editor_size, 13.5 * scale) && near(editor_lh, 24.0 * scale),
            "editor scale {scale}: {editor_size} / {editor_lh}"
        );
        let chrome_title = rt
            .find_by_role("button", strings::BACK)
            .expect("back button");
        let _ = chrome_title;
        let elements = rt.elements();
        let hint = text_exact(&elements, strings::EDIT_HINT);
        let (hint_size, _) = style_size(hint, "edit hint");
        assert!(
            near(hint_size, 11.5),
            "UI hint chrome stays fixed: {hint_size}"
        );
    }
}

fn long_line_fixture(root: &TempRoot) {
    let long = "abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz0123456789";
    root.file(
        "换行.md",
        &format!(
            "# 长行\n\n```rust\nlet built_in_long_line = \"{long}\";\n```\n\n```rust title=\"enhanced.rs\" {{1}}\nlet enhanced_long_line = \"{long}\";\n```\n"
        ),
    );
}

fn scroll_ancestor(elements: &[ElementInfo], index: usize) -> Option<usize> {
    let mut current = elements[index].parent;
    while let Some(parent) = current {
        if elements[parent].scroll_axes[0] {
            return Some(parent);
        }
        current = elements[parent].parent;
    }
    None
}

fn is_ancestor(elements: &[ElementInfo], ancestor: usize, mut index: usize) -> bool {
    while let Some(parent) = elements[index].parent {
        if parent == ancestor {
            return true;
        }
        index = parent;
    }
    false
}

fn find_text_index(elements: &[ElementInfo], needle: &str) -> usize {
    elements
        .iter()
        .position(|e| !e.exiting && e.text.as_deref().is_some_and(|text| text.contains(needle)))
        .unwrap_or_else(|| panic!("no text element containing {needle:?}"))
}

#[test]
fn code_wrap_toggle_wraps_or_horizontally_scrolls_preview_code_blocks() {
    for wrap in [true, false] {
        let root = TempRoot::new(if wrap {
            "settings-wrap-on"
        } else {
            "settings-wrap-off"
        });
        long_line_fixture(&root);
        let store = seeded(&[(KEY_WRAP_CODE, if wrap { "true" } else { "false" })]);
        let mut rt = launch_with_store(&root, store, false, (390.0, 844.0));
        open_card(&mut rt, "换行.md");
        let elements = rt.elements();

        let built_in_idx = find_text_index(&elements, "let built_in_long_line");
        let built_in = &elements[built_in_idx];
        let enhanced_idx = find_text_index(&elements, "let enhanced_long_line");
        let enhanced = &elements[enhanced_idx];

        let built_in_scroll = scroll_ancestor(&elements, built_in_idx);
        let built_in_chrome_ok = built_in_scroll.is_none_or(|scroll| {
            let mut current = Some(scroll);
            while let Some(i) = current {
                let e = &elements[i];
                if e.rect[0] < -0.5 || e.rect[0] + e.rect[2] > 390.5 {
                    return false;
                }
                current = e.parent;
            }
            true
        });
        assert!(
            built_in_chrome_ok,
            "built-in code chrome stays within viewport (wrap={wrap})"
        );
        if wrap {
            assert!(
                built_in.rect[0] >= 0.0 && built_in.rect[0] + built_in.rect[2] <= 390.5,
                "wrapped built-in text fits viewport: {:?}",
                built_in.rect
            );
        }
        let enhanced_card_idx = elements
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                !e.exiting && is_ancestor(&elements, *i, enhanced_idx) && e.role == "code"
            })
            .map(|(i, _)| i)
            .next()
            .expect("enhanced code card ancestor");
        let card = &elements[enhanced_card_idx];
        assert!(
            card.rect[0] >= 0.0 && card.rect[0] + card.rect[2] <= 390.5,
            "enhanced code card fits viewport (wrap={wrap}): {:?}",
            card.rect
        );
        assert!(
            card.rect[1] + card.rect[3] <= 844.5,
            "enhanced code card fits viewport height (wrap={wrap}): {:?}",
            card.rect
        );

        if wrap {
            assert!(
                built_in.rect[3] > 30.0,
                "built-in long line wraps onto multiple lines: {:?}",
                built_in.rect
            );
            assert!(
                enhanced.rect[3] > 24.0,
                "enhanced long line wraps onto multiple lines: {:?}",
                enhanced.rect
            );
            assert!(
                built_in_scroll.is_none(),
                "wrapped built-in code has no horizontal scroller"
            );
            assert!(
                scroll_ancestor(&elements, enhanced_idx).is_none(),
                "wrapped enhanced code has no horizontal scroller"
            );
        } else {
            assert!(
                built_in.rect[3] <= 26.0,
                "unwrapped built-in long line stays one line: {:?}",
                built_in.rect
            );
            assert!(
                enhanced.rect[3] <= 26.0,
                "unwrapped enhanced long line stays one line: {:?}",
                enhanced.rect
            );
            assert!(
                built_in.rect[2] > 390.0,
                "unwrapped built-in line is wider than viewport: {:?}",
                built_in.rect
            );
            assert!(
                enhanced.rect[2] > 390.0,
                "unwrapped enhanced line is wider than viewport: {:?}",
                enhanced.rect
            );
            assert!(
                built_in_scroll.is_some(),
                "unwrapped built-in code sits in a horizontal scroller"
            );
            assert!(
                scroll_ancestor(&elements, enhanced_idx).is_some(),
                "unwrapped enhanced code sits in a horizontal scroller"
            );
            let built_in_viewport = &elements[built_in_scroll.unwrap()];
            assert!(
                built_in_viewport.rect[0] >= 0.0
                    && built_in_viewport.rect[0] + built_in_viewport.rect[2] <= 390.5,
                "built-in code scroll viewport fits the card/viewport: {:?}",
                built_in_viewport.rect
            );
            assert!(
                built_in_viewport.clips,
                "built-in code viewport clips overflow"
            );

            // Real horizontal drag scrolls both built-in and app-owned code panels.
            let before = elements[built_in_idx].rect[0];
            let card_center_y = built_in_viewport.rect[1] + built_in_viewport.rect[3] / 2.0;
            swipe(
                &mut rt,
                (
                    built_in_viewport.rect[0] + built_in_viewport.rect[2] - 24.0,
                    card_center_y,
                ),
                (built_in_viewport.rect[0] + 24.0, card_center_y),
            );
            let after_elements = rt.elements();
            assert!(
                after_elements[built_in_idx].rect[0] < before - 10.0
                    || after_elements[built_in_idx].scrolled[0].abs() > 10.0,
                "built-in long line scrolls horizontally: before={before} after={:?}",
                after_elements[built_in_idx].rect
            );
            let elements = after_elements;
            let enhanced_idx = find_text_index(&elements, "let enhanced_long_line");
            let before = elements[enhanced_idx].rect[0];
            let enhanced_scroll = scroll_ancestor(&elements, enhanced_idx).unwrap();
            let viewport = &elements[enhanced_scroll];
            let center_y = viewport.rect[1] + viewport.rect[3] / 2.0;
            swipe(
                &mut rt,
                (viewport.rect[0] + viewport.rect[2] - 24.0, center_y),
                (viewport.rect[0] + 24.0, center_y),
            );
            let after_elements = rt.elements();
            assert!(
                after_elements[enhanced_idx].rect[0] < before - 10.0
                    || after_elements[enhanced_idx].scrolled[0].abs() > 10.0,
                "enhanced long line scrolls horizontally: before={before} after={:?}",
                after_elements[enhanced_idx].rect
            );
        }
    }

    // Toggling through the real settings UI re-renders code wrapping immediately on reopen.
    let root = TempRoot::new("settings-wrap-toggle");
    long_line_fixture(&root);
    let mut rt = launch_with_store(&root, MemorySettings::new(), false, (390.0, 844.0));
    open_card(&mut rt, "换行.md");
    assert!(
        elements_wrapped(&rt, "let enhanced_long_line"),
        "default wrap on wraps long lines"
    );
    tap_button(&mut rt, strings::BACK);
    open_settings(&mut rt);
    scroll_settings_to_bottom(&mut rt);
    tap_role(&mut rt, "switch", strings::WRAP_CODE_LABEL);
    assert!(states_has(
        &rt,
        "switch",
        strings::WRAP_CODE_LABEL,
        "unchecked"
    ));
    press_escape(&mut rt);
    open_card(&mut rt, "换行.md");
    assert!(
        !elements_wrapped(&rt, "let enhanced_long_line"),
        "wrap off leaves long lines unwrapped with horizontal scroll"
    );
}

fn elements_wrapped(rt: &Runtime<State>, needle: &str) -> bool {
    let elements = rt.elements();
    let idx = find_text_index(&elements, needle);
    scroll_ancestor(&elements, idx).is_none()
}

#[test]
fn settings_and_editor_geometry_fit_narrow_viewports_with_keyboard_and_find_open() {
    // Settings dialog with soft keyboard inset: panel stays above the keyboard and scrolls so
    // every control is reachable and activatable.
    for (viewport, keyboard) in [((390.0, 844.0), 300.0), ((360.0, 640.0), 240.0)] {
        let root = settings_fixture();
        let mut rt = launch_with_store(&root, MemorySettings::new(), false, viewport);
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.1);
        open_settings(&mut rt);
        let visible = (viewport.0, viewport.1 - keyboard);
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog");
        assert_rect_inside_viewport(dialog.rect, visible, "settings dialog above keyboard");
        let heading = rt
            .find_by_role("heading", strings::SETTINGS)
            .expect("settings heading");
        assert!(
            heading.rect[0] >= dialog.rect[0] - 0.5
                && heading.rect[1] >= dialog.rect[1] - 0.5
                && heading.rect[0] + heading.rect[2] <= dialog.rect[0] + dialog.rect[2] + 0.5
                && heading.rect[1] + heading.rect[3] <= dialog.rect[1] + dialog.rect[3] + 0.5,
            "settings heading inside panel: heading={:?} dialog={:?}",
            heading.rect,
            dialog.rect
        );
        scroll_settings_to_bottom(&mut rt);
        let switch = rt
            .find_by_role("switch", strings::WRAP_CODE_LABEL)
            .expect("wrap switch after scroll");
        assert!(
            switch.rect[1] >= 0.0 && switch.rect[1] + switch.rect[3] <= visible.1 + 0.5,
            "wrap switch reachable above keyboard at {viewport:?}: {:?}",
            switch.rect
        );
        tap_role(&mut rt, "switch", strings::WRAP_CODE_LABEL);
        assert!(states_has(
            &rt,
            "switch",
            strings::WRAP_CODE_LABEL,
            "unchecked"
        ));
    }

    // Long document editor at every font size with the format toolbar and find panel open,
    // plus keyboard inset: all chrome stays in the visible viewport without overlap/clipping.
    for (viewport, keyboard) in [((390.0, 844.0), 300.0), ((360.0, 640.0), 240.0)] {
        for size in [FontSize::Standard, FontSize::Large, FontSize::ExtraLarge] {
            let root = TempRoot::new("settings-editor-geometry");
            let mut doc = String::from("# 长文标题\n\n");
            for i in 0..120 {
                doc.push_str(&format!(
                    "第 {i} 段：山间小路慢慢走，沿途记下路标与水源。\n\n"
                ));
            }
            root.file("长文.md", &doc);
            let store = seeded(&[(KEY_FONT_SIZE, size.as_str())]);
            let mut rt = launch_with_store(&root, store, false, viewport);
            rt.set_keyboard_inset(keyboard);
            advance(&mut rt, 0.1);
            open_card(&mut rt, "长文.md");
            tap_button(&mut rt, strings::EDIT);
            tap_button(&mut rt, strings::FIND);
            let visible = (viewport.0, viewport.1 - keyboard);

            let topbar = rt
                .find_by_role("navigation", strings::DOC_NAV)
                .expect("edit topbar");
            let toolbar = rt
                .find_by_role("toolbar", strings::FORMAT_BAR)
                .expect("format toolbar");
            let panel = rt
                .find_by_role("search", strings::FIND_TITLE)
                .expect("find panel");
            let card = rt
                .find_by_role("region", strings::EDIT_CARD)
                .expect("editor card");
            let editor = rt
                .find_by_role("textbox", strings::EDITOR_LABEL)
                .expect("source editor");
            assert_rect_inside_viewport(
                topbar.rect,
                visible,
                &format!("edit topbar {viewport:?} {size:?}"),
            );
            assert_rect_inside_viewport(
                toolbar.rect,
                visible,
                &format!("format toolbar {viewport:?} {size:?}"),
            );
            assert_rect_inside_viewport(
                panel.rect,
                visible,
                &format!("find panel {viewport:?} {size:?}"),
            );
            assert_rect_inside_viewport(
                card.rect,
                visible,
                &format!("editor card {viewport:?} {size:?}"),
            );
            assert!(
                topbar.rect[1] + topbar.rect[3] <= toolbar.rect[1] + 0.5,
                "toolbar below topbar {viewport:?} {size:?}"
            );
            assert!(
                toolbar.rect[1] + toolbar.rect[3] <= panel.rect[1] + 0.5,
                "find panel below toolbar {viewport:?} {size:?}: toolbar={:?} panel={:?}",
                toolbar.rect,
                panel.rect
            );
            assert!(
                panel.rect[1] + panel.rect[3] <= card.rect[1] + 0.5,
                "editor card below find panel {viewport:?} {size:?}: panel={:?} card={:?}",
                panel.rect,
                card.rect
            );
            let (esize, elh) = style_size(&editor, "editor geometry");
            let editor_rect = textbox_wrapper_rect(&rt, strings::EDITOR_LABEL);
            assert_rect_inside_viewport(
                editor_rect,
                visible,
                &format!("source editor wrapper {viewport:?} {size:?}"),
            );
            assert!(
                editor_rect[1] >= card.rect[1] - 0.5
                    && editor_rect[1] + editor_rect[3] <= card.rect[1] + card.rect[3] + 1.0,
                "source editor wrapper stays inside card {viewport:?} {size:?}: editor={editor_rect:?} card={:?}",
                card.rect
            );
            let scale = size.scale();
            assert!(
                near(esize, 13.5 * scale) && near(elh, 24.0 * scale),
                "editor font scale {size:?}: {esize}/{elh}"
            );
        }
    }
}

fn math_image<'a>(elements: &'a [ElementInfo], needle: &str) -> Option<&'a ElementInfo> {
    elements.iter().find(|e| {
        !e.exiting
            && e.role == "img"
            && e.accessible_name
                .as_deref()
                .or(e.label.as_deref())
                .is_some_and(|name| name.contains(needle))
    })
}

#[test]
fn document_font_size_scales_math_blocks_and_inline_layout() {
    let root = TempRoot::new("settings-font-math");
    // First formula warms the shared math worker without being asserted (same warm-up as
    // tests/headless_math.rs). Inline math renders as an inline image inside the text line and
    // display math as a block image; both read the document body font size.
    root.file(
        "math.md",
        "$$q$$

行内公式 $a^2 + b^2 = c^2$。

$$
E = mc^2
$$
",
    );
    let mut measured = Vec::new();
    for size in [FontSize::Standard, FontSize::ExtraLarge] {
        let store = seeded(&[(KEY_FONT_SIZE, size.as_str())]);
        let mut rt = launch_with_store(&root, store, false, (390.0, 844.0));
        open_card(&mut rt, "math.md");
        let elements = pump_until_elements(&mut rt, &format!("math bitmaps {size:?}"), |els| {
            math_image(els, "E = mc^2").is_some()
        });
        let display = math_image(&elements, "E = mc^2").expect("display math bitmap");
        assert!(
            display.rect[2] > 10.0 && display.rect[3] > 5.0,
            "{size:?} display math has real extent: {:?}",
            display.rect
        );
        let inline = elements
            .iter()
            .find(|e| {
                !e.exiting
                    && e.text
                        .as_deref()
                        .is_some_and(|text| text.contains("行内公式"))
            })
            .expect("inline math paragraph");
        let inline_size = inline.text_size.expect("inline paragraph layout size");
        assert!(
            inline_size[0] > 50.0 && inline_size[1] > 10.0,
            "{size:?} inline paragraph has real extent: {inline_size:?}"
        );
        measured.push((display.rect, inline_size, inline.text_style.clone()));
    }
    let (standard_display, standard_inline, standard_style) = &measured[0];
    let (extra_display, extra_inline, extra_style) = &measured[1];
    assert!(
        extra_display[2] > standard_display[2] * 1.2
            && extra_display[3] > standard_display[3] * 1.15,
        "extra-large display math scales over standard: standard={standard_display:?} extra={extra_display:?}"
    );
    assert!(
        extra_inline[0] > standard_inline[0] * 1.15 && extra_inline[1] > standard_inline[1] * 1.15,
        "extra-large inline math paragraph scales over standard: standard={standard_inline:?} extra={extra_inline:?}"
    );
    let standard_lh = standard_style.as_ref().expect("style").line_height;
    let extra_lh = extra_style.as_ref().expect("style").line_height;
    assert!(
        extra_lh > standard_lh * 1.25,
        "inline math line height scales: standard={standard_lh} extra={extra_lh}"
    );
}
