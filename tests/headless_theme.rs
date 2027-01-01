//! Ticket 10 acceptance tests: AMarkdown follows the system light/dark appearance through the
//! real Rune app seam (element tree, runtime appearance switches and rendered PNG snapshots).

mod common;

use common::*;

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use amarkdown::files::LocalDir;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::settings::{
    AppearanceMode, FontSize, KEY_CUSTOM_THEMES, MemorySettings, SettingsStore,
};
use amarkdown::{State, strings, theme};
use rune::ElementInfo;
use rune_json::Value as Json;
use rune_kit::syntax::Syntax;

/// The two full-matrix theme tests are CPU-heavy and the surface test waits on a background
/// math rasterizer; run them one at a time so cargo's parallel test threads do not starve it.
static THEME_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_theme_tests() -> std::sync::MutexGuard<'static, ()> {
    THEME_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn dark_library_uses_dark_study_palette() {
    let _guard = lock_theme_tests();
    let p = theme::StudyPalette::dark();
    let rt = launch_theme(&fixtures_dir(), true);
    let elements = rt.elements();

    // Canvas, title ink, path pill and folder cards all come from the dark Study palette.
    assert_eq!(
        by_key(&elements, "app").fill,
        color("#0c120f"),
        "dark canvas"
    );
    assert_eq!(
        text_exact(&elements, "我的笔记").text_color,
        Some(color("#e9f1eb")),
        "title ink"
    );
    assert_eq!(
        by_key(&elements, "library-path-pill").fill,
        color("#173329"),
        "accent surface"
    );
    assert_eq!(
        text_exact(&elements, "设备 · 我的笔记").text_color,
        Some(color("#45c092")),
        "accent text on pill"
    );

    let card = rt.find_by_role("button", "preview.md").expect("file card");
    assert_eq!(card.fill, color("#111914"), "dark paper card");
    assert_eq!(
        card.border_color,
        Some(color("#22312a")),
        "dark hairline border"
    );

    // Primary 新建 round button: accent fill with on-accent ink plus icon.
    let new_button = elements
        .iter()
        .find(|element| {
            element.role == "button" && element.accessible_name.as_deref() == Some(strings::NEW)
        })
        .expect("new button");
    assert_eq!(new_button.fill, p.accent, "primary accent fill");
    let new_icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", new_button.path))
        })
        .expect("new icon");
    assert_eq!(new_icon.text_color, Some(p.on_accent), "on-accent icon ink");

    // Search field: dark paper surface + hairline border over the canvas, ink input text.
    let search_input = rt
        .find_by_role("textbox", strings::SEARCH_NOTES)
        .expect("search textbox");
    let search_field = elements
        .iter()
        .find(|element| {
            element.role == "group"
                && element.fill == p.paper
                && element.border_color == Some(p.border)
                && search_input.path.starts_with(&format!("{}/", element.path))
        })
        .expect("search field surface containing the search input");
    assert_eq!(search_field.fill, p.paper, "search paper");
    assert_eq!(
        search_field.border_color,
        Some(p.border),
        "search hairline border"
    );
    assert_eq!(search_input.text_color, Some(p.ink), "search input ink");

    let count = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.ends_with("个文件"))
        })
        .expect("folder file count");
    assert_eq!(count.text_color, Some(color("#93a49b")), "muted secondary");
}

#[test]
fn dark_preview_uses_dark_study_palette() {
    let _guard = lock_theme_tests();
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    let elements = rt.elements();

    // Dark canvas, dark paper card and hairline border.
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    let card = by_key(&elements, "preview-card");
    assert_eq!(card.fill, color("#111914"), "dark paper card");
    assert_eq!(
        card.border_color,
        Some(color("#22312a")),
        "dark hairline border"
    );
    for name in [strings::BACK, strings::READING, strings::OUTLINE] {
        let button = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("dark preview button {name}: {err}"));
        assert_eq!(button.fill, color("#111914"));
        assert_eq!(button.border_color, Some(color("#22312a")));
    }

    // Body ink, muted blockquote, accent quote rule.
    assert_eq!(
        text_exact(&elements, "山间小记").text_color,
        Some(color("#e9f1eb"))
    );
    let paragraph = text_containing(&elements, "清晨的雾还没散");
    assert_eq!(paragraph.text_color, Some(color("#e9f1eb")));
    assert_eq!(
        text_exact(&elements, "山路不赶人，慢慢走就好。").text_color,
        Some(color("#93a49b"))
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#45c092") && element.rect[2] >= 2.0),
        "dark accent quote rule / accent fills"
    );

    // Built-in code and diff panels follow the dark code tokens.
    let rust = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("fn main() {"))
        })
        .expect("rust code text");
    assert_eq!(rust.text_color, Some(color("#dfece3")));
    // Wrapped built-in code keeps Rune's language group wrapper (role=group, transparent)
    // around the filled role=code card; diff fences are a single role=code panel. Exactly those
    // two filled code panels use the dark code background.
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "code"
                && element.fill == color("#0a100d")
                && element.rect[2] > 100.0
        })
        .collect();
    assert_eq!(
        panels.len(),
        2,
        "rust and diff role=code panels use dark #0a100d"
    );
    let rust_panel = panels
        .iter()
        .find(|panel| {
            elements.iter().any(|text| {
                !text.exiting
                    && text
                        .text
                        .as_deref()
                        .is_some_and(|t| t.starts_with("fn main() {"))
                    && text.path.starts_with(&format!("{}/", panel.path))
            })
        })
        .expect("rust role=code panel contains the highlighted code");
    assert_eq!(rust_panel.border_color, Some(color("#17362b")));
    let diff_panel = panels
        .iter()
        .find(|panel| {
            elements.iter().any(|text| {
                !text.exiting
                    && text.text.as_deref() == Some("- tent: 1.2 kg")
                    && text.path.starts_with(&format!("{}/", panel.path))
            })
        })
        .expect("diff role=code panel contains the diff lines");
    assert_eq!(diff_panel.border_color, Some(color("#17362b")));
    let rust_group = rt
        .find_by_role("group", "rust")
        .expect("wrapped built-in code keeps its language group wrapper");
    assert!(
        rust_panel
            .path
            .starts_with(&format!("{}/", rust_group.path)),
        "rust code panel sits inside its language group: panel={} group={}",
        rust_panel.path,
        rust_group.path
    );
    assert_eq!(rust_group.fill, color("#00000000"));
    for line in ["- tent: 1.2 kg", "+ tent: 0.9 kg", "+ stakes: 4"] {
        assert_eq!(
            text_exact(&elements, line).text_color,
            Some(color("#dfece3"))
        );
    }
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#33201d")),
        "dark removed diff row tint"
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#17362b")),
        "dark added / highlight row tint"
    );

    // Images fill the content width with a 20pt radius and the dark hairline border token.
    let card = by_key(&elements, "preview-card");
    let picture = elements
        .iter()
        .find(|element| element.role == "image" && element.label.as_deref() == Some("营地示意"))
        .expect("embedded dark-theme picture");
    assert!(
        picture.rect[2] > 300.0 && picture.rect[2] <= card.rect[2] - 30.0,
        "dark picture spans card content width: {:?} in {:?}",
        picture.rect,
        card.rect
    );
    assert_eq!(picture.radius, 20.0, "dark image radius");
    assert_eq!(
        picture.border_color,
        Some(color("#22312a")),
        "dark image hairline border uses the dark border token"
    );

    // Missing / corrupt images keep readable dark ink on the dark paper.
    for alt in ["丢失的风景", "损坏的图片"] {
        assert_eq!(
            text_exact(&elements, alt).text_color,
            Some(color("#e9f1eb"))
        );
    }

    // Table cells use dark ink; table frame uses the dark hairline border.
    let table = elements
        .iter()
        .find(|element| element.role == "table")
        .expect("table");
    assert!(
        table.fill == color("#111914") || table.fill == color("#00000000"),
        "table sits on paper without a light-only fill: {:?}",
        table.fill
    );
    for cell in ["日期", "第一天", "120 元"] {
        assert_eq!(
            text_exact(&elements, cell).text_color,
            Some(color("#e9f1eb"))
        );
    }
    assert_eq!(
        by_key(&elements, "save-status-text").text_color,
        Some(color("#93a49b")),
        "dark autosave status text"
    );
}

