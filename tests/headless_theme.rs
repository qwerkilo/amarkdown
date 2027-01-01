mod common;
use common::*;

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
