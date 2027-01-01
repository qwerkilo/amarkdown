#![allow(dead_code)]

use super::*;

static THEME_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
pub fn lock_theme_tests() -> std::sync::MutexGuard<'static, ()> {
    THEME_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
pub const THEME_SURFACE_DOC: &str = r#"# 山间小记

清晨出发，沿溪而行。行内 `code` 与[链接](https://example.com)。

- 清单项

> 引用

$$q$$

$$
a^2 + b^2 = c^2
$$

```rust title="safety.rs" {2}
pub fn check(seatbelt: bool) {
    let ready = seatbelt && true;
}
```

<!-- tabs -->
# | 装备
- 帐篷

# | 食物
- 面包
<!-- /tabs -->

<!-- fold -->
## 营地规则

- 头灯备用
<!-- /fold -->
"#;
pub fn assert_canvas_fill(
    rt: &rune::Runtime<State>,
    palette: &theme::StudyPalette,
    viewport: (f32, f32),
    what: &str,
) {
    let found = rt.elements().into_iter().any(|element| {
        !element.exiting
            && element.role == "group"
            && element.fill == palette.canvas
            && (element.rect[0]).abs() < 0.01
            && (element.rect[1]).abs() < 0.01
            && (element.rect[2] - viewport.0).abs() < 0.01
            && (element.rect[3] - viewport.1).abs() < 0.01
    });
    assert!(
        found,
        "{what}: app canvas group is not filled with the resolved palette canvas"
    );
}
pub fn assert_elements_use_tokens(elements: &[ElementInfo], allowed: &[String], what: &str) {
    for element in elements.iter().filter(|element| !element.exiting) {
        for (field, value) in [
            ("fill", Some(element.fill)),
            ("textColor", element.text_color),
            ("borderColor", element.border_color),
        ] {
            let Some(value) = value else { continue };
            let hex = value.hex();
            if hex.ends_with("00") {
                continue;
            }
            let rgb = &hex[..7];
            assert!(
                allowed.iter().any(|token| token == rgb),
                "{what}: {field} {hex} on role={} path={} name={:?} text={:?} is not derived from a resolved palette token",
                element.role,
                element.path,
                element.accessible_name,
                element.text
            );
        }
    }
}
pub fn palette_rgb_tokens(palette: &theme::StudyPalette) -> Vec<String> {
    palette
        .token_colors()
        .iter()
        .map(|c| c.hex()[..7].to_owned())
        .collect()
}
pub fn assert_elements_use_palette(
    elements: &[ElementInfo],
    palette: &theme::StudyPalette,
    what: &str,
) {
    assert_elements_use_tokens(elements, &palette_rgb_tokens(palette), what);
}
pub fn assert_selector_elements_use_builtin_tokens(elements: &[ElementInfo], what: &str) {
    // The selector intentionally renders a palette swatch preview for every built-in preset,
    // so its elements must be derived from some resolved built-in palette token.
    let mut allowed: Vec<String> = Vec::new();
    for preset in theme::builtin_presets() {
        for token in palette_rgb_tokens(&preset.palette) {
            if !allowed.contains(&token) {
                allowed.push(token);
            }
        }
    }
    assert_elements_use_tokens(elements, &allowed, what);
}
pub fn a11y_card_checked(rt: &rune::Runtime<State>, name: &str, checked: bool) -> bool {
    let state = if checked { "checked" } else { "unchecked" };
    a11y_states_for(rt, "radio-button", name)
        .map(|states| states.iter().any(|value| value == state))
        .unwrap_or(false)
}
pub fn apply_builtin_preset(rt: &mut rune::Runtime<State>, preset: &theme::ThemePreset) {
    let id = preset.id.clone();
    let category = preset.category;
    let mode = if category == theme::ThemeCategory::Dark {
        AppearanceMode::Dark
    } else {
        AppearanceMode::Light
    };
    rt.update(|state, _| {
        state.set_appearance_mode(mode);
        state.set_theme_slot(category, &id);
    });
    rt.frame(0.0);
}
pub fn verify_all_builtin_surfaces(viewport_name: &str, viewport: (f32, f32)) {
    let root = TempRoot::new("all-theme-surfaces");
    root.file("山间小记.md", THEME_SURFACE_DOC);
    let presets = theme::builtin_presets();
    assert_eq!(presets.len(), 52);
    let (mut rt, _clipboard) =
        launch_state_with_clipboard(State::new(root.path()), false, viewport);

    // Library surface: canvas, title ink, primary accent, gear/paper border, palette-only.
    for preset in &presets {
        let label = format!("{} {} ({}) library", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        assert_canvas_fill(&rt, &p, viewport, &label);
        let title = rt
            .find_by_role("heading", strings::LIB_TITLE)
            .unwrap_or_else(|err| panic!("{label} title: {err}"));
        assert_eq!(title.text_color, Some(p.ink), "{label}: title ink");
        let new = rt.find_by_role("button", strings::NEW).expect("new button");
        assert_eq!(new.fill, p.accent, "{label}: new button accent");
        let gear = rt
            .find_by_role("button", strings::SETTINGS)
            .expect("settings gear");
        assert_eq!(gear.fill, p.paper, "{label}: gear paper");
        assert_eq!(gear.border_color, Some(p.border), "{label}: gear border");
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }

    // Settings dialog and full theme selector use the same resolved theme and checked state.
    tap_button(&mut rt, strings::SETTINGS);
    for preset in &presets {
        let label = format!("{} {} ({}) settings", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let settings = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog");
        assert_eq!(settings.fill, p.paper, "{label}: paper");
        assert_rect_inside_viewport(settings.rect, viewport, &label);
        assert_eq!(
            rt.find_by_role_in(&settings.path, "heading", strings::SETTINGS)
                .expect("settings heading")
                .text_color,
            Some(p.ink),
            "{label}: heading ink"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }
    tap_button(&mut rt, strings::THEME);
    for preset in &presets {
        let label = format!("{} {} ({}) selector", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        assert_eq!(selector.fill, p.paper, "{label}: paper");
        assert_rect_inside_viewport(selector.rect, viewport, &label);
        assert_eq!(
            rt.find_by_role_in(&selector.path, "heading", strings::THEME)
                .expect("selector heading")
                .text_color,
            Some(p.ink),
            "{label}: heading ink"
        );
        assert!(
            a11y_card_checked(&rt, &preset.name, true),
            "{label}: active preset card checked"
        );
        assert_selector_elements_use_builtin_tokens(&rt.elements(), &label);
        assert_a11y_clean(&rt, &label);
    }
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::THEME).is_err());
    tap_button(&mut rt, strings::CLOSE);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());

    // Preview: document card tokens, code/tabs/fold custom blocks, math bitmap.
    open_card(&mut rt, "山间小记.md");
    for preset in &presets {
        let label = format!("{} {} ({}) preview", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        pump_until_elements(&mut rt, &format!("{label} math"), |elements| {
            elements.iter().any(|element| {
                !element.exiting
                    && element.role == "img"
                    && accessible_name_of(element).is_some_and(|name| name.contains("a^2"))
            })
        });
        assert_canvas_fill(&rt, &p, viewport, &label);
        let elements = rt.elements();
        assert_eq!(
            text_exact(&elements, "山间小记").text_color,
            Some(p.ink),
            "{label}: heading ink"
        );
        assert_eq!(
            text_containing(&elements, "清晨出发").text_color,
            Some(p.ink),
            "{label}: body ink"
        );
        assert_eq!(
            text_exact(&elements, "引用").text_color,
            Some(p.muted),
            "{label}: quote muted"
        );
        let code_text = elements
            .iter()
            .find(|element| {
                element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.starts_with("pub fn check(seatbelt: bool) {"))
            })
            .unwrap_or_else(|| panic!("{label}: code text missing"));
        assert_eq!(code_text.text_color, Some(p.code_ink), "{label}: code ink");
        let code_card = rt
            .find_by_role(
                "code",
                &strings::code_block_label("rust", Some("safety.rs")),
            )
            .unwrap_or_else(|err| panic!("{label}: code card: {err}"));
        assert_eq!(code_card.fill, p.code_bg, "{label}: code bg");
        assert_eq!(
            code_card.border_color,
            Some(p.code_highlight),
            "{label}: code border"
        );
        assert_eq!(
            text_exact(&elements, "rust").text_color,
            Some(p.code_muted),
            "{label}: code tag muted"
        );
        let equip = rt
            .find_by_role("tab", "装备")
            .unwrap_or_else(|err| panic!("{label}: selected tab: {err}"));
        assert_eq!(equip.fill, p.accent, "{label}: selected tab accent");
        assert_eq!(
            text_exact(&elements, "装备").text_color,
            Some(p.on_accent),
            "{label}: selected tab ink"
        );
        let food = rt
            .find_by_role("tab", "食物")
            .unwrap_or_else(|err| panic!("{label}: idle tab: {err}"));
        assert_eq!(food.fill, p.accent_surface, "{label}: idle tab surface");
        assert_eq!(
            text_exact(&elements, "食物").text_color,
            Some(p.accent),
            "{label}: idle tab accent text"
        );
        assert_eq!(
            text_exact(&elements, "营地规则").text_color,
            Some(p.ink),
            "{label}: fold summary ink"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }

    // Outline sheet.
    tap_button(&mut rt, strings::OUTLINE);
    for preset in &presets {
        let label = format!("{} {} ({}) outline", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let outline = rt
            .find_by_role("dialog", strings::OUTLINE)
            .expect("outline sheet");
        assert_eq!(outline.fill, p.paper, "{label}: paper");
        assert_rect_inside_viewport(outline.rect, viewport, &label);
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }
    press_escape(&mut rt);

    // Share sheet.
    tap_button(&mut rt, strings::SHARE);
    for preset in &presets {
        let label = format!("{} {} ({}) share", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let share = rt
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .expect("share sheet");
        assert_eq!(share.fill, p.paper, "{label}: paper");
        assert_rect_inside_viewport(share.rect, viewport, &label);
        assert_eq!(
            rt.find_by_role_in(&share.path, "heading", strings::SHARE_SHEET_TITLE)
                .expect("share title")
                .text_color,
            Some(p.ink),
            "{label}: title ink"
        );
        assert_eq!(
            text_exact(&rt.elements(), "山间小记.md").text_color,
            Some(p.muted),
            "{label}: filename muted"
        );
        let copy = rt
            .find_by_role("button", strings::COPY_MARKDOWN)
            .expect("copy markdown");
        assert_eq!(copy.fill, p.accent, "{label}: copy accent");
        assert_eq!(
            text_exact(&rt.elements(), strings::COPY_MARKDOWN).text_color,
            Some(p.on_accent),
            "{label}: copy label"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }

    // Copy success status notice keeps updating with every theme.
    tap_button(&mut rt, strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    for preset in &presets {
        let label = format!("{} {} ({}) notice", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let notice = rt
            .find_by_role("status", strings::COPIED_MARKDOWN)
            .expect("copy notice");
        assert_eq!(notice.fill, p.accent_surface, "{label}: fill");
        assert_eq!(notice.border_color, Some(p.accent), "{label}: border");
        assert_eq!(
            text_exact(&rt.elements(), strings::COPIED_MARKDOWN).text_color,
            Some(p.ink),
            "{label}: ink"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }

    // Share failure alert notice keeps updating with every theme.
    tap_button(&mut rt, strings::SHARE);
    tap_button(&mut rt, strings::SHARE_MARKDOWN);
    advance(&mut rt, 0.05);
    for preset in &presets {
        let label = format!("{} {} ({}) alert", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let alert = rt
            .find_by_role("alert", strings::SHARE_FAILED)
            .expect("share failure alert");
        assert_eq!(alert.fill, p.accent_surface, "{label}: fill");
        assert_eq!(alert.border_color, Some(p.accent), "{label}: border");
        assert_eq!(
            text_exact(&rt.elements(), strings::SHARE_FAILED).text_color,
            Some(p.ink),
            "{label}: ink"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }

    // Reading mode surface and exit action.
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    for preset in &presets {
        let label = format!("{} {} ({}) reading", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        assert_canvas_fill(&rt, &p, viewport, &label);
        let exit = rt
            .find_by_role("button", strings::READING_EXIT)
            .expect("reading exit");
        assert_eq!(exit.fill, p.accent, "{label}: exit accent");
        assert_eq!(
            text_exact(&rt.elements(), strings::READING_EXIT).text_color,
            Some(p.on_accent),
            "{label}: exit label"
        );
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.2);

    // Source editor and slash palette.
    tap_button(&mut rt, strings::SOURCE);
    advance(&mut rt, 0.2);
    for preset in &presets {
        let label = format!("{} {} ({}) editor", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        assert_canvas_fill(&rt, &p, viewport, &label);
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor");
        assert_eq!(editor.text_color, Some(p.ink), "{label}: ink");
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.35);
    for preset in &presets {
        let label = format!("{} {} ({}) palette", viewport_name, preset.name, preset.id);
        let p = preset.palette;
        apply_builtin_preset(&mut rt, preset);
        let palette = rt
            .find_by_role("dialog", strings::PALETTE_TITLE)
            .expect("slash palette");
        assert_eq!(palette.fill, p.paper, "{label}: paper");
        assert_rect_inside_viewport(palette.rect, viewport, &label);
        assert_elements_use_palette(&rt.elements(), &p, &label);
        assert_a11y_clean(&rt, &label);
    }
    press_escape(&mut rt);
    tap_button(&mut rt, strings::BACK);
    assert!(
        rt.find_by_role("heading", strings::LIB_TITLE).is_ok(),
        "back from editor returns to library"
    );
}
pub fn core_extension_doc() -> String {
    let (w, h) = (48u32, 32u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 255 / (w - 1)) as u8,
                (y * 255 / (h - 1)) as u8,
                110,
                255,
            ]);
        }
    }
    let png = rune::image::encode_png_rgba8(w, h, &rgba).expect("encode core image fixture");
    let data_url = format!(
        "data:image/png;base64,{}",
        amarkdown::images::encode_base64(&png)
    );
    format!(
        "# 核心扩展块\n\n[TOC]\n\n$$q$$\n\n## 表格\n\n| 名称 | 说明 |\n| --- | --- |\n| 项目一 | 内容一 |\n| 项目二 | 内容二 |\n\n## 数学\n\n行内公式 $a^2 + b^2 = c^2$。\n\n$$\na^2 + b^2 = c^2\n$$\n\n## 图片\n\n![核心示意]({data_url})\n\n![缺失图片](missing-photo.png)\n\n尾段正文。\n"
    )
}
pub fn assert_core_blocks_fit(
    rt: &mut rune::Runtime<State>,
    palette: &theme::StudyPalette,
    viewport: (f32, f32),
    label: &str,
) -> (f32, f32) {
    pump_until_elements(rt, &format!("{label} display math"), |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "img"
                && accessible_name_of(element).is_some_and(|name| name.contains("a^2 + b^2 = c^2"))
        })
    });
    assert_canvas_fill(rt, palette, viewport, label);
    let elements = rt.elements();
    let fits = |rect: [f32; 4], what: &str| {
        assert!(
            rect[0] >= -0.5 && rect[0] + rect[2] <= viewport.0 + 0.5,
            "{label}: {what} overflows viewport width {}: {rect:?}",
            viewport.0
        );
    };
    let table = elements
        .iter()
        .find(|element| !element.exiting && element.role == "table")
        .unwrap_or_else(|| panic!("{label}: missing rendered table"));
    assert!(
        table.rect[2] > 50.0 && table.rect[3] > 10.0,
        "{label}: table rect {:?}",
        table.rect
    );
    fits(table.rect, "table");
    for cell in ["名称", "说明", "项目一", "项目二"] {
        let text = elements
            .iter()
            .find(|element| !element.exiting && element.text.as_deref() == Some(cell))
            .unwrap_or_else(|| panic!("{label}: missing table cell {cell:?}"));
        assert_eq!(
            text.text_color,
            Some(palette.ink),
            "{label}: table cell {cell:?} ink"
        );
        fits(text.rect, &format!("table cell {cell:?}"));
    }
    let display_math = elements
        .iter()
        .find(|element| {
            !element.exiting
                && element.role == "img"
                && accessible_name_of(element).is_some_and(|name| name.contains("a^2 + b^2 = c^2"))
        })
        .unwrap_or_else(|| panic!("{label}: missing rendered display math"));
    assert!(
        display_math.rect[2] > 10.0 && display_math.rect[3] > 5.0,
        "{label}: display math rect {:?}",
        display_math.rect
    );
    fits(display_math.rect, "display math");
    let inline = elements
        .iter()
        .find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("行内公式"))
        })
        .unwrap_or_else(|| panic!("{label}: missing inline math paragraph"));
    assert_eq!(
        inline.text_color,
        Some(palette.ink),
        "{label}: inline paragraph ink"
    );
    fits(inline.rect, "inline math paragraph");
    assert!(
        inline
            .text
            .as_deref()
            .is_some_and(|text| text.contains("$a^2 + b^2 = c^2$")),
        "{label}: inline math source stays readable"
    );
    let inline_style = inline
        .text_style
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: inline math paragraph has a resolved text style"));
    assert!(
        inline_style.size > 0.0 && inline_style.line_height > 0.0,
        "{label}: inline math paragraph typography has positive extent: {} / {}",
        inline_style.size,
        inline_style.line_height
    );
    let picture = rt
        .find_by_role("image", "核心示意")
        .unwrap_or_else(|err| panic!("{label}: embedded image: {err}"));
    assert!(
        picture.rect[2] > 50.0 && picture.rect[3] > 20.0,
        "{label}: embedded image rect {:?}",
        picture.rect
    );
    fits(picture.rect, "embedded image");
    assert_eq!(picture.radius, 20.0, "{label}: embedded image radius");
    assert_eq!(
        picture.border_color,
        Some(palette.border),
        "{label}: embedded image border token"
    );
    let missing = rt
        .find_by_role("image", "缺失图片")
        .unwrap_or_else(|err| panic!("{label}: missing image placeholder: {err}"));
    assert!(
        missing.rect[3] > 8.0 && missing.rect[3] < 90.0,
        "{label}: placeholder rect {:?}",
        missing.rect
    );
    fits(missing.rect, "missing image placeholder");
    let missing_alt = elements
        .iter()
        .find(|element| !element.exiting && element.text.as_deref() == Some("缺失图片"))
        .unwrap_or_else(|| panic!("{label}: missing image placeholder alt text"));
    fits(missing_alt.rect, "missing image alt text");
    assert!(
        missing_alt.rect[0] >= missing.rect[0] - 1.0
            && missing_alt.rect[1] >= missing.rect[1] - 1.0
            && missing_alt.rect[0] + missing_alt.rect[2] <= missing.rect[0] + missing.rect[2] + 1.0
            && missing_alt.rect[1] + missing_alt.rect[3] <= missing.rect[1] + missing.rect[3] + 1.0,
        "{label}: missing image alt text stays inside its placeholder frame: alt={:?} frame={:?}",
        missing_alt.rect,
        missing.rect
    );
    let toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .unwrap_or_else(|err| panic!("{label}: TOC list: {err}"));
    assert!(toc.rect[3] > 10.0, "{label}: TOC list rect {:?}", toc.rect);
    fits(toc.rect, "TOC list");
    for heading in ["核心扩展块", "表格", "数学", "图片"] {
        let entry = rt
            .find_by_role_in(&toc.path, "button", heading)
            .unwrap_or_else(|err| panic!("{label}: TOC entry {heading:?}: {err}"));
        assert!(entry.focusable, "{label}: TOC entry {heading:?} focusable");
        fits(entry.rect, &format!("TOC entry {heading:?}"));
    }
    let toc_edit = rt
        .find_by_role("button", strings::TOC_EDIT)
        .unwrap_or_else(|err| panic!("{label}: TOC edit entry: {err}"));
    assert!(toc_edit.focusable, "{label}: TOC edit entry focusable");
    assert_eq!(toc_edit.help.as_deref(), Some(strings::TOC_EDIT_HELP));
    fits(toc_edit.rect, "TOC edit entry");
    assert_elements_use_palette(&elements, palette, label);
    assert_a11y_clean(rt, label);
    (inline_style.size, inline_style.line_height)
}
pub fn core_custom_themes() -> Vec<theme::CustomTheme> {
    let mut light = theme::StudyPalette::for_theme(false);
    light.canvas = color("#eef2f5");
    light.paper = color("#fbfcfd");
    light.border = color("#c7d4ce");
    light.accent = color("#0f6b52");
    light.accent_surface = color("#dcebe5");
    let light = theme::CustomTheme::new(
        "custom:t12-light",
        "核心浅色",
        theme::ThemeCategory::Light,
        light,
        theme::ThemeSyntaxPalette::from_kit(&theme::study_kit(false)),
    );
    let mut dark = theme::StudyPalette::for_theme(true);
    dark.canvas = color("#10161b");
    dark.paper = color("#151e25");
    dark.border = color("#26333d");
    dark.accent = color("#4cc9a5");
    dark.accent_surface = color("#1d3a34");
    let dark = theme::CustomTheme::new(
        "custom:t12-dark",
        "核心深色",
        theme::ThemeCategory::Dark,
        dark,
        theme::ThemeSyntaxPalette::from_kit(&theme::study_kit(true)),
    );
    vec![light, dark]
}
pub const BLOCKS_DOC: &str = r#"# 书房区块

行内 `code`、[链接](https://example.com) 与**粗体**。

<!-- tabs -->
# | 装备
- 帐篷
- 头灯

# | 食物
- 面包
<!-- /tabs -->

<!-- fold -->
## 营地夜里只有 8℃，多带一件抓绒；营地 17:30 后停止入场。

- 头灯备用电池
<!-- /fold -->

```rust title="safety.rs" {2}
pub fn check(seatbelt: bool) {
    let ready = seatbelt && true;
    println!("{}", ready);
}
```

> 夜里好读。
"#;
pub fn j_f64(element: &Json, field: &str) -> Option<f64> {
    element.get(field).and_then(Json::as_f64)
}
pub fn j_rect_contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    let eps = 1.0;
    inner[0] >= outer[0] - eps
        && inner[1] >= outer[1] - eps
        && inner[0] + inner[2] <= outer[0] + outer[2] + eps
        && inner[1] + inner[3] <= outer[1] + outer[3] + eps
}
pub fn parse_hex_rgb(hex_color: &str) -> Option<[u8; 3]> {
    let h = hex_color.strip_prefix('#')?;
    if h.len() < 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&h[0..2], 16).ok()?,
        u8::from_str_radix(&h[2..4], 16).ok()?,
        u8::from_str_radix(&h[4..6], 16).ok()?,
    ])
}
pub fn srgb_luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}
pub fn contrast_rgb(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (srgb_luminance(a), srgb_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}
pub fn palette_hexes(p: &theme::StudyPalette) -> Vec<String> {
    [
        p.canvas,
        p.paper,
        p.ink,
        p.muted,
        p.border,
        p.accent,
        p.accent_surface,
        p.on_accent,
        p.code_bg,
        p.code_ink,
        p.code_muted,
        p.code_highlight,
        p.diff_removed,
    ]
    .into_iter()
    .map(|c| c.hex())
    .collect()
}
pub fn assert_palette_only(elements: &[Json], p: &theme::StudyPalette, label: &str) {
    let allowed = palette_hexes(p);
    for element in elements {
        for field in ["fill", "color", "borderColor"] {
            let Some(value) = j_str(element, field) else {
                continue;
            };
            if value == "#00000000" {
                continue;
            }
            assert!(
                allowed.iter().any(|token| token == value),
                "{label}: {field} {value} on {:?} (key {:?}) is not a token of the resolved theme palette",
                j_str(element, "path"),
                j_str(element, "key")
            );
        }
    }
}
pub fn audit_rendered_png_and_tree(
    png_path: &Path,
    tree: &Json,
    p: &theme::StudyPalette,
    label: &str,
    study_theme: bool,
    expected_size: (u32, u32),
) -> (usize, usize, f64) {
    let (width, height, rgba) = png_rgba(png_path);
    assert_eq!(
        (width, height),
        expected_size,
        "{label}: rendered PNG dimensions differ from the scene size"
    );
    let canvas = parse_hex_rgb(&p.canvas.hex()).expect("canvas colour hex");
    assert_eq!(
        rgba.get(0..4),
        Some(&[canvas[0], canvas[1], canvas[2], 255][..]),
        "{label}: top-left rendered pixel is the resolved canvas colour"
    );
    let paper = parse_hex_rgb(&p.paper.hex()).expect("paper colour hex");
    let accent = parse_hex_rgb(&p.accent.hex()).expect("accent colour hex");
    let (mut saw_paper, mut saw_accent) = (false, false);
    for pixel in rgba.as_chunks::<4>().0 {
        let rgb = [pixel[0], pixel[1], pixel[2]];
        saw_paper |= rgb == paper;
        saw_accent |= rgb == accent;
        if saw_paper && saw_accent {
            break;
        }
    }
    assert!(
        saw_paper,
        "{label}: rendered PNG contains no resolved paper-colour pixels"
    );
    assert!(
        saw_accent,
        "{label}: rendered PNG contains no resolved accent-colour pixels"
    );
    let elements = tree_elements(tree);
    let mut fill_by_path: HashMap<String, String> = HashMap::new();
    for element in elements {
        if let (Some(path), Some(fill)) = (j_str(element, "path"), j_str(element, "fill"))
            && fill != "#00000000"
            && fill.ends_with("ff")
        {
            fill_by_path.insert(path.to_owned(), fill.to_owned());
        }
    }
    let canvas_hex = p.canvas.hex();
    let muted_hex = p.muted.hex();
    let code_muted_hex = p.code_muted.hex();
    let mut text_count = 0usize;
    let mut border_count = 0usize;
    let mut min_rendered = f64::INFINITY;

    for element in elements {
        let Some(rect) = element.get("rect").map(|_| j_rect(element)) else {
            continue;
        };
        if rect[2] <= 0.0 || rect[3] <= 0.0 {
            continue;
        }
        let x0 = rect[0].floor().max(0.0) as usize;
        let y0 = rect[1].floor().max(0.0) as usize;
        let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
        let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let visible = ((x1 - x0) * (y1 - y0)) as f64;
        if visible / (rect[2] * rect[3]).max(1.0) < 0.5 {
            continue;
        }

        if let Some(color_hex) = j_str(element, "color") {
            let text = j_str(element, "text").unwrap_or("");
            let opacity = j_f64(element, "opacity").unwrap_or(1.0);
            if text.trim().is_empty() || opacity < 0.99 {
                continue;
            }
            let fg = parse_hex_rgb(color_hex).expect("text colour hex");
            let mut counts: HashMap<[u8; 3], usize> = HashMap::new();
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * width as usize + x) * 4;
                    let px = [rgba[i], rgba[i + 1], rgba[i + 2]];
                    *counts.entry(px).or_default() += 1;
                }
            }
            let mode = counts
                .iter()
                .max_by_key(|(pixel, count)| (**count, std::cmp::Reverse(**pixel)))
                .map(|(pixel, _)| *pixel)
                .expect("non-empty text rect");
            let style = element.get("textStyle");
            let size = style
                .and_then(|s| s.get("size"))
                .and_then(Json::as_f64)
                .unwrap_or(14.0);
            let weight = style
                .and_then(|s| s.get("weight"))
                .and_then(Json::as_f64)
                .unwrap_or(400.0);
            let secondary = color_hex == muted_hex || color_hex == code_muted_hex;
            let large = size >= 18.0 || (size >= 14.0 && weight >= 700.0);
            let min_declared = if secondary || large { 3.0 } else { 4.5 };
            let declared = contrast_rgb(fg, mode);
            assert!(
                declared + 0.02 >= min_declared,
                "{label}: text {text:?} on {:?} (key {:?}) declared contrast {declared:.2} < {min_declared:.1} (ink {color_hex}, bg #{:02x}{:02x}{:02x})",
                j_str(element, "path"),
                j_str(element, "key"),
                mode[0],
                mode[1],
                mode[2]
            );
            let rendered = counts
                .keys()
                .map(|px| contrast_rgb(*px, mode))
                .fold(0.0f64, f64::max);
            // Study keeps the original strict rendered-glyph floor. For upstream themes,
            // anti-aliased thin glyphs at the 3:1/4.5:1 declared floor cannot reach full ink
            // coverage; require 2.0:1 and record the measured worst case in the audit report.
            let required = if study_theme { 2.95 } else { 2.0 };
            assert!(
                rendered >= required,
                "{label}: rendered text {text:?} on {:?} reaches only {rendered:.2}:1 contrast against its dominant background (declared {declared:.2}:1, required {required:.2}:1)",
                j_str(element, "path")
            );
            min_rendered = min_rendered.min(rendered);
            text_count += 1;
        }

        if let Some(border_hex) = j_str(element, "borderColor") {
            let border = parse_hex_rgb(border_hex).expect("border colour hex");
            let mut background_hex: Option<String> = None;
            let own_fill =
                j_str(element, "fill").filter(|f| *f != "#00000000" && f.ends_with("ff"));
            if let Some(fill) = own_fill {
                background_hex = Some(fill.to_owned());
            } else if let Some(path) = j_str(element, "path") {
                let mut cursor = path;
                while let Some(idx) = cursor.rfind('/') {
                    cursor = &cursor[..idx];
                    if let Some(fill) = fill_by_path.get(cursor) {
                        background_hex = Some(fill.clone());
                        break;
                    }
                }
            }
            let bg_hex = background_hex.unwrap_or_else(|| canvas_hex.clone());
            let bg = parse_hex_rgb(&bg_hex).expect("background hex");
            let ratio = contrast_rgb(border, bg);
            assert!(
                ratio >= 1.2,
                "{label}: border {border_hex} on {bg_hex} (key {:?}) contrast {ratio:.2} < 1.2",
                j_str(element, "key")
            );
            border_count += 1;
        }
    }
    (text_count, border_count, min_rendered)
}
pub fn assert_scene_colors(scene: &str, elements: &[Json], p: &theme::StudyPalette, label: &str) {
    let canvas = p.canvas.hex();
    let paper = p.paper.hex();
    let ink = p.ink.hex();
    let muted = p.muted.hex();
    let border = p.border.hex();
    let accent = p.accent.hex();
    let accent_surface = p.accent_surface.hex();
    let on_accent = p.on_accent.hex();
    let code_bg = p.code_bg.hex();
    let code_ink = p.code_ink.hex();
    let code_muted = p.code_muted.hex();
    let code_highlight = p.code_highlight.hex();
    let diff_removed = p.diff_removed.hex();

    assert_eq!(
        j_str(j_by_key(elements, "app"), "fill"),
        Some(canvas.as_str()),
        "{label}: canvas fill"
    );
    match scene {
        "library" => {
            assert_eq!(
                j_str(j_by_key(elements, "library-title"), "color"),
                Some(ink.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "library-path-pill"), "fill"),
                Some(accent_surface.as_str())
            );
            let card = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("button")
                        && j_str(element, "label") == Some("preview.md")
                })
                .expect("preview.md card in library snapshot");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
            let new_button = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("button")
                        && j_str(element, "label") == Some(strings::NEW)
                })
                .expect("new button in library snapshot");
            assert_eq!(j_str(new_button, "fill"), Some(accent.as_str()));
            let search_input = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("textbox")
                        && j_str(element, "label") == Some(strings::SEARCH_NOTES)
                })
                .expect("search textbox in library snapshot");
            let search = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("group")
                        && j_rect_contains(j_rect(element), j_rect(search_input))
                        && j_str(element, "fill") == Some(paper.as_str())
                })
                .expect("search field surface in library snapshot");
            assert_eq!(j_str(search, "borderColor"), Some(border.as_str()));
            let toggle = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("button")
                        && j_str(element, "label") == Some(&strings::collapse_folder("旅行"))
                })
                .expect("folder toggle in library snapshot");
            assert_eq!(j_str(toggle, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(toggle, "borderColor"), Some(border.as_str()));
            let action = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("button")
                        && j_str(element, "label") == Some(&strings::action_label("旅行"))
                })
                .expect("folder action in library snapshot");
            assert_eq!(j_str(action, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(action, "borderColor"), Some(border.as_str()));
        }
        "preview" => {
            let card = j_by_key(elements, "preview-card");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
            let h1 = j_text(elements, "山间小记");
            assert_eq!(j_str(h1, "color"), Some(ink.as_str()));
            let rust = elements
                .iter()
                .find(|element| {
                    j_str(element, "text").is_some_and(|text| text.starts_with("fn main() {"))
                })
                .expect("rust code text");
            assert_eq!(j_str(rust, "color"), Some(code_ink.as_str()));
            let code_panel = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("code")
                        && j_str(element, "fill") == Some(code_bg.as_str())
                        && j_rect_contains(j_rect(element), j_rect(rust))
                })
                .expect("built-in code panel in snapshot");
            assert_eq!(j_str(code_panel, "role"), Some("code"));
            assert!(
                elements
                    .iter()
                    .any(|element| j_str(element, "fill") == Some(diff_removed.as_str())),
                "{label}: removed diff row tint"
            );
            assert!(
                elements
                    .iter()
                    .any(|element| j_str(element, "fill") == Some(code_highlight.as_str())),
                "{label}: added/highlight row tint"
            );
            assert_eq!(
                j_str(j_text(elements, "丢失的风景"), "color"),
                Some(ink.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "save-status-text"), "color"),
                Some(muted.as_str())
            );
        }
        "edit-palette" => {
            let card = j_by_key(elements, "editor-card");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
            let palette = j_by_key(elements, "slash-palette-content");
            assert_eq!(j_str(palette, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(palette, "borderColor"), Some(border.as_str()));
            assert_eq!(
                j_str(j_by_key(elements, "preview-fab"), "fill"),
                Some(accent.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "palette-title"), "color"),
                Some(muted.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "palette-name-tabs"), "color"),
                Some(ink.as_str())
            );
        }
        "blocks" => {
            assert_eq!(
                j_str(j_by_key(elements, "tabs-tab-0-0"), "fill"),
                Some(accent.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "装备"), "color"),
                Some(on_accent.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "tabs-tab-0-1"), "fill"),
                Some(accent_surface.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "食物"), "color"),
                Some(accent.as_str())
            );
            let panel = j_by_key(elements, "tabs-panel-0");
            assert_eq!(j_str(panel, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(panel, "borderColor"), Some(border.as_str()));
            let fold = j_by_key_prefix(elements, "fold-block-");
            assert_eq!(j_str(fold, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(fold, "borderColor"), Some(border.as_str()));
            assert_eq!(
                j_str(j_by_key_prefix(elements, "fold-summary-"), "color"),
                Some(ink.as_str())
            );
            let code_card = j_by_key_prefix(elements, "code-block-");
            assert_eq!(j_str(code_card, "fill"), Some(code_bg.as_str()));
            assert_eq!(
                j_str(code_card, "borderColor"),
                Some(code_highlight.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "safety.rs"), "color"),
                Some(code_ink.as_str())
            );
            let tag = j_by_key_prefix(elements, "code-lang-");
            assert_eq!(j_str(tag, "borderColor"), Some(code_highlight.as_str()));
            let tag_text = elements
                .iter()
                .find(|element| {
                    j_str(element, "text") == Some("rust")
                        && j_str(element, "path").is_some_and(|path| {
                            j_str(tag, "path")
                                .is_some_and(|tag_path| path.starts_with(&format!("{tag_path}/")))
                        })
                })
                .expect("language tag text");
            assert_eq!(j_str(tag_text, "color"), Some(code_muted.as_str()));
            assert!(
                elements.iter().any(|element| {
                    j_str(element, "key").is_some_and(|key| key.starts_with("code-line-"))
                        && j_str(element, "fill") == Some(code_highlight.as_str())
                }),
                "{label}: enhanced code highlighted line"
            );
        }
        other => panic!("unknown snapshot scene {other:?}"),
    }
}
pub const SNAPSHOT_SCENES: [&str; 4] = ["library", "preview", "edit-palette", "blocks"];
pub fn snapshot_baseline_path(preset: &theme::ThemePreset, scene: &str) -> PathBuf {
    if preset.id == theme::STUDY_LIGHT_ID {
        PathBuf::from(format!("light-{scene}.png"))
    } else if preset.id == theme::STUDY_DARK_ID {
        PathBuf::from(format!("dark-{scene}.png"))
    } else {
        PathBuf::from("upstream")
            .join(preset.category.as_str())
            .join(&preset.id)
            .join(format!("{scene}.png"))
    }
}
pub fn snapshot_args(scene: &str, dark: bool) -> Vec<&'static str> {
    let theme = if dark { "dark" } else { "light" };
    match scene {
        "library" => vec!["--size", "390x844", "--scale", "1", "--theme", theme],
        "preview" => vec!["--size", "390x1420", "--scale", "1", "--theme", theme],
        "edit-palette" => vec![
            "--size", "390x844", "--scale", "1", "--theme", theme, "--at", "1.3",
        ],
        "blocks" => vec!["--size", "390x700", "--scale", "1", "--theme", theme],
        other => panic!("unknown snapshot scene {other}"),
    }
}
pub fn collect_relative_pngs(root: &Path, dir: &Path, out: &mut BTreeSet<PathBuf>) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read snapshot directory {}: {err}", dir.display()));
    for entry in entries {
        let path = entry.expect("snapshot directory entry").path();
        if path.is_dir() {
            collect_relative_pngs(root, &path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("png") {
            out.insert(
                path.strip_prefix(root)
                    .expect("snapshot path under baseline dir")
                    .to_path_buf(),
            );
        }
    }
}
pub fn assert_snapshot_tree(baseline_dir: &Path, expected: &BTreeSet<PathBuf>) {
    let mut actual = BTreeSet::new();
    collect_relative_pngs(baseline_dir, baseline_dir, &mut actual);
    assert_eq!(
        &actual,
        expected,
        "tests/snapshots/theme PNG tree must contain exactly the {} expected golden baselines",
        expected.len()
    );
}
pub fn theme_toggle_words(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "theme",
        "dark",
        "light",
        "appearance",
        "主题",
        "明暗",
        "浅色",
        "深色",
        "暗色",
        "夜间",
        "日间",
        "跟随系统",
    ]
    .iter()
    .any(|word| lower.contains(word))
}
pub fn is_theme_entry_button(element: &ElementInfo) -> bool {
    element.role == "button"
        && element.accessible_name.as_deref() == Some(strings::THEME)
        && element.help.as_deref() == Some(strings::SETTINGS_THEME_HELP)
}
pub fn assert_no_theme_toggle(elements: &[ElementInfo]) {
    for element in elements {
        if is_theme_entry_button(element) {
            continue;
        }
        for value in [
            element.key.as_deref(),
            element.label.as_deref(),
            element.accessible_name.as_deref(),
            element.test_id.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                !theme_toggle_words(value),
                "found theme-toggle-like control text {value:?} on {:?}",
                element.path
            );
        }
        assert!(
            !matches!(element.role, "switch" | "checkbox" | "radio"),
            "unexpected toggle-like control {:?} {:?}",
            element.role,
            element.key
        );
    }
}
pub fn contrast(a: rune::Color, b: rune::Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}
pub fn assert_contrast(label: &str, fg: rune::Color, bg: rune::Color, min: f32) {
    let ratio = contrast(fg, bg);
    if std::env::var_os("AMARKDOWN_THEME_AUDIT_REPORT").is_some() {
        eprintln!("{label}: {ratio:.2} (min {min:.1})");
    }
    assert!(
        ratio >= min,
        "{label}: WCAG contrast {ratio:.2} < required {min:.1} ({fg:?} on {bg:?})"
    );
}
pub const SYNTAX_KINDS: [Syntax; 17] = [
    Syntax::Keyword,
    Syntax::String,
    Syntax::Number,
    Syntax::Comment,
    Syntax::Type,
    Syntax::Function,
    Syntax::Property,
    Syntax::Punctuation,
    Syntax::Inserted,
    Syntax::Deleted,
    Syntax::Parameter,
    Syntax::Heading,
    Syntax::Link,
    Syntax::Operator,
    Syntax::Regex,
    Syntax::Attribute,
    Syntax::Variable,
];
pub fn descendant_with(
    elements: &[ElementInfo],
    parent: &ElementInfo,
    pred: impl Fn(&ElementInfo) -> bool,
) -> Option<ElementInfo> {
    let prefix = format!("{}/", parent.path);
    elements
        .iter()
        .find(|element| !element.exiting && element.path.starts_with(&prefix) && pred(element))
        .cloned()
}
pub fn element_text_in<'a>(
    elements: &'a [ElementInfo],
    parent: &ElementInfo,
    exact: &str,
) -> &'a ElementInfo {
    let prefix = format!("{}/", parent.path);
    elements
        .iter()
        .find(|element| {
            !element.exiting
                && element.path.starts_with(&prefix)
                && element.text.as_deref() == Some(exact)
        })
        .unwrap_or_else(|| panic!("no descendant text {exact:?} inside {:?}", parent.key))
}