#[test]
fn dark_folder_gate_and_library_extra_states_follow_dark_palette() {
    let _guard = lock_theme_tests();
    // First-run onboarding and revoked-folder prompt.
    for (folder_state, key, title) in [
        (
            FolderState::Unselected,
            "folder-onboarding",
            amarkdown::strings::ONBOARD_TITLE,
        ),
        (
            FolderState::Revoked,
            "folder-revoked",
            amarkdown::strings::REVOKED_TITLE,
        ),
    ] {
        let (backend, _) = TestBackend::new(&fixtures_dir(), folder_state);
        let state = State::with_root(NotesRoot::new(backend));
        let rt = launch_state(state, true);
        let elements = rt.elements();
        assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
        assert!(
            elements
                .iter()
                .any(|element| element.key.as_deref() == Some(key))
        );
        assert_eq!(
            text_exact(&elements, title).text_color,
            Some(color("#e9f1eb"))
        );
        let pick = by_key(&elements, "pick-folder");
        assert_eq!(pick.fill, color("#45c092"), "accent action fill");
        let pick_text = elements
            .iter()
            .find(|element| {
                element.text.as_deref()
                    == Some(if folder_state == FolderState::Unselected {
                        amarkdown::strings::PICK_FOLDER
                    } else {
                        amarkdown::strings::RESELECT_FOLDER
                    })
            })
            .expect("action button text");
        assert_eq!(pick_text.text_color, Some(color("#06150f")));
        assert!(
            elements
                .iter()
                .any(|element| element.fill == color("#173329")),
            "dark accent surface icon square"
        );
    }

    // Empty library.
    let empty = TempRoot::new("empty");
    let rt = launch_theme(empty.path(), true);
    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .any(|element| element.key.as_deref() == Some("library-empty"))
    );
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_EMPTY_TITLE).text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_EMPTY_BODY).text_color,
        Some(color("#93a49b"))
    );

    // Root listing error state.
    let missing = std::env::temp_dir().join(format!(
        "amarkdown-theme-missing-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&missing);
    let rt = launch_theme(&missing, true);
    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .any(|element| element.key.as_deref() == Some("library-error-state"))
    );
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_ERROR_TITLE).text_color,
        Some(color("#e9f1eb"))
    );
    let retry = by_key(&elements, "library-retry");
    assert_eq!(retry.fill, color("#45c092"));
    let retry_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::RETRY)
                && element.path.starts_with(&format!("{}/", retry.path))
        })
        .expect("retry text");
    assert_eq!(retry_text.text_color, Some(color("#06150f")));

    // Current-file marker + open-error banner on the dark library.
    let root = TempRoot::new("dark-library-banner");
    root.copy_fixture("preview.md");
    root.file("missing.md", "# 即将消失\n\n正文。\n");
    let mut rt = launch_theme(root.path(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click("nav-back");
    pump(&mut rt);
    let elements = rt.elements();
    let card = rt
        .find_by_role("button", "preview.md")
        .expect("current card");
    assert_eq!(
        card.border_color,
        Some(color("#45c092")),
        "current card accent border"
    );
    let check = elements
        .iter()
        .find(|element| {
            element.role == "image"
                && element.label.as_deref() == Some(amarkdown::strings::CURRENT_FILE)
        })
        .expect("current file check dot");
    assert_eq!(check.fill, color("#45c092"));
    let check_icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", check.path))
        })
        .expect("check icon");
    assert_eq!(check_icon.text_color, Some(color("#06150f")));

    // Trigger the banner through a real open failure: the listed note vanishes before the tap.
    std::fs::remove_file(root.path().join("missing.md")).expect("remove listed note");
    rt.click_by_role("button", "missing.md");
    pump(&mut rt);
    let elements = rt.elements();
    let banner = by_key(&elements, "library-error");
    assert_eq!(banner.fill, color("#111914"));
    assert_eq!(banner.border_color, Some(color("#45c092")));
    let dismiss = by_key(&elements, "library-error-dismiss");
    assert_eq!(dismiss.fill, color("#173329"));
    let dismiss_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::DISMISS)
                && element.path.starts_with(&format!("{}/", dismiss.path))
        })
        .expect("dismiss text");
    assert_eq!(dismiss_text.text_color, Some(color("#45c092")));
}

#[test]
fn dark_tabs_fold_and_enhanced_code_blocks_follow_dark_palette() {
    let _guard = lock_theme_tests();
    // Content tabs: accent selected pill, accent-surface idle pills, dark paper panel.
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "tabs.md");
    pump(&mut rt);
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "tabs-tab-0-0").fill, color("#45c092"));
    assert_eq!(
        text_exact(&elements, "装备").text_color,
        Some(color("#06150f"))
    );
    assert_eq!(by_key(&elements, "tabs-tab-0-1").fill, color("#173329"));
    assert_eq!(
        text_exact(&elements, "食物").text_color,
        Some(color("#45c092"))
    );
    let panel = by_key(&elements, "tabs-panel-0");
    assert_eq!(panel.fill, color("#111914"));
    assert_eq!(panel.border_color, Some(color("#22312a")));
    assert_eq!(
        text_exact(&elements, "帐篷 ×1").text_color,
        Some(color("#e9f1eb"))
    );

    // Fold block: dark paper card, accent-surface icon square, ink summary and expanded body.
    rt.click("nav-back");
    pump(&mut rt);
    rt.click_by_role("button", "fold.md");
    pump(&mut rt);
    let elements = rt.elements();
    let fold = by_key(&elements, "fold-block-0");
    assert_eq!(fold.fill, color("#111914"));
    assert_eq!(fold.border_color, Some(color("#22312a")));
    let icon = by_key(&elements, "fold-icon-0");
    assert_eq!(icon.fill, color("#173329"));
    let summary = by_key(&elements, "fold-summary-0");
    assert_eq!(summary.text_color, Some(color("#e9f1eb")));
    rt.click("fold-toggle-0");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(elements.iter().any(|element| {
        element
            .key
            .as_deref()
            .is_some_and(|key| key.starts_with("fold-body-"))
    }));
    let body_text = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.contains("营地规则"))
        })
        .expect("expanded fold body");
    assert_eq!(body_text.text_color, Some(color("#e9f1eb")));

    // Enhanced code block: dark code card, code ink header, muted tag, dark highlight row.
    rt.click("nav-back");
    pump(&mut rt);
    rt.click_by_role("button", "code-block-titled.md");
    pump(&mut rt);
    let elements = rt.elements();
    let card = by_key(&elements, "code-block-0");
    assert_eq!(card.fill, color("#0a100d"));
    assert_eq!(card.border_color, Some(color("#17362b")));
    assert_eq!(
        by_key(&elements, "code-title-0").text_color,
        Some(color("#dfece3"))
    );
    let tag = by_key(&elements, "code-lang-0");
    assert_eq!(tag.border_color, Some(color("#17362b")));
    assert_eq!(
        text_exact(&elements, "rust").text_color,
        Some(color("#7e9588"))
    );
    assert_eq!(
        by_key(&elements, "code-line-0-2").fill,
        color("#17362b"),
        "highlighted line row in dark theme"
    );
    assert_eq!(
        by_key(&elements, "code-text-0-2").text_color,
        Some(color("#dfece3"))
    );
}

