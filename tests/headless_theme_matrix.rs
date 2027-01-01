mod common;
use common::*;

#[test]
fn all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit() {
    let _guard = lock_theme_tests();
    for (viewport_name, viewport) in [("390x844", WINDOW), ("360x640", (360.0, 640.0))] {
        verify_all_builtin_surfaces(viewport_name, viewport);
    }
}
#[test]
fn find_panel_fits_uses_palette_and_passes_a11y_for_all_builtin_presets() {
    let _guard = lock_theme_tests();
    let presets = theme::builtin_presets();
    assert_eq!(presets.len(), 52);
    for (viewport_name, viewport) in [("390x844", WINDOW), ("360x640", (360.0, 640.0))] {
        let root = TempRoot::new(&format!("all-theme-find-{viewport_name}"));
        root.file("note.md", "# 标题\n\n第一段 alpha 内容\n\n- alpha 列表\n");
        let mut rt = launch_in_viewport(root.path(), viewport);
        open_doc(&mut rt, "note.md");
        tap_button(&mut rt, strings::FIND);
        type_text(&mut rt, "alpha");
        advance(&mut rt, 0.1);
        assert!(
            rt.find_by_role("status", "1/2").is_ok(),
            "{viewport_name}: find query locates both matches before the theme matrix"
        );
        for preset in &presets {
            let label = format!("{viewport_name} {} ({}) find-panel", preset.name, preset.id);
            let p = preset.palette;
            apply_builtin_preset(&mut rt, preset);
            let find_button = rt
                .find_by_role("button", strings::FIND)
                .unwrap_or_else(|err| panic!("{label}: 查找 button: {err}"));
            assert_eq!(find_button.fill, p.paper, "{label}: 查找 paper");
            assert_eq!(
                find_button.border_color,
                Some(p.border),
                "{label}: 查找 border"
            );
            let panel = rt
                .find_by_role("search", strings::FIND_TITLE)
                .unwrap_or_else(|err| panic!("{label}: find panel: {err}"));
            assert_eq!(panel.fill, p.paper, "{label}: panel paper");
            assert_eq!(panel.border_color, Some(p.border), "{label}: panel border");
            assert_rect_inside_viewport(panel.rect, viewport, &label);
            let topbar = rt
                .find_by_role("navigation", strings::DOC_NAV)
                .unwrap_or_else(|err| panic!("{label}: top bar: {err}"));
            assert_rect_inside_viewport(topbar.rect, viewport, &label);
            assert!(
                panel.rect[1] >= topbar.rect[1] + topbar.rect[3] - 0.5,
                "{label}: find panel sits below the top bar"
            );
            let main = rt
                .find_by_role("main", strings::PREVIEW_MAIN)
                .unwrap_or_else(|err| panic!("{label}: preview main: {err}"));
            assert_rect_inside_viewport(main.rect, viewport, &label);
            assert!(
                main.rect[1] >= panel.rect[1] + panel.rect[3] - 0.5,
                "{label}: preview main starts below the find panel"
            );
            let editor = rt
                .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                .unwrap_or_else(|err| panic!("{label}: active editor: {err}"));
            assert_rect_inside_viewport(editor.rect, viewport, &label);
            assert!(
                editor.rect[1] >= main.rect[1] - 0.5,
                "{label}: active inline editor stays inside the document region"
            );
            assert_elements_use_palette(&rt.elements(), &p, &label);
            assert_a11y_clean(&rt, &label);
        }
        press_escape(&mut rt);
    }
}
#[test]
fn core_extension_blocks_fit_all_builtin_and_custom_themes_and_font_sizes() {
    let _guard = lock_theme_tests();
    let doc = core_extension_doc();
    let presets = theme::builtin_presets();
    assert_eq!(presets.len(), 52);
    for (viewport_name, viewport) in [("390x844", WINDOW), ("360x640", (360.0, 640.0))] {
        let root = TempRoot::new("core-theme-builtin");
        root.file("核心扩展块.md", &doc);
        let (mut rt, _clipboard) =
            launch_state_with_clipboard(State::new(root.path()), false, viewport);
        open_card(&mut rt, "核心扩展块.md");
        for preset in &presets {
            apply_builtin_preset(&mut rt, preset);
            let mut metrics = Vec::new();
            for font_size in [FontSize::Standard, FontSize::Large, FontSize::ExtraLarge] {
                rt.update(move |state, _| state.set_font_size(font_size));
                rt.frame(0.0);
                let label = format!(
                    "{viewport_name} {} ({}) font={}",
                    preset.name,
                    preset.id,
                    font_size.as_str()
                );
                metrics.push(assert_core_blocks_fit(
                    &mut rt,
                    &preset.palette,
                    viewport,
                    &label,
                ));
            }
            assert!(
                metrics[0].0 < metrics[1].0
                    && metrics[1].0 < metrics[2].0
                    && metrics[0].1 < metrics[1].1
                    && metrics[1].1 < metrics[2].1,
                "{viewport_name} {} ({}): all three font sizes change core block typography: {metrics:?}",
                preset.name,
                preset.id
            );
        }

        let custom_root = TempRoot::new("core-theme-custom");
        custom_root.file("核心扩展块.md", &doc);
        let themes = core_custom_themes();
        let store = MemorySettings::new();
        store
            .set(KEY_CUSTOM_THEMES, &theme::custom_themes_to_json(&themes))
            .expect("seed custom themes");
        let state =
            State::with_settings(NotesRoot::local(LocalDir::new(custom_root.path())), store);
        let mut rt = launch_state_in(state, false, viewport);
        open_card(&mut rt, "核心扩展块.md");
        for custom in &themes {
            let id = custom.id.clone();
            let category = custom.category;
            let mode = if category == theme::ThemeCategory::Dark {
                AppearanceMode::Dark
            } else {
                AppearanceMode::Light
            };
            rt.update(move |state, _| {
                state.set_appearance_mode(mode);
                state.set_theme_slot(category, &id);
            });
            let mut metrics = Vec::new();
            for font_size in [FontSize::Standard, FontSize::Large, FontSize::ExtraLarge] {
                rt.update(move |state, _| state.set_font_size(font_size));
                rt.frame(0.0);
                let label = format!(
                    "{viewport_name} {} ({}) font={}",
                    custom.name,
                    custom.id,
                    font_size.as_str()
                );
                metrics.push(assert_core_blocks_fit(
                    &mut rt,
                    &custom.palette,
                    viewport,
                    &label,
                ));
            }
            assert!(
                metrics[0].0 < metrics[1].0
                    && metrics[1].0 < metrics[2].0
                    && metrics[0].1 < metrics[1].1
                    && metrics[1].1 < metrics[2].1,
                "{viewport_name} {} ({}): all three font sizes change core block typography: {metrics:?}",
                custom.name,
                custom.id
            );
        }
    }
}
#[test]
fn contrast_audit_meets_documented_thresholds_for_all_builtin_themes() {
    let _guard = lock_theme_tests();
    // Documented thresholds (WCAG 2.x relative-luminance ratio):
    // - body/heading ink and accent text on paper/canvas/accent_surface: >= 4.5 (AA normal text)
    // - secondary/muted text: >= 3.0 (ticket floor; muted clears 3.0)
    // - on-accent ink on accent fills: >= 4.5
    // - code ink on code surfaces: >= 4.5; code highlight band vs code bg >= 1.2,
    //   removed-diff tint band vs code bg >= 1.1 (subtle row tint; its ink clears 4.5)
    // - hairline palette border vs paper >= 1.2
    // - every syntax token colour on its theme's code background: >= 4.5
    for preset in theme::builtin_presets() {
        let p = preset.palette;
        let theme_name = format!("{} ({})", preset.name, preset.id);
        for (surface_name, surface) in [
            ("paper", p.paper),
            ("canvas", p.canvas),
            ("accent_surface", p.accent_surface),
        ] {
            assert_contrast(
                &format!("{theme_name} ink on {surface_name}"),
                p.ink,
                surface,
                4.5,
            );
            assert_contrast(
                &format!("{theme_name} muted on {surface_name}"),
                p.muted,
                surface,
                3.0,
            );
            assert_contrast(
                &format!("{theme_name} accent on {surface_name}"),
                p.accent,
                surface,
                4.5,
            );
        }
        assert_contrast(
            &format!("{theme_name} border on paper"),
            p.border,
            p.paper,
            1.2,
        );
        assert_contrast(
            &format!("{theme_name} on_accent on accent"),
            p.on_accent,
            p.accent,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} code ink on code bg"),
            p.code_ink,
            p.code_bg,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} code muted on code bg"),
            p.code_muted,
            p.code_bg,
            3.0,
        );
        assert_contrast(
            &format!("{theme_name} code ink on code highlight"),
            p.code_ink,
            p.code_highlight,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} code highlight band on code bg"),
            p.code_highlight,
            p.code_bg,
            1.2,
        );
        assert_contrast(
            &format!("{theme_name} code ink on removed diff tint"),
            p.code_ink,
            p.diff_removed,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} removed diff tint on code bg"),
            p.diff_removed,
            p.code_bg,
            1.1,
        );
        let syntax = preset
            .syntax
            .to_syntax_theme(preset.category == theme::ThemeCategory::Dark);
        for kind in SYNTAX_KINDS {
            assert_contrast(
                &format!("{theme_name} code panel syntax {kind:?}"),
                syntax.color(kind),
                p.code_bg,
                4.5,
            );
        }
    }
}
#[test]
fn builtin_presets_resolve_kit_and_syntax_tokens_from_their_palette() {
    let _guard = lock_theme_tests();
    for preset in theme::builtin_presets() {
        let dark = preset.category == theme::ThemeCategory::Dark;
        let p = preset.palette;
        let resolved =
            theme::StudyTheme::for_preset(&preset, amarkdown::settings::FontSize::Standard);
        assert_eq!(resolved.palette, p, "{}: palette", preset.id);
        assert_eq!(resolved.kit.dark, dark, "{}: kit dark flag", preset.id);
        assert_eq!(
            resolved.editor_kit.dark, dark,
            "{}: editor kit dark",
            preset.id
        );
        for (name, got, want) in [
            ("page", resolved.kit.c.page, p.canvas),
            ("bg_deep", resolved.kit.c.bg_deep, p.canvas),
            ("bg_base", resolved.kit.c.bg_base, p.paper),
            ("layer_01", resolved.kit.c.layer_01, p.paper),
            ("layer_02", resolved.kit.c.layer_02, p.accent_surface),
            ("layer_03", resolved.kit.c.layer_03, p.code_highlight),
            ("text_base", resolved.kit.c.text_base, p.ink),
            ("text_muted", resolved.kit.c.text_muted, p.muted),
            ("border_base", resolved.kit.c.border_base, p.border),
            ("bg_accent", resolved.kit.c.bg_accent, p.accent),
            ("submit_fg", resolved.kit.c.submit_fg, p.on_accent),
            ("border_focus", resolved.kit.c.border_focus, p.accent),
        ] {
            assert_eq!(got, want, "{}: kit token {name}", preset.id);
        }
        let expected = preset
            .syntax
            .to_syntax_theme(preset.category == theme::ThemeCategory::Dark);
        for kind in SYNTAX_KINDS {
            assert_eq!(
                resolved.syntax.color(kind),
                expected.color(kind),
                "{}: resolved syntax {kind:?}",
                preset.id
            );
        }
    }
}