#[test]
fn image_error_banner_uses_alert_accent_border_and_theme_surfaces() {
    let _guard = lock_theme_tests();
    for dark in [false, true] {
        let root = TempRoot::new(if dark {
            "img-error-dark"
        } else {
            "img-error-light"
        });
        root.copy_fixture("preview.md");
        root.write_bytes("broken.png", b"definitely not an image");
        let state = State::new(root.path()).with_image_picker(Box::new(
            amarkdown::image_picker::FileImagePicker::new(root.path().join("broken.png")),
        ));
        let mut rt = launch_state(state, dark);
        rt.click_by_role("button", "preview.md");
        pump(&mut rt);
        rt.click_by_role("button", strings::SOURCE);
        pump(&mut rt);
        tap(&mut rt, "slash-button");
        advance(&mut rt, 0.4);
        rt.click_by_role("button", "嵌入图片");
        pump_until(&mut rt, "image error banner", |s| {
            s.image_session.error().is_some()
        });
        let elements = rt.elements();
        let p = theme::StudyPalette::for_theme(dark);
        let banner = by_key(&elements, "image-error");
        assert_eq!(banner.fill, p.accent_surface, "banner surface");
        assert_eq!(banner.border_color, Some(p.accent), "banner alert border");
        let message = by_key(&elements, "image-error-text");
        assert_eq!(message.text_color, Some(p.ink), "banner ink");
        assert_eq!(
            message.text.as_deref(),
            Some(amarkdown::strings::IMAGE_ERROR_INVALID)
        );
    }
}

const THEME_SURFACE_DOC: &str = r#"# 山间小记

清晨出发，沿溪而行。行内 `code` 与[链接](https://example.com)。

- 清单项

> 引用

$$q$$

$$
a^2 + b^2 = c^2
$$

```rust title="safety.rs" {2}
fn check(seatbelt: bool) {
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

fn assert_canvas_fill(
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

fn assert_elements_use_tokens(elements: &[ElementInfo], allowed: &[String], what: &str) {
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

fn palette_rgb_tokens(palette: &theme::StudyPalette) -> Vec<String> {
    palette
        .token_colors()
        .iter()
        .map(|c| c.hex()[..7].to_owned())
        .collect()
}

fn assert_elements_use_palette(
    elements: &[ElementInfo],
    palette: &theme::StudyPalette,
    what: &str,
) {
    assert_elements_use_tokens(elements, &palette_rgb_tokens(palette), what);
}

fn assert_selector_elements_use_builtin_tokens(elements: &[ElementInfo], what: &str) {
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

fn a11y_card_checked(rt: &rune::Runtime<State>, name: &str, checked: bool) -> bool {
    let state = if checked { "checked" } else { "unchecked" };
    a11y_states_for(rt, "radio-button", name)
        .map(|states| states.iter().any(|value| value == state))
        .unwrap_or(false)
}

fn apply_builtin_preset(rt: &mut rune::Runtime<State>, preset: &theme::ThemePreset) {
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

#[test]
fn all_builtin_presets_apply_to_every_surface_and_pass_a11y_audit() {
    let _guard = lock_theme_tests();
    for (viewport_name, viewport) in [("390x844", WINDOW), ("360x640", (360.0, 640.0))] {
        verify_all_builtin_surfaces(viewport_name, viewport);
    }
}

fn verify_all_builtin_surfaces(viewport_name: &str, viewport: (f32, f32)) {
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
                    .is_some_and(|text| text.starts_with("fn check(seatbelt: bool) {"))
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

// ---------------------------------------------------------------------------------------------
// Headless CLI snapshots, persisted all-theme regression baselines and rendered PNG audit.
//
// Baselines live in tests/snapshots/theme/. Regenerate them after an intentional visual change:
//   AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines
// (use the same toolchain and Linux font environment as CI; the rendered PNG is deterministic).
// ---------------------------------------------------------------------------------------------

/// Core extension block fixture for the all-theme/font-size geometry audit: table, inline and
/// display math (with a warm-up formula first), embedded single-file data-URL image, missing
/// image placeholder and a clickable `[TOC]` block.
fn core_extension_doc() -> String {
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

fn assert_core_blocks_fit(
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

fn core_custom_themes() -> Vec<theme::CustomTheme> {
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

const BLOCKS_DOC: &str = r#"# 书房区块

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
fn check(seatbelt: bool) {
    let ready = seatbelt && true;
    println!("{}", ready);
}
```

> 夜里好读。
"#;

fn j_f64(element: &Json, field: &str) -> Option<f64> {
    element.get(field).and_then(Json::as_f64)
}

fn j_rect_contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    let eps = 1.0;
    inner[0] >= outer[0] - eps
        && inner[1] >= outer[1] - eps
        && inner[0] + inner[2] <= outer[0] + outer[2] + eps
        && inner[1] + inner[3] <= outer[1] + outer[3] + eps
}

fn parse_hex_rgb(hex_color: &str) -> Option<[u8; 3]> {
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

fn srgb_luminance([r, g, b]: [u8; 3]) -> f64 {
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

fn contrast_rgb(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (srgb_luminance(a), srgb_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn palette_hexes(p: &theme::StudyPalette) -> Vec<String> {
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

fn assert_palette_only(elements: &[Json], p: &theme::StudyPalette, label: &str) {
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

/// Audits a rendered snapshot PNG together with its element tree: every visible text element's
/// declared ink must contrast with the dominant background pixels inside its rendered rect, every
/// border must contrast >= 1.2:1 with the surface it outlines, and rendered glyph pixels must
/// reach 2.95:1 for the Study baselines (or 2.0:1 for upstream themes whose thin anti-aliased
/// glyphs sit at the 3:1/4.5:1 declared floor; the worst case is reported for every run).
/// Returns `(texts, borders, minimum rendered glyph contrast)` so the snapshot report
/// can record the measured worst case.
fn audit_rendered_png_and_tree(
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

fn assert_scene_colors(scene: &str, elements: &[Json], p: &theme::StudyPalette, label: &str) {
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

const SNAPSHOT_SCENES: [&str; 4] = ["library", "preview", "edit-palette", "blocks"];

fn snapshot_baseline_path(preset: &theme::ThemePreset, scene: &str) -> PathBuf {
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

fn snapshot_args(scene: &str, dark: bool) -> Vec<&'static str> {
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

fn collect_relative_pngs(root: &Path, dir: &Path, out: &mut BTreeSet<PathBuf>) {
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

fn assert_snapshot_tree(baseline_dir: &Path, expected: &BTreeSet<PathBuf>) {
    let mut actual = BTreeSet::new();
    collect_relative_pngs(baseline_dir, baseline_dir, &mut actual);
    assert_eq!(
        &actual,
        expected,
        "tests/snapshots/theme PNG tree must contain exactly the {} expected golden baselines",
        expected.len()
    );
}

#[test]
fn theme_snapshot_baselines_match_png_and_tree() {
    let _guard = lock_theme_tests();
    let regen = std::env::var("AMARKDOWN_REGEN_SNAPSHOTS").is_ok_and(|v| v == "1");
    let baseline_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/theme");
    if regen {
        std::fs::create_dir_all(&baseline_dir).expect("create snapshot baseline directory");
    }
    let fixtures = fixtures_dir();
    let fixtures_str = fixtures.to_str().expect("utf8 fixtures path");
    // The library rows show file modification dates, so the library snapshot uses a temp copy
    // with every mtime pinned to a fixed instant (2026-01-15 UTC) to keep the baseline stable
    // across checkouts and CI machines.
    let library_root = TempRoot::new("library-snapshot");
    let fixed_mtime = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_768_435_200);
    let mut fixture_names: Vec<String> = std::fs::read_dir(&fixtures)
        .expect("read fixtures dir")
        .map(|entry| entry.expect("fixture dir entry").path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .expect("utf8 fixture name")
                .to_owned()
        })
        .collect();
    fixture_names.sort();
    for name in &fixture_names {
        let dst = library_root.path().join(name);
        std::fs::copy(fixtures.join(name), &dst).expect("copy fixture into snapshot library root");
        std::fs::OpenOptions::new()
            .write(true)
            .open(&dst)
            .expect("open copied fixture")
            .set_modified(fixed_mtime)
            .expect("pin fixture modification time");
    }
    // Add one top-level folder (expanded by default) so the library baseline covers a folder
    // row with toggle/action controls over a direct note card, followed by the root group.
    let nested_dir = library_root.path().join("旅行");
    std::fs::create_dir_all(&nested_dir).expect("create nested snapshot folder");
    let nested_preview = nested_dir.join("preview.md");
    std::fs::rename(library_root.path().join("preview.md"), &nested_preview)
        .expect("move preview fixture into nested snapshot folder");
    std::fs::OpenOptions::new()
        .write(true)
        .open(&nested_preview)
        .expect("open nested fixture")
        .set_modified(fixed_mtime)
        .expect("pin nested fixture modification time");
    let library_str = library_root
        .path()
        .to_str()
        .expect("utf8 library snapshot path");
    let blocks_root = TempRoot::new("blocks-snapshot");
    blocks_root.write("blocks.md", BLOCKS_DOC);
    let blocks_str = blocks_root.path().to_str().expect("utf8 temp path");
    let edit_script = r#"[{"t": 0.15, "type": "tap", "key": "nav-source", "hold": 0.03}, {"t": 0.5, "type": "tap", "key": "slash-button", "hold": 0.03}]"#;

    let presets = theme::builtin_presets();
    assert_eq!(presets.len(), 52, "built-in theme preset catalog");
    let mut expected_paths = BTreeSet::new();
    for preset in &presets {
        for scene in SNAPSHOT_SCENES {
            let rel = snapshot_baseline_path(preset, scene);
            assert!(
                expected_paths.insert(rel.clone()),
                "duplicate snapshot baseline path {}",
                rel.display()
            );
        }
    }
    assert_eq!(expected_paths.len(), 208, "52 presets x 4 scenes");
    if !regen {
        assert_snapshot_tree(&baseline_dir, &expected_paths);
    }

    let mut report = Vec::new();
    let mut rendered_hashes = BTreeSet::new();
    let mut worst_study_rendered = f64::INFINITY;
    let mut worst_upstream_rendered = f64::INFINITY;
    for preset in &presets {
        let dark = preset.category == theme::ThemeCategory::Dark;
        for scene in SNAPSHOT_SCENES {
            let rel = snapshot_baseline_path(preset, scene);
            let file = rel.to_string_lossy().replace('\\', "/");
            let args = snapshot_args(scene, dark);
            let mut envs: Vec<(&str, &str)> = Vec::new();
            match scene {
                "library" => envs.push(("AMARKDOWN_ROOT", library_str)),
                "preview" | "edit-palette" => {
                    envs.push(("AMARKDOWN_ROOT", fixtures_str));
                    envs.push(("AMARKDOWN_OPEN", "preview.md"));
                }
                "blocks" => {
                    envs.push(("AMARKDOWN_ROOT", blocks_str));
                    envs.push(("AMARKDOWN_OPEN", "blocks.md"));
                }
                other => panic!("unknown scene {other}"),
            }
            envs.push((amarkdown::app::THEME_PRESET_ENV, preset.id.as_str()));
            let script = if scene == "edit-palette" {
                Some(edit_script)
            } else {
                None
            };
            let run = run_cli(&format!("{}-{scene}", preset.id), &args, &envs, script);
            assert_eq!(
                run.tree.get("dark_system").and_then(Json::as_bool),
                Some(dark),
                "{file}: tree dark_system"
            );
            let p = preset.palette;
            let elements = tree_elements(&run.tree);
            assert_palette_only(elements, &p, &file);
            assert_scene_colors(scene, elements, &p, &file);
            let is_study = preset.id == theme::STUDY_LIGHT_ID || preset.id == theme::STUDY_DARK_ID;
            let expected_size = match scene {
                "preview" => (390, 1420),
                "blocks" => (390, 700),
                _ => (390, 844),
            };
            let (texts, borders, min_rendered) = audit_rendered_png_and_tree(
                &run.png,
                &run.tree,
                &p,
                &file,
                is_study,
                expected_size,
            );
            if is_study {
                worst_study_rendered = worst_study_rendered.min(min_rendered);
            } else {
                worst_upstream_rendered = worst_upstream_rendered.min(min_rendered);
            }
            report.push(format!(
                "{file}: {texts} text / {borders} border regions audited; min rendered glyph {min_rendered:.2}:1"
            ));

            let baseline_path = baseline_dir.join(&rel);
            let rendered = std::fs::read(&run.png).expect("rendered snapshot PNG readable");
            assert!(
                rendered_hashes.insert(rendered.clone()),
                "snapshot {file} duplicates another theme/scene PNG"
            );
            if regen {
                if let Some(parent) = baseline_path.parent() {
                    std::fs::create_dir_all(parent).expect("create snapshot baseline directory");
                }
                std::fs::write(&baseline_path, &rendered).expect("write snapshot baseline");
            } else {
                let baseline = std::fs::read(&baseline_path).unwrap_or_else(|_| {
                    panic!(
                        "missing snapshot baseline {}; regenerate with AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines",
                        baseline_path.display()
                    )
                });
                assert!(
                    rendered == baseline,
                    "snapshot {file} differs from committed baseline ({} vs {} bytes); regenerate with AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines",
                    rendered.len(),
                    baseline.len()
                );
            }
        }
    }
    if regen {
        assert_snapshot_tree(&baseline_dir, &expected_paths);
    }
    if std::env::var_os("AMARKDOWN_THEME_AUDIT_REPORT").is_some() {
        eprintln!("{}", report.join("\n"));
        eprintln!(
            "worst rendered glyph contrast: Study {worst_study_rendered:.2}:1, upstream {worst_upstream_rendered:.2}:1"
        );
    }
}

#[test]
fn dark_edit_and_slash_palette_use_dark_study_palette() {
    let _guard = lock_theme_tests();
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    rt.click("slash-button");
    pump(&mut rt);
    assert!(rt.state.surface.palette_open(), "slash palette is open");
    let elements = rt.elements();

    // Dark canvas, dark paper source card, hairline rule and hint inks.
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    let card = by_key(&elements, "editor-card");
    assert_eq!(card.fill, color("#111914"));
    assert_eq!(card.border_color, Some(color("#22312a")));
    assert_eq!(by_key(&elements, "editor-hint-rule").fill, color("#22312a"));
    assert_eq!(
        by_key(&elements, "editor-hint-slash").text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        by_key(&elements, "editor-hint-text").text_color,
        Some(color("#93a49b"))
    );
    assert_eq!(
        by_key(&elements, "edit-doc-name").text_color,
        Some(color("#e9f1eb"))
    );
    let textbox = rt
        .find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
        .expect("source editor");
    assert_eq!(
        textbox.text_color,
        Some(color("#e9f1eb")),
        "editor ink on dark paper"
    );

    // Accent FABs keep legible on-accent ink; the round `/` button is dark paper + ink.
    let preview_fab = by_key(&elements, "preview-fab");
    assert_eq!(preview_fab.fill, color("#45c092"));
    let fab_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::PREVIEW)
                && element.path.starts_with(&format!("{}/", preview_fab.path))
        })
        .expect("preview FAB label");
    assert_eq!(fab_text.text_color, Some(color("#06150f")));
    let slash = by_key(&elements, "slash-button");
    assert_eq!(slash.fill, color("#111914"));
    assert_eq!(slash.border_color, Some(color("#22312a")));
    assert_eq!(
        by_key(&elements, "slash-button-glyph").text_color,
        Some(color("#e9f1eb"))
    );

    // Slash palette bubble: dark paper surface, hairline border, accent icon squares, dark inks.
    let palette = by_key(&elements, "slash-palette-content");
    assert_eq!(palette.fill, color("#111914"));
    assert_eq!(palette.border_color, Some(color("#22312a")));
    assert_eq!(
        by_key(&elements, "palette-title").text_color,
        Some(color("#93a49b"))
    );
    assert_eq!(
        by_key(&elements, "palette-name-tabs").text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        by_key(&elements, "palette-syntax-tabs").text_color,
        Some(color("#93a49b"))
    );
    let icon_square = by_key(&elements, "palette-icon-tabs");
    assert_eq!(icon_square.fill, color("#173329"));
}

#[test]
fn runtime_system_dark_switch_updates_ui_and_preserves_edit_state() {
    let _guard = lock_theme_tests();
    let root = TempRoot::new("runtime-switch");
    root.copy_fixture("preview.md");
    let mut rt = launch_theme(root.path(), false);
    assert_eq!(by_key(&rt.elements(), "app").fill, color("#edf0eb"));

    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    rt.focus_by_role("textbox", amarkdown::strings::EDITOR_LABEL);
    pump(&mut rt);
    type_text(&mut rt, "夜间追加");
    pump(&mut rt);
    let editor_text = rt
        .find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
        .expect("editor")
        .text
        .clone()
        .expect("editor text");
    assert!(editor_text.contains("夜间追加"));
    rt.click("slash-button");
    pump(&mut rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    assert!(rt.state.surface.palette_open());

    // Live switch to dark: every surface rebuilds in dark colours, state stays intact.
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_eq!(
        rt.state.surface.screen(),
        amarkdown::app::Screen::Edit,
        "screen preserved"
    );
    assert!(rt.state.surface.palette_open(), "palette preserved");
    assert_eq!(
        rt.find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
            .expect("editor after switch")
            .text
            .as_deref(),
        Some(editor_text.as_str()),
        "editor text preserved"
    );
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(by_key(&elements, "editor-card").fill, color("#111914"));
    assert_eq!(
        by_key(&elements, "slash-palette-content").fill,
        color("#111914")
    );
    assert_eq!(by_key(&elements, "preview-fab").fill, color("#45c092"));

    // And back to light without losing the same state.
    rt.set_system_dark(false);
    pump(&mut rt);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    assert!(rt.state.surface.palette_open());
    assert_eq!(
        rt.find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
            .expect("editor after switching back")
            .text
            .as_deref(),
        Some(editor_text.as_str())
    );
    assert_eq!(by_key(&rt.elements(), "app").fill, color("#edf0eb"));
    assert_eq!(
        by_key(&rt.elements(), "slash-palette-content").fill,
        color("#fbfcf9")
    );
}

#[test]
fn runtime_system_dark_switch_keeps_active_tab_and_theme_follows_on_preview() {
    let _guard = lock_theme_tests();
    let mut rt = launch_theme(&fixtures_dir(), false);
    rt.click_by_role("button", "tabs.md");
    pump(&mut rt);
    rt.click("tabs-tab-0-1");
    pump(&mut rt);
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    assert!(text_containing(&rt.elements(), "面包、鸡蛋").text.is_some());

    rt.set_system_dark(true);
    pump(&mut rt);
    assert_eq!(
        rt.state.index.blocks.active_tab(0),
        1,
        "active tab preserved"
    );
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "preview-card").fill, color("#111914"));
    assert_eq!(by_key(&elements, "tabs-tab-0-1").fill, color("#45c092"));
    assert_eq!(by_key(&elements, "tabs-tab-0-0").fill, color("#173329"));
    let panel = by_key(&elements, "tabs-panel-0");
    assert_eq!(panel.fill, color("#111914"));
    assert_eq!(panel.border_color, Some(color("#22312a")));
    assert_eq!(
        text_containing(&elements, "面包、鸡蛋").text_color,
        Some(color("#e9f1eb"))
    );
}

fn theme_toggle_words(text: &str) -> bool {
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

fn is_theme_entry_button(element: &ElementInfo) -> bool {
    element.role == "button"
        && element.accessible_name.as_deref() == Some(strings::THEME)
        && element.help.as_deref() == Some(strings::SETTINGS_THEME_HELP)
}

fn assert_no_theme_toggle(elements: &[ElementInfo]) {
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

#[test]
fn theme_controls_exist_only_in_the_settings_dialog() {
    let _guard = lock_theme_tests();
    // Library header: path-pill directory entry plus primary 「新建」; the persistent settings
    // gear is a separate layer; no theme controls until settings opens.
    let mut rt = launch_theme(&fixtures_dir(), false);
    let library = rt.elements();
    assert_no_theme_toggle(&library);
    let library_nav = rt
        .find_by_role("navigation", strings::LIB_NAV)
        .expect("library navigation");
    let library_prefix = format!("{}/", library_nav.path);
    assert_eq!(
        library
            .iter()
            .filter(|element| !element.exiting
                && element.role == "button"
                && element.path.starts_with(&library_prefix))
            .count(),
        2,
        "library header holds the path-pill directory button and primary 新建 button; the persistent gear is a separate layer"
    );
    let path_entry = rt
        .find_by_role("button", strings::LIB_PATH)
        .expect("path pill opens the directory manager");
    assert!(path_entry.focusable);
    assert_eq!(path_entry.help.as_deref(), Some(strings::DIRECTORY_HELP));
    assert!(rt.find_by_role("button", strings::SETTINGS).is_ok());
    assert!(rt.find_by_role("button", strings::NEW).is_ok());

    tap_button(&mut rt, strings::SETTINGS);
    let settings = rt.elements();
    for name in [
        strings::APPEARANCE_SYSTEM,
        strings::APPEARANCE_LIGHT,
        strings::APPEARANCE_DARK,
        strings::FONT_STANDARD,
        strings::FONT_LARGE,
        strings::FONT_EXTRA_LARGE,
    ] {
        let radio = rt
            .find_by_role("radio", name)
            .unwrap_or_else(|err| panic!("settings radio {name}: {err}"));
        assert!(radio.focusable);
    }
    let switch = rt
        .find_by_role("switch", strings::WRAP_CODE_LABEL)
        .expect("wrap switch");
    assert!(switch.focusable);
    // One code-wrap switch plus the four theme-motion protection switches (ticket 08).
    assert_eq!(
        settings
            .iter()
            .filter(|e| !e.exiting && e.role == "switch")
            .count(),
        5
    );
    tap_button(&mut rt, strings::CLOSE);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());

    // Preview: back / source / reading / find / outline / theme / share in the top bar.
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_no_theme_toggle(&preview);
    assert!(
        rt.find_by_role("button", strings::SETTINGS).is_err(),
        "settings gear is hidden off the library screen"
    );
    let preview_nav = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("preview topbar");
    let preview_prefix = format!("{}/", preview_nav.path);
    let topbar = preview
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.path.starts_with(&preview_prefix)
        })
        .count();
    assert_eq!(
        topbar, 7,
        "preview top bar has back, source, reading, find, outline, theme, share"
    );
    assert!(
        rt.find_by_role("button", strings::THEME)
            .expect("preview theme entry")
            .focusable
    );

    // Edit + palette: back / find / outline / theme / share, `/` and 预览, and the twelve commands.
    tap_button(&mut rt, strings::SOURCE);
    let edit = rt.elements();
    assert_no_theme_toggle(&edit);
    let edit_nav = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("edit topbar");
    let edit_prefix = format!("{}/", edit_nav.path);
    let edit_top = edit
        .iter()
        .filter(|element| {
            !element.exiting && element.role == "button" && element.path.starts_with(&edit_prefix)
        })
        .count();
    assert_eq!(
        edit_top, 5,
        "edit top bar has back, find, outline, theme, share"
    );
    assert!(
        rt.find_by_role("button", strings::THEME)
            .expect("edit theme entry")
            .focusable
    );
    tap_button(&mut rt, strings::PALETTE_OPEN);
    let palette = rt.elements();
    assert_no_theme_toggle(&palette);
    let palette_dialog = rt
        .find_by_role("dialog", strings::PALETTE_TITLE)
        .expect("palette dialog");
    let palette_prefix = format!("{}/", palette_dialog.path);
    let palette_buttons = palette
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.path.starts_with(&palette_prefix)
        })
        .count();
    assert_eq!(
        palette_buttons, 12,
        "palette has only the twelve fixed commands"
    );
}

fn contrast(a: rune::Color, b: rune::Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn assert_contrast(label: &str, fg: rune::Color, bg: rune::Color, min: f32) {
    let ratio = contrast(fg, bg);
    if std::env::var_os("AMARKDOWN_THEME_AUDIT_REPORT").is_some() {
        eprintln!("{label}: {ratio:.2} (min {min:.1})");
    }
    assert!(
        ratio >= min,
        "{label}: WCAG contrast {ratio:.2} < required {min:.1} ({fg:?} on {bg:?})"
    );
}

#[test]
fn study_palette_matches_the_design_hex_values() {
    let _guard = lock_theme_tests();
    let light = theme::StudyPalette::light();
    for (name, got, hex) in [
        ("canvas", light.canvas, "#edf0eb"),
        ("paper", light.paper, "#fbfcf9"),
        ("ink", light.ink, "#14201b"),
        ("muted", light.muted, "#69766f"),
        ("border", light.border, "#dde4dc"),
        ("accent", light.accent, "#0e6b4f"),
        ("accent_surface", light.accent_surface, "#e1eee7"),
        ("on_accent", light.on_accent, "#ffffff"),
        ("code_bg", light.code_bg, "#10231c"),
        ("code_ink", light.code_ink, "#e6f1ea"),
        ("code_muted", light.code_muted, "#8fae9f"),
        ("code_highlight", light.code_highlight, "#1c3d30"),
    ] {
        assert_eq!(got, color(hex), "light {name}");
    }
    let dark = theme::StudyPalette::dark();
    for (name, got, hex) in [
        ("canvas", dark.canvas, "#0c120f"),
        ("paper", dark.paper, "#111914"),
        ("ink", dark.ink, "#e9f1eb"),
        ("muted", dark.muted, "#93a49b"),
        ("border", dark.border, "#22312a"),
        ("accent", dark.accent, "#45c092"),
        ("accent_surface", dark.accent_surface, "#173329"),
        ("on_accent", dark.on_accent, "#06150f"),
        ("code_bg", dark.code_bg, "#0a100d"),
        ("code_ink", dark.code_ink, "#dfece3"),
        ("code_muted", dark.code_muted, "#7e9588"),
        ("code_highlight", dark.code_highlight, "#17362b"),
    ] {
        assert_eq!(got, color(hex), "dark {name}");
    }
}

#[test]
fn study_kit_tokens_follow_the_study_palette_in_both_themes() {
    let _guard = lock_theme_tests();
    for dark in [false, true] {
        let k = theme::study_kit(dark);
        let p = theme::StudyPalette::for_theme(dark);
        assert_eq!(k.dark, dark);
        for (name, got, want) in [
            ("page", k.c.page, p.canvas),
            ("bg_deep", k.c.bg_deep, p.canvas),
            ("bg_base", k.c.bg_base, p.paper),
            ("layer_01", k.c.layer_01, p.paper),
            ("layer_02", k.c.layer_02, p.accent_surface),
            ("layer_03", k.c.layer_03, p.code_highlight),
            ("surface_raised", k.c.surface_raised, p.paper),
            ("surface_weak", k.c.surface_weak, p.accent_surface),
            ("surface_float", k.c.surface_float, p.paper),
            ("surface_disabled", k.c.surface_disabled, p.accent_surface),
            ("text_base", k.c.text_base, p.ink),
            ("text_strong", k.c.text_strong, p.ink),
            ("text_muted", k.c.text_muted, p.muted),
            ("text_faint", k.c.text_faint, p.muted),
            ("text_weak", k.c.text_weak, p.muted),
            ("text_inverse", k.c.text_inverse, p.paper),
            ("text_accent", k.c.text_accent, p.accent),
            ("icon_base", k.c.icon_base, p.ink),
            ("icon_muted", k.c.icon_muted, p.muted),
            ("icon_faint", k.c.icon_faint, p.muted),
            ("icon_accent", k.c.icon_accent, p.accent),
            ("icon_inverse", k.c.icon_inverse, p.paper),
            ("std_icon", k.c.std_icon, p.muted),
            ("std_icon_strong", k.c.std_icon_strong, p.ink),
            ("border_base", k.c.border_base, p.border),
            ("border_muted", k.c.border_muted, p.border),
            ("border_strong", k.c.border_strong, p.border),
            ("border_weak", k.c.border_weak, p.border),
            ("border_focus", k.c.border_focus, p.accent),
            ("std_border", k.c.std_border, p.border),
            ("bg_accent", k.c.bg_accent, p.accent),
            ("submit_fg", k.c.submit_fg, p.on_accent),
            ("submit_icon", k.c.submit_icon, p.on_accent),
        ] {
            assert_eq!(
                got,
                want,
                "{name} in {} theme",
                if dark { "dark" } else { "light" }
            );
        }
    }
}

const SYNTAX_KINDS: [Syntax; 17] = [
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

#[test]
fn format_toolbar_and_reading_mode_use_study_tokens_in_both_themes() {
    let _guard = lock_theme_tests();
    for dark in [false, true] {
        let p = theme::StudyPalette::for_theme(dark);
        let root = TempRoot::new("theme-p2");
        root.file("note.md", "# 标题\n\n正文。\n");
        let mut rt = launch_local(root.path(), dark);
        open_card(&mut rt, "note.md");

        // Preview reading button: paper round button with hairline border and ink icon.
        let reading = rt
            .find_by_role("button", strings::READING)
            .expect("reading button");
        assert_eq!(reading.fill, p.paper);
        assert_eq!(reading.border_color, Some(p.border));
        let reading_icon = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.role == "icon" && element.path.starts_with(&format!("{}/", reading.path))
            })
            .expect("reading icon");
        assert_eq!(reading_icon.text_color, Some(p.ink));

        // Reading mode exit FAB: accent fill with on-accent label.
        rt.click_by_role("button", strings::READING);
        advance(&mut rt, 0.2);
        let exit = rt
            .find_by_role("button", strings::READING_EXIT)
            .expect("exit reading button");
        assert_eq!(exit.fill, p.accent);
        let exit_label = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.text.as_deref() == Some(strings::READING_EXIT)
                    && element.path.starts_with(&format!("{}/", exit.path))
            })
            .expect("exit reading label");
        assert_eq!(exit_label.text_color, Some(p.on_accent));
        rt.click_by_role("button", strings::READING_EXIT);
        advance(&mut rt, 0.2);

        // Edit toolbar buttons: paper square controls with hairline border and ink icons.
        rt.click_by_role("button", strings::SOURCE);
        advance(&mut rt, 0.2);
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .expect("format toolbar");
        let bold = rt
            .find_by_role_in(&toolbar.path, "button", strings::FORMAT_BOLD)
            .expect("bold toolbar button");
        assert_eq!(bold.fill, p.paper);
        assert_eq!(bold.border_color, Some(p.border));
        let bold_icon = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.role == "icon" && element.path.starts_with(&format!("{}/", bold.path))
            })
            .expect("bold icon");
        assert_eq!(bold_icon.text_color, Some(p.ink));
    }
}

fn descendant_with(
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

fn element_text_in<'a>(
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

#[test]
fn settings_share_and_notices_use_study_tokens_in_both_themes() {
    let _guard = lock_theme_tests();
    for dark in [false, true] {
        let p = theme::StudyPalette::for_theme(dark);
        let theme_name = if dark { "dark" } else { "light" };
        let root = TempRoot::new("theme-p4");
        root.file("山间小记.md", "# 标题\n\n正文。\n");
        let (mut rt, _clipboard) =
            launch_state_with_clipboard(State::new(root.path()), dark, WINDOW);

        // Library settings gear: paper round button, hairline border, ink icon.
        let gear = rt
            .find_by_role("button", strings::SETTINGS)
            .expect("settings gear");
        assert_eq!(gear.fill, p.paper, "{theme_name} gear paper");
        assert_eq!(
            gear.border_color,
            Some(p.border),
            "{theme_name} gear border"
        );
        let gear_icon =
            descendant_with(&rt.elements(), &gear, |e| e.role == "icon").expect("gear icon");
        assert_eq!(
            gear_icon.text_color,
            Some(p.ink),
            "{theme_name} gear icon ink"
        );

        // Settings dialog uses paper surface, ink/muted headings, accent radio/switch tokens.
        tap_button(&mut rt, strings::SETTINGS);
        let elements = rt.elements();
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog");
        assert_eq!(dialog.fill, p.paper, "{theme_name} settings dialog paper");
        let dlg_heading = rt
            .find_by_role("heading", strings::SETTINGS)
            .expect("settings heading");
        assert_eq!(dlg_heading.text_color, Some(p.ink));
        let appearance_heading = rt
            .find_by_role("heading", strings::SETTINGS_APPEARANCE)
            .expect("appearance heading");
        assert_eq!(appearance_heading.text_color, Some(p.muted));

        let selected = rt
            .find_by_role("radio", strings::APPEARANCE_SYSTEM)
            .expect("selected appearance radio");
        assert_eq!(
            selected.fill, p.accent_surface,
            "{theme_name} selected radio fill"
        );
        assert_eq!(
            selected.border_color,
            Some(p.accent),
            "{theme_name} selected radio border"
        );
        assert_eq!(
            element_text_in(&elements, &selected, strings::APPEARANCE_SYSTEM).text_color,
            Some(p.accent)
        );
        assert!(
            descendant_with(&elements, &selected, |e| e.fill == p.accent).is_some(),
            "{theme_name} selected radio dot is accent"
        );

        let unselected = rt
            .find_by_role("radio", strings::APPEARANCE_LIGHT)
            .expect("unselected appearance radio");
        assert_eq!(
            unselected.fill, p.paper,
            "{theme_name} unselected radio fill"
        );
        assert_eq!(
            unselected.border_color,
            Some(p.border),
            "{theme_name} unselected radio border"
        );
        assert_eq!(
            element_text_in(&elements, &unselected, strings::APPEARANCE_LIGHT).text_color,
            Some(p.ink)
        );

        let switch = rt
            .find_by_role("switch", strings::WRAP_CODE_LABEL)
            .expect("wrap switch");
        assert_eq!(switch.fill, p.paper);
        assert_eq!(switch.border_color, Some(p.border));
        assert_eq!(
            element_text_in(&elements, &switch, strings::WRAP_CODE_LABEL).text_color,
            Some(p.ink)
        );
        assert!(
            descendant_with(&elements, &switch, |e| e.fill == p.accent).is_some(),
            "{theme_name} switch active track is accent"
        );
        assert!(
            descendant_with(&elements, &switch, |e| e.fill == p.on_accent
                && e.role != "text")
            .is_some(),
            "{theme_name} switch knob is on-accent"
        );
        tap_button(&mut rt, strings::CLOSE);

        // Preview share button: paper round button with hairline border and ink icon.
        open_card(&mut rt, "山间小记.md");
        let share = rt
            .find_by_role("button", strings::SHARE)
            .expect("share button");
        assert_eq!(share.fill, p.paper);
        assert_eq!(share.border_color, Some(p.border));
        let share_icon =
            descendant_with(&rt.elements(), &share, |e| e.role == "icon").expect("share icon");
        assert_eq!(share_icon.text_color, Some(p.ink));

        // Share sheet: paper panel, ink title, muted filename, primary accent copy, secondary paper.
        tap_button(&mut rt, strings::SHARE);
        let elements = rt.elements();
        let sheet = rt
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .expect("share sheet");
        assert_eq!(sheet.fill, p.paper, "{theme_name} share sheet paper");
        let title = rt
            .find_by_role("heading", strings::SHARE_SHEET_TITLE)
            .expect("share sheet title");
        assert_eq!(title.text_color, Some(p.ink));
        let filename = elements
            .iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some("山间小记.md"))
            .expect("share sheet filename");
        assert_eq!(filename.text_color, Some(p.muted));
        let copy = rt
            .find_by_role("button", strings::COPY_MARKDOWN)
            .expect("copy markdown action");
        assert_eq!(copy.fill, p.accent);
        assert_eq!(
            element_text_in(&elements, &copy, strings::COPY_MARKDOWN).text_color,
            Some(p.on_accent)
        );
        for action in [strings::SHARE_MARKDOWN, strings::CANCEL] {
            let button = rt
                .find_by_role("button", action)
                .unwrap_or_else(|err| panic!("{theme_name} sheet action {action}: {err}"));
            assert_eq!(button.fill, p.paper);
            assert_eq!(button.border_color, Some(p.border));
            assert_eq!(
                element_text_in(&elements, &button, action).text_color,
                Some(p.ink)
            );
        }

        // Success copy notice: accent-tinted status banner with accent rule and ink text.
        tap_button(&mut rt, strings::COPY_MARKDOWN);
        advance(&mut rt, 0.05);
        let status = rt
            .find_by_role("status", strings::COPIED_MARKDOWN)
            .expect("copy success notice");
        assert_eq!(status.fill, p.accent_surface, "{theme_name} notice fill");
        assert_eq!(
            status.border_color,
            Some(p.accent),
            "{theme_name} notice border"
        );
        assert_eq!(
            text_exact(&rt.elements(), strings::COPIED_MARKDOWN).text_color,
            Some(p.ink)
        );

        // Share failure notice: same alert surface role in the active palette.
        tap_button(&mut rt, strings::SHARE);
        tap_button(&mut rt, strings::SHARE_MARKDOWN);
        advance(&mut rt, 0.05);
        let alert = rt
            .find_by_role("alert", strings::SHARE_FAILED)
            .expect("share failure notice");
        assert_eq!(
            alert.fill, p.accent_surface,
            "{theme_name} alert notice fill"
        );
        assert_eq!(
            alert.border_color,
            Some(p.accent),
            "{theme_name} alert notice border"
        );
        assert_eq!(
            text_exact(&rt.elements(), strings::SHARE_FAILED).text_color,
            Some(p.ink)
        );
    }
}

#[test]
fn library_p3_controls_search_menus_and_dialogs_use_study_tokens_in_both_themes() {
    let _guard = lock_theme_tests();
    for dark in [false, true] {
        let p = theme::StudyPalette::for_theme(dark);
        let root = TempRoot::new("theme-p3");
        root.file("根.md", "# 根\n");
        root.file("旅行/周末.md", "# 周末\n");
        let mut rt = launch_local(root.path(), dark);

        let new_button = rt.find_by_role("button", strings::NEW).expect("new button");
        assert_eq!(new_button.fill, p.accent);
        let new_icon = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.role == "icon" && element.path.starts_with(&format!("{}/", new_button.path))
            })
            .expect("new plus icon");
        assert_eq!(new_icon.text_color, Some(p.on_accent));

        let search = rt
            .find_by_role("textbox", strings::SEARCH_NOTES)
            .expect("search input");
        assert_eq!(search.text_color, Some(p.ink));
        let search_field = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.role == "group"
                    && element.fill == p.paper
                    && element.border_color == Some(p.border)
                    && element.rect[2] > 200.0
                    && search.path.starts_with(&format!("{}/", element.path))
            })
            .expect("search field surface");
        assert!(search_field.rect[2] > 200.0);

        let toggle = rt
            .find_by_role("button", &strings::collapse_folder("旅行"))
            .expect("folder toggle");
        assert_eq!(toggle.fill, p.paper);
        assert_eq!(toggle.border_color, Some(p.border));
        let action = rt
            .find_by_role("button", &strings::action_label("旅行"))
            .expect("folder action");
        assert_eq!(action.fill, p.paper);
        assert_eq!(action.border_color, Some(p.border));

        replace_text_input(&mut rt, strings::SEARCH_NOTES, "周末");
        let clear = rt
            .find_by_role("button", strings::CLEAR_SEARCH)
            .expect("clear search");
        assert_eq!(clear.fill, p.accent_surface);
        let status_text = strings::search_match_count(1);
        let status = rt
            .find_by_role("status", &status_text)
            .expect("search status");
        let status_label = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.path.starts_with(&format!("{}/", status.path))
                    && element.text.as_deref() == Some(status_text.as_str())
            })
            .expect("search status text");
        assert_eq!(status_label.text_color, Some(p.muted));
        tap_button(&mut rt, strings::CLEAR_SEARCH);

        tap_button(&mut rt, strings::NEW);
        let menu = rt
            .find_by_role("dialog", strings::NEW)
            .expect("new menu dialog");
        assert_eq!(menu.fill, p.paper);
        let option = rt
            .find_by_role("button", strings::MENU_NEW_NOTE)
            .expect("menu option");
        assert_eq!(option.fill, p.paper);
        assert_eq!(option.border_color, Some(p.border));
        let option_text = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.path.starts_with(&format!("{}/", option.path))
                    && element.text.as_deref() == Some(strings::MENU_NEW_NOTE)
            })
            .expect("menu option text");
        assert_eq!(option_text.text_color, Some(p.ink));

        tap_button(&mut rt, strings::MENU_NEW_NOTE);
        let form = rt
            .find_by_role("dialog", strings::TITLE_NEW_NOTE)
            .expect("new note dialog");
        assert_eq!(form.fill, p.paper);
        let name_input = rt
            .find_by_role("textbox", strings::NAME_LABEL)
            .expect("name input");
        assert_eq!(name_input.text_color, Some(p.ink));
        let create = rt
            .find_by_role("button", strings::CREATE)
            .expect("create button");
        assert_eq!(create.fill, p.accent);
        let create_label = rt
            .elements()
            .into_iter()
            .find(|element| {
                element.path.starts_with(&format!("{}/", create.path))
                    && element.text.as_deref() == Some(strings::CREATE)
            })
            .expect("create label");
        assert_eq!(create_label.text_color, Some(p.on_accent));
        let cancel = rt
            .find_by_role("button", strings::CANCEL)
            .expect("cancel button");
        assert_eq!(cancel.fill, p.paper);
        assert_eq!(cancel.border_color, Some(p.border));

        replace_text_input(&mut rt, strings::NAME_LABEL, "坏/名");
        tap_button(&mut rt, strings::CREATE);
        let alert = rt
            .find_by_role("alert", strings::NAME_INVALID)
            .expect("validation alert");
        assert_eq!(alert.fill, p.accent_surface);
        assert_eq!(alert.border_color, Some(p.accent));
        tap_button(&mut rt, strings::CANCEL);

        tap_button(&mut rt, &strings::action_label("旅行"));
        tap_button(&mut rt, strings::MENU_DELETE);
        let delete_dialog = rt
            .find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .expect("delete dialog");
        assert_eq!(delete_dialog.fill, p.paper);
        let delete_button = rt
            .find_by_role("button", strings::DELETE)
            .expect("delete confirm button");
        assert_eq!(delete_button.fill, p.accent);
        let delete_label = rt
            .elements()
            .into_iter()
            .find(|element| {
                element
                    .path
                    .starts_with(&format!("{}/", delete_button.path))
                    && element.text.as_deref() == Some(strings::DELETE)
            })
            .expect("delete label");
        assert_eq!(delete_label.text_color, Some(p.on_accent));
        let body_text = strings::delete_folder_body("旅行");
        let warning = rt
            .elements()
            .into_iter()
            .find(|element| element.text.as_deref() == Some(body_text.as_str()))
            .expect("delete warning text");
        assert_eq!(warning.text_color, Some(p.ink));
        tap_button(&mut rt, strings::CANCEL);
    }
}
