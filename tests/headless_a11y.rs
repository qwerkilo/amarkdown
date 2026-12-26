//! Ticket 11 acceptance tests: accessibility sweep over every surface and state through the
//! headless Rune app seam. Every interactive control exposes an appropriate role, a non-empty
//! accessible name and keyboard focus; every heading, landmark, image, status and alert is named.

mod common;

use common::*;

use std::path::Path;

use amarkdown::app::{Screen, State};
use amarkdown::files::{FileError, LocalDir};
use amarkdown::image_picker::FileImagePicker;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::strings;
use amarkdown::theme::{self, StudyPalette};
use rune::{Key, KeyEvent, Runtime};

fn launch_gate(
    root: &Path,
    state: FolderState,
    fail_dir: Option<&'static str>,
    dark: bool,
) -> Runtime<State> {
    let (backend, control) = TestBackend::new(root, state);
    if let Some(dir) = fail_dir {
        control.deny_list(dir, true);
    }
    launch_state(State::with_root(NotesRoot::new(backend)), dark)
}

fn tap_key(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.3);
}

fn a11y_has(rt: &Runtime<State>, expected: &str) -> bool {
    rt.accessibility_json().to_string().contains(expected)
}

// ---------------------------------------------------------------------------------------------
// Library: normal, current file, open error, empty, large, root/folder error, onboarding/revoked.
// ---------------------------------------------------------------------------------------------

fn library_fixture() -> TempRoot {
    let root = TempRoot::new("library");
    root.file("发布.md", "# 发布\n\n清单。\n");
    root.file("旅行/周末.md", "# 周末\n\n周六出发。\n");
    root.file("旅行/京都.md", "# 京都\n\n周四出发。\n");
    root.file("空文件夹/.keep", "");
    root
}

#[test]
fn library_states_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let root = library_fixture();
        let scene = if dark {
            "library-dark"
        } else {
            "library-light"
        };
        let mut rt = launch_local(root.path(), dark);

        assert_a11y_clean(&rt, scene);
        let header = rt
            .find_by_role("navigation", strings::LIB_NAV)
            .unwrap_or_else(|err| panic!("{scene}: library nav: {err}"));
        assert_eq!(header.key.as_deref(), Some("library-header"));
        let main = rt
            .find_by_role("main", strings::LIB_MAIN)
            .unwrap_or_else(|err| panic!("{scene}: library main landmark: {err}"));
        assert_eq!(main.key.as_deref(), Some("library-scroll"));
        let title = rt
            .find_by_role("heading", strings::LIB_TITLE)
            .expect("library title heading");
        assert_eq!(title.level, Some(1));
        for folder in ["旅行", "空文件夹", strings::ROOT_GROUP] {
            let heading = rt
                .find_by_role("heading", folder)
                .unwrap_or_else(|err| panic!("{scene}: folder heading {folder}: {err}"));
            assert_eq!(heading.level, Some(2));
        }
        for name in ["发布.md", "周末.md", "京都.md"] {
            let card = rt
                .find_by_role("button", name)
                .unwrap_or_else(|err| panic!("{scene}: file card {name}: {err}"));
            assert!(card.focusable);
            assert_eq!(card.accessible_name.as_deref(), Some(name));
        }
        assert!(rt.find_by_role("button", strings::NEW).is_ok());
        assert!(
            rt.find_by_role("textbox", strings::SEARCH_NOTES)
                .expect("library search")
                .focusable
        );
        let folder_count = strings::folder_count(1);
        for expected in [
            strings::LIB_TITLE,
            strings::LIB_PATH,
            strings::LIB_NAV,
            strings::LIB_MAIN,
            strings::NEW,
            strings::SEARCH_NOTES,
            strings::ROOT_GROUP,
            strings::FOLDER_EMPTY,
            folder_count.as_str(),
            "周末.md",
            "京都.md",
            "发布.md",
        ] {
            assert!(
                a11y_has(&rt, expected),
                "{scene}: accessibility tree missing {expected:?}"
            );
        }

        // Current-file marker and preview are audited, then returning keeps the card marked.
        open_card(&mut rt, "周末.md");
        assert_a11y_clean(&rt, &format!("{scene}-preview"));
        tap_key(&mut rt, "nav-back");
        let elements = rt.elements();
        let check = elements
            .iter()
            .find(|element| {
                element.role == "image" && element.label.as_deref() == Some(strings::CURRENT_FILE)
            })
            .expect("current-file check marker");
        assert_eq!(check.role, "image");
        assert_eq!(check.label.as_deref(), Some(strings::CURRENT_FILE));
        assert!(check.accessible_name.as_deref() == Some(strings::CURRENT_FILE));
        assert_a11y_clean(&rt, &format!("{scene}-current-file"));
        assert!(a11y_has(&rt, strings::CURRENT_FILE));

        // A file removed after listing shows a named alert banner with a named dismiss button.
        std::fs::remove_file(root.path().join("发布.md")).expect("remove listed file");
        open_card(&mut rt, "发布.md");
        let elements = rt.elements();
        let banner = by_key(&elements, "library-error");
        assert_eq!(banner.role, "alert");
        assert!(
            accessible_name_of(banner).is_some_and(|name| name.contains(strings::OPEN_ERROR_TITLE)
                || name.contains("无法读取「发布.md」")),
            "open error banner is announced: {:?}",
            accessible_name_of(banner)
        );
        assert!(has_text(&elements, strings::OPEN_ERROR_TITLE));
        let dismiss = rt
            .find_by_role("button", strings::DISMISS)
            .expect("dismiss button");
        assert!(dismiss.focusable);
        assert_a11y_clean(&rt, &format!("{scene}-open-error"));
        tap_key(&mut rt, "library-error-dismiss");
        assert!(rt.find("library-error").is_none());
        assert_a11y_clean(&rt, &format!("{scene}-after-dismiss"));
    }
}

#[test]
fn library_empty_large_error_and_gate_states_pass_accessibility_audit() {
    // Empty root.
    let empty = TempRoot::new("empty");
    for dark in [false, true] {
        let scene = if dark {
            "library-empty-dark"
        } else {
            "library-empty-light"
        };
        let rt = launch_local(empty.path(), dark);
        assert_a11y_clean(&rt, scene);
        let elements = rt.elements();
        let empty_state = by_key(&elements, "library-empty");
        assert_eq!(empty_state.role, "status");
        assert_eq!(
            empty_state.accessible_name.as_deref(),
            Some(strings::LIB_EMPTY_TITLE)
        );
        assert!(rt.find_by_role("main", strings::LIB_MAIN).is_ok());
        assert!(a11y_has(&rt, strings::LIB_EMPTY_TITLE));
        assert!(a11y_has(&rt, strings::LIB_EMPTY_BODY));
    }

    // Missing notes root -> root error state with a named retry action.
    let missing = TempRoot::new("missing");
    let missing_path = missing.path().join("gone");
    drop(missing);
    for dark in [false, true] {
        let scene = if dark {
            "library-error-dark"
        } else {
            "library-error-light"
        };
        let rt = launch_local(&missing_path, dark);
        assert_a11y_clean(&rt, scene);
        let elements = rt.elements();
        let error = by_key(&elements, "library-error-state");
        assert_eq!(error.role, "alert");
        assert_eq!(
            error.accessible_name.as_deref(),
            Some(strings::LIB_ERROR_TITLE)
        );
        let retry = rt
            .find_by_role("button", strings::RETRY)
            .expect("retry button");
        assert!(retry.focusable);
        assert!(a11y_has(&rt, strings::LIB_ERROR_TITLE));
        assert!(a11y_has(&rt, strings::LIB_ERROR_MISSING));
    }

    // Unreadable subfolder -> per-folder alert row.
    let folder_error = TempRoot::new("folder-error");
    folder_error.file("坏目录/无法读取.md", "# 不可读\n");
    folder_error.file("正常.md", "# 正常\n");
    for dark in [false, true] {
        let scene = if dark {
            "library-folder-error-dark"
        } else {
            "library-folder-error-light"
        };
        let rt = launch_gate(
            folder_error.path(),
            FolderState::Ready,
            Some("坏目录"),
            dark,
        );
        assert_a11y_clean(&rt, scene);
        let expected = strings::folder_error(FileError::Unreadable);
        let row = rt
            .find_by_role("alert", &expected)
            .expect("folder error alert by role + accessible name");
        assert_eq!(row.role, "alert");
        assert!(
            row.accessible_name
                .as_deref()
                .is_some_and(|name| name.contains("无法读取这个文件夹")),
            "folder error announced: {:?}",
            row.accessible_name
        );
        assert!(rt.find_by_role("main", strings::LIB_MAIN).is_ok());
    }

    // Large folder stays bounded and accessible while scrolling.
    let large = TempRoot::new("large");
    for index in 0..240 {
        large.file(
            &format!("大目录/note-{index:04}.md"),
            &format!("# 笔记 {index:04}\n\n内容 {index:04}。\n"),
        );
    }
    for dark in [false, true] {
        let scene = if dark {
            "library-large-dark"
        } else {
            "library-large-light"
        };
        let mut rt = launch_local(large.path(), dark);
        rt.set_wheel_glide(false);
        let elements = rt.elements();
        assert!(
            elements.len() < 700,
            "{scene}: bounded tree: {}",
            elements.len()
        );
        let cards = elements
            .iter()
            .filter(|element| {
                element
                    .key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("file-card-"))
            })
            .count();
        assert!((8..80).contains(&cards), "{scene}: windowed cards {cards}");
        assert_a11y_clean(&rt, scene);
        for _ in 0..40 {
            rt.wheel(195.0, 500.0, -1200.0);
            rt.frame(1.0 / 60.0);
        }
        let offset = rt
            .scroll_offset_f64("library-scroll")
            .map(|(_, y)| y)
            .unwrap_or(0.0);
        assert!(
            offset > 3000.0,
            "{scene}: scrolled the virtual list: {offset}"
        );
        assert_a11y_clean(&rt, &format!("{scene}-scrolled"));
    }

    // First-run onboarding gate and revoked-folder gate.
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let onboard = launch_gate(empty.path(), FolderState::Unselected, None, dark);
        assert_a11y_clean(&onboard, &format!("onboarding-{theme}"));
        let elements = onboard.elements();
        let panel = by_key(&elements, "folder-onboarding");
        assert_eq!(panel.role, "status");
        assert_eq!(
            panel.accessible_name.as_deref(),
            Some(strings::ONBOARD_TITLE)
        );
        assert!(onboard.find_by_role("main", strings::GATE_MAIN).is_ok());
        let pick = onboard
            .find_by_role("button", strings::PICK_FOLDER)
            .expect("pick-folder button");
        assert!(pick.focusable);
        assert!(a11y_has(&onboard, strings::ONBOARD_BODY));

        let revoked = launch_gate(empty.path(), FolderState::Revoked, None, dark);
        assert_a11y_clean(&revoked, &format!("revoked-{theme}"));
        let elements = revoked.elements();
        let panel = by_key(&elements, "folder-revoked");
        assert_eq!(panel.role, "alert");
        assert_eq!(
            panel.accessible_name.as_deref(),
            Some(strings::REVOKED_TITLE)
        );
        assert!(revoked.find_by_role("main", strings::GATE_MAIN).is_ok());
        let reselect = revoked
            .find_by_role("button", strings::RESELECT_FOLDER)
            .expect("reselect-folder button");
        assert!(reselect.focusable);
        assert!(a11y_has(&revoked, strings::REVOKED_BODY));
    }
}

// ---------------------------------------------------------------------------------------------
// Preview: Markdown content, custom blocks, images/missing images, light and dark.
// ---------------------------------------------------------------------------------------------

fn small_png_data_url() -> String {
    let (w, h) = (16u32, 12u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 255 / (w - 1)) as u8,
                (y * 255 / (h - 1)) as u8,
                120,
                255,
            ]);
        }
    }
    let png = rune::image::encode_png_rgba8(w, h, &rgba).expect("encode test PNG");
    format!(
        "data:image/png;base64,{}",
        amarkdown::images::encode_base64(&png)
    )
}

#[test]
fn preview_blocks_images_and_missing_images_pass_accessibility_audit_in_both_themes() {
    let fixtures = fixtures_dir();
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };

        // Default preview fixture: headings, list, quote, table, link, code, diagram, embedded,
        // missing and corrupt images, save status and the edit FAB.
        let mut rt = launch_local(&fixtures, dark);
        open_card(&mut rt, "preview.md");
        assert_a11y_clean(&rt, &format!("preview-{theme}"));
        assert_eq!(rt.state.surface.screen(), Screen::Preview);
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
        assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());
        let edit_fab = rt
            .find_by_role("button", strings::EDIT)
            .expect("edit FAB button");
        assert_eq!(edit_fab.key.as_deref(), Some("edit-fab"));
        assert!(edit_fab.focusable);
        let elements = rt.elements();
        let status = by_key(&elements, "save-status");
        assert_eq!(status.role, "status");
        assert_eq!(status.accessible_name.as_deref(), Some(strings::SAVED));
        for alt in ["营地示意", "丢失的风景", "损坏的图片"] {
            let image = rt
                .find_by_role("image", alt)
                .unwrap_or_else(|err| panic!("{theme}: image {alt}: {err}"));
            assert_eq!(image.accessible_name.as_deref(), Some(alt));
        }
        for expected in [
            "山间小记",
            "行程与花费",
            "Rune 框架",
            "营地示意",
            "丢失的风景",
            "损坏的图片",
            strings::EDIT,
            strings::SAVED,
        ] {
            assert!(
                a11y_has(&rt, expected),
                "{theme}: preview a11y tree missing {expected:?}"
            );
        }

        // Content tabs: tablist/tab/tabpanel roles, names, selection and source preservation.
        tap_key(&mut rt, "nav-back");
        open_card(&mut rt, "tabs.md");
        assert_a11y_clean(&rt, &format!("tabs-{theme}"));
        let source = rt.state.session.source().to_owned();
        let has_role_named = |role: &str, name: &str| {
            rt.elements().iter().any(|element| {
                !element.exiting
                    && element.role == role
                    && element.accessible_name.as_deref() == Some(name)
            })
        };
        assert!(has_role_named("tablist", strings::TABLIST));
        assert!(has_role_named("tabpanel", strings::TAB_PANEL));
        for tab in ["装备", "食物", "应急"] {
            let tab_el = rt
                .find_by_role("tab", tab)
                .unwrap_or_else(|err| panic!("{theme}: tab {tab}: {err}"));
            assert!(tab_el.focusable);
        }
        let equipment = rt
            .find_by_role("tab", "装备")
            .expect("equipment tab by role+name");
        assert!(equipment.item_selected, "first tab selected by default");
        let food = rt
            .find_by_role("tab", "食物")
            .expect("food tab by role+name");
        assert!(!food.item_selected, "second tab not selected by default");
        rt.click("tabs-tab-0-1");
        advance(&mut rt, 0.2);
        assert_a11y_clean(&rt, &format!("tabs-switched-{theme}"));
        assert!(has_text(&rt.elements(), "面包、鸡蛋"));
        assert_eq!(
            rt.state.session.source(),
            source,
            "tab switch never edits source"
        );
        let food = rt.find_by_role("tab", "食物").expect("food tab");
        assert!(food.item_selected, "clicked tab is selected");
        assert!(a11y_has(&rt, strings::TABLIST));
        assert!(a11y_has(&rt, strings::TAB_PANEL));

        // Fold block: toggle button labelled with its summary and expanded state; expanded body
        // is a named region.
        tap_key(&mut rt, "nav-back");
        open_card(&mut rt, "fold.md");
        assert_a11y_clean(&rt, &format!("fold-{theme}"));
        let elements = rt.elements();
        let toggle = by_key(&elements, "fold-toggle-0").clone();
        assert_eq!(toggle.role, "button");
        assert!(toggle.focusable);
        assert!(
            accessible_name_of(&toggle).is_some(),
            "fold toggle named by summary"
        );
        assert_eq!(toggle.expanded, Some(false));
        assert_eq!(toggle.help.as_deref(), Some(strings::FOLD_TOGGLE_HELP));
        tap_key(&mut rt, "fold-toggle-0");
        let elements = rt.elements();
        let toggle = by_key(&elements, "fold-toggle-0");
        assert_eq!(toggle.expanded, Some(true));
        let region = by_key(&elements, "fold-body-0");
        assert_eq!(region.role, "region");
        assert_eq!(region.accessible_name.as_deref(), Some(strings::FOLD));
        assert_a11y_clean(&rt, &format!("fold-expanded-{theme}"));

        // Enhanced code block: role=code card carries a filename + language accessible name and
        // its language group stays named.
        tap_key(&mut rt, "nav-back");
        open_card(&mut rt, "code-block-titled.md");
        assert_a11y_clean(&rt, &format!("code-{theme}"));
        let elements = rt.elements();
        let card = by_key(&elements, "code-block-0");
        assert_eq!(card.role, "code");
        assert_eq!(
            card.accessible_name.as_deref(),
            Some(strings::code_block_label("rust", Some("safety.rs")).as_str())
        );
        let group = by_key(&elements, "code-group-0");
        assert_eq!(group.role, "group");
        assert_eq!(group.label.as_deref(), Some("rust"));
        assert!(a11y_has(&rt, "safety.rs"));
        assert!(a11y_has(&rt, "rust"));

        // Max-lines enhanced code block: the 展开/收起 toggle is a focused/expanded accessible
        // button, clipped lines stay absent, and the tree is clean in both states.
        tap_key(&mut rt, "nav-back");
        open_card(&mut rt, "code-block-max-lines.md");
        assert_a11y_clean(&rt, &format!("code-max-lines-{theme}"));
        let source = rt.state.session.source().to_owned();
        let elements = rt.elements();
        let card_name = strings::code_block_label("rust", Some("long.rs"));
        assert!(
            elements.iter().any(|element| {
                !element.exiting
                    && element.role == "code"
                    && element.accessible_name.as_deref() == Some(card_name.as_str())
            }),
            "{theme}: max-lines card exposes filename + language accessible name"
        );
        let toggle = rt
            .find_by_role("button", strings::CODE_EXPAND)
            .unwrap_or_else(|err| panic!("{theme}: expand toggle button: {err}"));
        assert_eq!(toggle.role, "button");
        assert_eq!(toggle.expanded, Some(false));
        assert!(toggle.focusable, "{theme}: expand toggle focusable");
        assert!(has_text(&elements, "fn line_one() {}"));
        assert!(has_text(&elements, "fn line_three() {}"));
        assert!(!has_text(&elements, "fn line_four() {}"));
        assert!(!has_text(&elements, "fn line_five() {}"));

        rt.click_by_role("button", strings::CODE_EXPAND);
        advance(&mut rt, 0.2);
        assert_a11y_clean(&rt, &format!("code-max-lines-expanded-{theme}"));
        let elements = rt.elements();
        let toggle = rt
            .find_by_role("button", strings::CODE_COLLAPSE)
            .unwrap_or_else(|err| panic!("{theme}: collapse toggle button: {err}"));
        assert_eq!(toggle.label.as_deref(), Some(strings::CODE_COLLAPSE));
        assert_eq!(toggle.expanded, Some(true));
        assert!(toggle.focusable, "{theme}: collapse toggle focusable");
        assert!(has_text(&elements, "fn line_four() {}"));
        assert!(has_text(&elements, "fn line_five() {}"));
        assert_eq!(rt.state.session.source(), source);

        rt.click_by_role("button", strings::CODE_COLLAPSE);
        advance(&mut rt, 0.2);
        assert_a11y_clean(&rt, &format!("code-max-lines-collapsed-{theme}"));
        let elements = rt.elements();
        assert!(!has_text(&elements, "fn line_four() {}"));
        let toggle = rt
            .find_by_role("button", strings::CODE_EXPAND)
            .unwrap_or_else(|err| panic!("{theme}: expand toggle after collapse: {err}"));
        assert_eq!(toggle.expanded, Some(false));
        assert_eq!(rt.state.session.source(), source);
    }
}

#[test]
fn embedded_external_and_corrupt_images_pass_accessibility_audit_in_both_themes() {
    let root = TempRoot::new("images");
    let valid = small_png_data_url();
    root.file(
        "images.md",
        &format!(
            "# 图片无障碍\n\n![示意图]({valid})\n\n![外链图片](https://example.invalid/never.png)\n\n![坏数据](data:image/png;base64,AAAAAAAA)\n"
        ),
    );
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let mut rt = launch_local(root.path(), dark);
        open_card(&mut rt, "images.md");
        assert_a11y_clean(&rt, &format!("images-{theme}"));
        for alt in ["示意图", "外链图片", "坏数据"] {
            let image = rt
                .find_by_role("image", alt)
                .unwrap_or_else(|err| panic!("{theme}: image {alt}: {err}"));
            assert_eq!(image.accessible_name.as_deref(), Some(alt));
        }
        assert!(a11y_has(&rt, "示意图"));
        assert!(a11y_has(&rt, "外链图片"));
        assert!(a11y_has(&rt, "坏数据"));
    }
}

// ---------------------------------------------------------------------------------------------
// Edit screen, slash palette, autosave statuses, failed save and image error banner.
// ---------------------------------------------------------------------------------------------

#[test]
fn edit_palette_status_failure_and_image_error_pass_accessibility_audit() {
    let root = TempRoot::new("edit");
    root.file("note.md", "# 标题\n\n正文。\n");
    let corrupt = root.path().join("broken.png");
    root.write_bytes("broken.png", b"definitely not an image");
    let dir = LocalDir::new(root.path());
    let writable = dir.clone();

    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let state = State::with_root(NotesRoot::local(dir.clone()))
            .with_image_picker(Box::new(FileImagePicker::new(&corrupt)));
        let mut rt = launch_state(state, dark);
        writable.set_writable(true);
        open_card(&mut rt, "note.md");
        tap_button(&mut rt, strings::EDIT);

        // Edit surface: named top bar, format toolbar, main region, TextArea, status and FABs.
        assert_a11y_clean(&rt, &format!("edit-{theme}"));
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
        let toolbar = rt
            .find_by_role("toolbar", strings::FORMAT_BAR)
            .unwrap_or_else(|err| panic!("{theme}: format toolbar: {err}"));
        assert_eq!(
            toolbar.accessible_name.as_deref(),
            Some(strings::FORMAT_BAR)
        );
        for name in [
            strings::FORMAT_BOLD,
            strings::FORMAT_ITALIC,
            strings::FORMAT_STRIKETHROUGH,
            strings::FORMAT_INLINE_CODE,
            strings::FORMAT_INLINE_MATH,
            strings::FORMAT_LINK,
            strings::FORMAT_HEADING,
            strings::FORMAT_QUOTE,
            strings::FORMAT_BULLET_LIST,
            strings::FORMAT_ORDERED_LIST,
            strings::FORMAT_TASK_LIST,
        ] {
            let action = rt
                .find_by_role_in(&toolbar.path, "button", name)
                .unwrap_or_else(|err| panic!("{theme}: format action {name}: {err}"));
            assert!(action.focusable, "{theme}: {name} focusable");
            assert_eq!(action.accessible_name.as_deref(), Some(name));
            assert!(
                action.help.as_deref().is_some_and(|help| !help.is_empty()),
                "{theme}: {name} help text"
            );
        }
        let main = rt
            .find_by_role("main", strings::EDIT_MAIN)
            .unwrap_or_else(|err| panic!("{theme}: edit main: {err}"));
        assert_eq!(main.role, "main");
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("labelled source editor");
        assert!(editor.focusable);
        assert_eq!(
            editor.accessible_name.as_deref(),
            Some(strings::EDITOR_LABEL)
        );
        for name in [
            strings::BACK,
            strings::FIND,
            strings::OUTLINE,
            strings::PREVIEW,
            strings::PALETTE_OPEN,
        ] {
            let element = rt
                .find_by_role("button", name)
                .unwrap_or_else(|err| panic!("{theme}: edit button {name}: {err}"));
            assert_eq!(element.role, "button", "{theme}: {name} role");
            assert!(
                accessible_name_of(&element).is_some_and(|label| !label.is_empty()),
                "{theme}: {name} accessible name"
            );
            assert!(element.focusable, "{theme}: {name} focusable");
        }
        let status = rt
            .find_by_role("status", strings::SAVED)
            .expect("saved status");
        assert_eq!(status.accessible_name.as_deref(), Some(strings::SAVED));
        assert!(a11y_has(&rt, strings::EDITOR_LABEL));
        assert!(a11y_has(&rt, strings::EDIT_HINT));
        assert!(a11y_has(&rt, strings::EDIT_HINT_SLASH));

        // Slash palette: named dialog with twelve named, described command buttons in two groups.
        tap_button(&mut rt, strings::PALETTE_OPEN);
        assert_a11y_clean(&rt, &format!("palette-{theme}"));
        let dialog = rt
            .find_by_role("dialog", strings::PALETTE_TITLE)
            .expect("named slash palette dialog");
        assert_eq!(
            dialog.accessible_name.as_deref(),
            Some(strings::PALETTE_TITLE)
        );
        assert!(a11y_has(&rt, strings::PALETTE_GROUP_UPSTREAM));
        assert!(a11y_has(&rt, strings::PALETTE_GROUP_MARKDOWN));
        for (name, help) in [
            (strings::PALETTE_TABS_NAME, strings::PALETTE_TABS_DESC),
            (strings::PALETTE_FOLD_NAME, strings::PALETTE_FOLD_DESC),
            (strings::PALETTE_CODE_NAME, strings::PALETTE_CODE_DESC),
            (strings::PALETTE_IMAGE_NAME, strings::PALETTE_IMAGE_DESC),
            (
                strings::PALETTE_UNORDERED_LIST_NAME,
                strings::PALETTE_UNORDERED_LIST_DESC,
            ),
            (
                strings::PALETTE_ORDERED_LIST_NAME,
                strings::PALETTE_ORDERED_LIST_DESC,
            ),
            (
                strings::PALETTE_TASK_LIST_NAME,
                strings::PALETTE_TASK_LIST_DESC,
            ),
            (strings::PALETTE_QUOTE_NAME, strings::PALETTE_QUOTE_DESC),
            (strings::PALETTE_TABLE_NAME, strings::PALETTE_TABLE_DESC),
            (strings::PALETTE_DIVIDER_NAME, strings::PALETTE_DIVIDER_DESC),
            (strings::PALETTE_MATH_NAME, strings::PALETTE_MATH_DESC),
            (strings::PALETTE_MERMAID_NAME, strings::PALETTE_MERMAID_DESC),
        ] {
            let item = rt
                .find_by_role_in(&dialog.path, "button", name)
                .unwrap_or_else(|err| panic!("{theme}: palette item {name}: {err}"));
            assert!(item.focusable);
            assert_eq!(item.accessible_name.as_deref(), Some(name));
            assert_eq!(item.help.as_deref(), Some(help));
        }
        rt.key(KeyEvent::from(Key::Escape));
        advance(&mut rt, 0.2);
        assert!(
            rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
            "Esc closes the palette"
        );
        assert_a11y_clean(&rt, &format!("palette-closed-{theme}"));

        // Typing shows the named 保存中… status; blocking writes surfaces 保存失败 + named retry.
        rt.focus_by_role("textbox", strings::EDITOR_LABEL);
        advance(&mut rt, 0.05);
        type_text(&mut rt, "更新");
        let status = rt
            .find_by_role("status", strings::SAVING)
            .expect("saving status");
        assert_eq!(status.accessible_name.as_deref(), Some(strings::SAVING));
        assert_a11y_clean(&rt, &format!("edit-saving-{theme}"));

        writable.set_writable(false);
        advance(&mut rt, 0.8);
        let status = rt
            .find_by_role("status", strings::SAVE_FAILED)
            .expect("failed status");
        assert_eq!(
            status.accessible_name.as_deref(),
            Some(strings::SAVE_FAILED)
        );
        let retry = rt
            .find_by_role("button", strings::RETRY_SAVE)
            .expect("retry save button by role + name");
        assert!(retry.focusable);
        assert_a11y_clean(&rt, &format!("edit-failed-{theme}"));

        writable.set_writable(true);
        tap_button(&mut rt, strings::RETRY_SAVE);
        advance(&mut rt, 0.2);
        let status = rt
            .find_by_role("status", strings::SAVED)
            .expect("saved status after retry");
        assert_eq!(status.accessible_name.as_deref(), Some(strings::SAVED));
        assert_a11y_clean(&rt, &format!("edit-retried-{theme}"));

        // Corrupt image embed: named alert banner, palette closes, editor stays usable.
        tap_button(&mut rt, strings::PALETTE_OPEN);
        rt.click_by_role("button", strings::PALETTE_IMAGE_NAME);
        pump_until(&mut rt, "image error banner", |s| {
            s.image_session.error().is_some()
        });
        let banner = rt
            .find_by_role("alert", strings::IMAGE_ERROR_INVALID)
            .expect("image error alert");
        assert_eq!(
            banner.accessible_name.as_deref(),
            Some(strings::IMAGE_ERROR_INVALID)
        );
        assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
        assert_a11y_clean(&rt, &format!("edit-image-error-{theme}"));
        assert!(a11y_has(&rt, strings::IMAGE_ERROR_INVALID));
    }
}

#[test]
fn outline_sheet_and_toc_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("outline-a11y");
        root.file(
            "guide.md",
            "# 山间小记\n\n[TOC]\n\n## 行前准备\n\n正文。\n\n> # 引用不算\n",
        );
        let mut rt = launch_local(root.path(), dark);
        open_card(&mut rt, "guide.md");
        assert_a11y_clean(&rt, &format!("toc-{theme}"));

        let nav_outline = rt
            .find_by_role("button", strings::OUTLINE)
            .expect("preview 大纲 button");
        assert!(nav_outline.focusable);
        let toc = rt
            .find_by_role("list", strings::TOC_LIST)
            .expect("named TOC list");
        assert_eq!(toc.role, "list");
        assert_eq!(toc.accessible_name.as_deref(), Some(strings::TOC_LIST));
        for heading in ["山间小记", "行前准备"] {
            let entry = rt
                .find_by_role_in(&toc.path, "button", heading)
                .unwrap_or_else(|err| panic!("{theme}: TOC entry {heading}: {err}"));
            assert!(entry.focusable);
            assert_eq!(entry.help.as_deref(), Some(strings::TOC_JUMP_HELP));
        }

        // Outline sheet on preview: named dialog, close button, named heading entries and
        // labelled statistics groups.
        tap_button(&mut rt, strings::OUTLINE);
        assert_a11y_clean(&rt, &format!("outline-sheet-{theme}"));
        let dialog = rt
            .find_by_role("dialog", strings::OUTLINE)
            .expect("named outline dialog");
        assert_eq!(dialog.accessible_name.as_deref(), Some(strings::OUTLINE));
        let close = rt
            .find_by_role_in(&dialog.path, "button", strings::CLOSE)
            .expect("named close button");
        assert!(close.focusable);
        for label in [
            strings::STATS_WORDS,
            strings::STATS_CHARS,
            strings::STATS_CHARS_NO_SPACES,
            strings::STATS_PARAGRAPHS,
        ] {
            let prefix = format!("{label}：");
            let elements = rt.elements();
            let group = elements
                .iter()
                .find(|element| {
                    !element.exiting
                        && element.role == "group"
                        && element.path.starts_with(&format!("{}/", dialog.path))
                        && element
                            .accessible_name
                            .as_deref()
                            .is_some_and(|name| name.starts_with(&prefix))
                })
                .unwrap_or_else(|| panic!("{theme}: stat group for {label:?}"));
            let value = &group.accessible_name.as_deref().unwrap()[prefix.len()..];
            assert!(
                !value.is_empty() && value.chars().all(|ch| ch.is_ascii_digit()),
                "{theme}: stat {label} name combines label and numeric value: {:?}",
                group.accessible_name
            );
            assert!(
                a11y_has(&rt, label),
                "{theme}: a11y tree includes stat label {label:?}"
            );
            let group_prefix = format!("{}/", group.path);
            assert!(
                elements.iter().any(|element| {
                    !element.exiting
                        && element.path.starts_with(&group_prefix)
                        && element.text.as_deref() == Some(label)
                }),
                "{theme}: stat {label:?} visible label"
            );
            assert!(
                elements.iter().any(|element| {
                    !element.exiting
                        && element.path.starts_with(&group_prefix)
                        && element.text.as_deref().is_some_and(|text| {
                            !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit())
                        })
                }),
                "{theme}: stat {label:?} visible value"
            );
        }
        for heading in ["山间小记", "行前准备"] {
            let entry = rt
                .find_by_role_in(&dialog.path, "button", heading)
                .unwrap_or_else(|err| panic!("{theme}: outline entry {heading}: {err}"));
            assert_eq!(entry.role, "button");
            assert!(entry.focusable);
            assert_eq!(entry.accessible_name.as_deref(), Some(heading));
            assert_eq!(entry.help.as_deref(), Some(strings::TOC_JUMP_HELP));
        }
        press_key(&mut rt, Key::Escape);
        advance(&mut rt, 0.35);
        assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
        assert!(
            rt.find_by_role("button", strings::OUTLINE)
                .expect("outline trigger")
                .focused
        );
        assert_a11y_clean(&rt, &format!("outline-closed-{theme}"));

        // Edit screen: 查找 + 大纲 buttons and the outline sheet over the editor.
        tap_button(&mut rt, strings::EDIT);
        assert_a11y_clean(&rt, &format!("edit-outline-{theme}"));
        let find = rt
            .find_by_role("button", strings::FIND)
            .expect("edit 查找 button");
        assert!(find.focusable);
        let edit_outline = rt
            .find_by_role("button", strings::OUTLINE)
            .expect("edit 大纲 button");
        assert!(edit_outline.focusable);
        tap_button(&mut rt, strings::OUTLINE);
        assert_a11y_clean(&rt, &format!("edit-outline-sheet-{theme}"));
        rt.click_by_role("button", strings::CLOSE);
        advance(&mut rt, 0.35);
        assert_a11y_clean(&rt, &format!("edit-outline-closed-{theme}"));

        // Empty outline sheet: named status copy, no heading entries.
        let empty = TempRoot::new("outline-a11y-empty");
        empty.file("plain.md", "没有标题的正文。\n");
        let mut rt = launch_local(empty.path(), dark);
        open_card(&mut rt, "plain.md");
        tap_button(&mut rt, strings::OUTLINE);
        assert_a11y_clean(&rt, &format!("outline-empty-{theme}"));
        let dialog = rt
            .find_by_role("dialog", strings::OUTLINE)
            .expect("empty outline dialog");
        let status = rt
            .find_by_role_in(&dialog.path, "status", strings::OUTLINE_EMPTY)
            .expect("named empty outline status");
        assert_eq!(status.role, "status");
        assert_eq!(
            status.accessible_name.as_deref(),
            Some(strings::OUTLINE_EMPTY)
        );
        assert!(has_text(&rt.elements(), strings::OUTLINE_EMPTY));
        let prefix = format!("{}/", dialog.path);
        assert!(
            rt.elements().iter().all(|element| element.exiting
                || element.role != "listitem"
                || !element.path.starts_with(&prefix)),
            "empty outline has no heading list items"
        );
    }
}

#[test]
fn find_panel_passes_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("find-a11y");
        root.file("note.md", "# 标题\n\nAlpha alpha ALPHA\n");
        let mut rt = launch_local(root.path(), dark);
        open_card(&mut rt, "note.md");
        tap_button(&mut rt, strings::EDIT);
        tap_button(&mut rt, strings::FIND);

        // Empty query panel: named search landmark, labelled inputs, disabled actions named.
        assert_a11y_clean(&rt, &format!("find-empty-{theme}"));
        let search = rt
            .find_by_role("search", strings::FIND_TITLE)
            .expect("named search landmark");
        assert_eq!(search.accessible_name.as_deref(), Some(strings::FIND_TITLE));
        for label in [strings::FIND_QUERY_LABEL, strings::FIND_REPLACE_LABEL] {
            let input = rt
                .find_by_role("textbox", label)
                .unwrap_or_else(|err| panic!("{theme}: find input {label}: {err}"));
            assert!(input.focusable);
            assert_eq!(input.accessible_name.as_deref(), Some(label));
        }
        for name in [
            strings::FIND_PREV,
            strings::FIND_NEXT,
            strings::FIND_CLOSE,
            strings::FIND_REPLACE,
            strings::FIND_REPLACE_ALL,
        ] {
            let button = rt
                .find_by_role_in(&search.path, "button", name)
                .unwrap_or_else(|err| panic!("{theme}: find button {name}: {err}"));
            assert_eq!(button.role, "button");
            assert_eq!(button.accessible_name.as_deref(), Some(name));
        }
        let case_switch = rt
            .find_by_role_in(&search.path, "switch", strings::FIND_CASE)
            .expect("named case switch");
        assert!(case_switch.focusable);
        assert_eq!(
            case_switch.accessible_name.as_deref(),
            Some(strings::FIND_CASE)
        );
        assert!(a11y_has(&rt, strings::FIND_CASE_GLYPH));

        // Matches: named status readout and enabled actions.
        type_text(&mut rt, "alpha");
        advance(&mut rt, 0.1);
        assert_a11y_clean(&rt, &format!("find-matches-{theme}"));
        let status = rt
            .find_by_role_in(&search.path, "status", "1/3")
            .expect("named match status");
        assert_eq!(status.role, "status");
        assert!(
            rt.find_by_role_in(&search.path, "button", strings::FIND_NEXT)
                .is_ok()
        );
        assert!(
            rt.find_by_role_in(&search.path, "button", strings::FIND_REPLACE_ALL)
                .is_ok()
        );

        // Case toggle on, then zero matches: 无匹配 named status, actions disabled.
        rt.click_by_role_in(&search.path, "switch", strings::FIND_CASE);
        advance(&mut rt, 0.2);
        let status = rt
            .find_by_role_in(&search.path, "status", "1/1")
            .expect("case-sensitive status");
        assert_eq!(status.role, "status");
        assert_a11y_clean(&rt, &format!("find-case-{theme}"));
        replace_text_input(&mut rt, strings::FIND_QUERY_LABEL, "zzz");
        assert_a11y_clean(&rt, &format!("find-no-match-{theme}"));
        let status = rt
            .find_by_role_in(&search.path, "status", strings::FIND_NO_MATCHES)
            .expect("no-match status");
        assert_eq!(status.role, "status");
        let replace = rt
            .find_by_role_in(&search.path, "button", strings::FIND_REPLACE)
            .expect("replace button");
        assert!(replace.disabled);
        assert!(!replace.focusable);

        press_key(&mut rt, Key::Escape);
        advance(&mut rt, 0.3);
        assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
        assert_a11y_clean(&rt, &format!("find-closed-{theme}"));
    }
}

#[test]
fn reading_mode_passes_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("reading-a11y");
        root.file(
            "note.md",
            "# 标题\n\n正文 [链接](https://example.test)\n\n- [ ] 待办事项\n",
        );
        let mut rt = launch_local(root.path(), dark);
        let p = StudyPalette::for_theme(dark);
        open_card(&mut rt, "note.md");

        // The new 阅读 button is named, focusable and sits alongside 大纲.
        let reading = rt
            .find_by_role("button", strings::READING)
            .unwrap_or_else(|err| panic!("{theme}: reading button: {err}"));
        assert!(reading.focusable);
        assert_eq!(reading.accessible_name.as_deref(), Some(strings::READING));
        assert_eq!(reading.fill, p.paper);
        assert_eq!(reading.border_color, Some(p.border));
        assert!(rt.find_by_role("button", strings::OUTLINE).is_ok());
        assert_a11y_clean(&rt, &format!("preview-reading-button-{theme}"));

        tap_button(&mut rt, strings::READING);
        assert_a11y_clean(&rt, &format!("reading-{theme}"));
        let exit = rt
            .find_by_role("button", strings::READING_EXIT)
            .unwrap_or_else(|err| panic!("{theme}: exit reading button: {err}"));
        assert!(exit.focusable);
        assert_eq!(exit.accessible_name.as_deref(), Some(strings::READING_EXIT));
        assert_eq!(exit.fill, p.accent);
        assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
        assert!(rt.find_by_role("button", strings::EDIT).is_err());
        assert!(a11y_has(&rt, strings::READING_EXIT));
        assert!(a11y_has(&rt, strings::PREVIEW_MAIN));

        press_key(&mut rt, Key::Escape);
        advance(&mut rt, 0.3);
        assert_a11y_clean(&rt, &format!("reading-exited-{theme}"));
        assert!(rt.find_by_role("button", strings::READING).is_ok());
        assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());
    }
}

#[test]
fn library_p3_tree_search_menus_and_dialogs_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("library-p3-a11y");
        root.file("根.md", "# 根\n");
        root.file("旅行/周末.md", "# 周末\n");
        root.file("旅行/日本/京都.md", "# 京都\n");
        let mut rt = launch_local(root.path(), dark);

        tap_button(&mut rt, &strings::expand_folder("日本"));
        assert_a11y_clean(&rt, &format!("library-p3-tree-{theme}"));

        replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
        assert_a11y_clean(&rt, &format!("library-p3-search-{theme}"));
        tap_button(&mut rt, strings::CLEAR_SEARCH);

        tap_button(&mut rt, strings::NEW);
        assert_a11y_clean(&rt, &format!("library-p3-new-menu-{theme}"));
        tap_button(&mut rt, strings::MENU_NEW_NOTE);
        assert_a11y_clean(&rt, &format!("library-p3-new-note-dialog-{theme}"));
        replace_text_input(&mut rt, strings::NAME_LABEL, "坏/名");
        tap_button(&mut rt, strings::CREATE);
        assert_a11y_clean(&rt, &format!("library-p3-validation-{theme}"));
        tap_button(&mut rt, strings::CANCEL);

        tap_button(&mut rt, &strings::action_label("旅行"));
        assert_a11y_clean(&rt, &format!("library-p3-folder-menu-{theme}"));
        tap_button(&mut rt, strings::MENU_RENAME);
        assert_a11y_clean(&rt, &format!("library-p3-rename-folder-{theme}"));
        tap_button(&mut rt, strings::CANCEL);

        tap_button(&mut rt, &strings::action_label("旅行"));
        tap_button(&mut rt, strings::MENU_DELETE);
        assert_a11y_clean(&rt, &format!("library-p3-delete-folder-{theme}"));
        tap_button(&mut rt, strings::CANCEL);

        tap_button(&mut rt, &strings::action_label("周末.md"));
        assert_a11y_clean(&rt, &format!("library-p3-note-menu-{theme}"));
        tap_button(&mut rt, strings::MENU_DELETE);
        assert_a11y_clean(&rt, &format!("library-p3-delete-note-{theme}"));
        tap_button(&mut rt, strings::CANCEL);
    }
}

#[test]
fn settings_share_sheets_and_notices_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("p4-a11y");
        root.file("山间小记.md", "# 山间小记\n\n正文。\n");
        let (mut rt, _clipboard) =
            launch_state_with_clipboard(State::new(root.path()), dark, WINDOW);

        // Library gear opens the named settings dialog with named radios, switch and headings.
        let gear = rt
            .find_by_role("button", strings::SETTINGS)
            .unwrap_or_else(|err| panic!("{theme}: settings gear: {err}"));
        assert!(gear.focusable);
        assert_eq!(gear.help.as_deref(), Some(strings::SETTINGS_HELP));
        tap_button(&mut rt, strings::SETTINGS);
        assert_a11y_clean(&rt, &format!("settings-dialog-{theme}"));
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("named settings dialog");
        assert_eq!(dialog.accessible_name.as_deref(), Some(strings::SETTINGS));
        assert!(rt.find_by_role("heading", strings::SETTINGS).is_ok());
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
                .unwrap_or_else(|err| panic!("{theme}: radio {name}: {err}"));
            assert!(radio.focusable);
            assert_eq!(radio.accessible_name.as_deref(), Some(name));
        }
        let switch = rt
            .find_by_role("switch", strings::WRAP_CODE_LABEL)
            .expect("wrap switch");
        assert!(switch.focusable);
        assert_eq!(
            switch.accessible_name.as_deref(),
            Some(strings::WRAP_CODE_LABEL)
        );
        let theme_entry = rt
            .find_by_role_in(&dialog.path, "button", strings::THEME)
            .unwrap_or_else(|err| panic!("{theme}: theme entry: {err}"));
        assert!(theme_entry.focusable);
        assert_eq!(theme_entry.accessible_name.as_deref(), Some(strings::THEME));
        assert_eq!(
            theme_entry.help.as_deref(),
            Some(strings::SETTINGS_THEME_HELP)
        );
        rt.click(&theme_entry.path);
        advance(&mut rt, 0.35);
        assert_a11y_clean(&rt, &format!("theme-selector-{theme}"));
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("named theme selector dialog");
        assert_eq!(selector.accessible_name.as_deref(), Some(strings::THEME));
        assert!(
            rt.find_by_role_in(&selector.path, "heading", strings::THEME)
                .is_ok()
        );
        for group in [strings::THEME_GROUP_LIGHT, strings::THEME_GROUP_DARK] {
            let heading = rt
                .find_by_role_in(&selector.path, "heading", group)
                .unwrap_or_else(|err| panic!("{theme}: theme group {group}: {err}"));
            assert_eq!(heading.level, Some(3));
        }
        let presets = theme::builtin_presets();
        assert_eq!(presets.len(), 37);
        for preset in &presets {
            let card = rt
                .find_by_role_in(&selector.path, "radio", &preset.name)
                .unwrap_or_else(|err| panic!("{theme}: theme card {}: {err}", preset.name));
            assert!(
                card.focusable,
                "{theme}: theme card {} focusable",
                preset.name
            );
            assert_eq!(
                card.accessible_name.as_deref(),
                Some(preset.name.as_str()),
                "{theme}: theme card {} accessible name",
                preset.name
            );
        }
        press_escape(&mut rt);
        assert_a11y_clean(&rt, &format!("theme-selector-closed-{theme}"));
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
        tap_button(&mut rt, strings::CLOSE);
        assert_a11y_clean(&rt, &format!("settings-closed-{theme}"));

        // Preview share sheet: named dialog, heading, filename and focusable action buttons.
        open_card(&mut rt, "山间小记.md");
        let share = rt
            .find_by_role("button", strings::SHARE)
            .unwrap_or_else(|err| panic!("{theme}: preview share: {err}"));
        assert!(share.focusable);
        assert_eq!(share.help.as_deref(), Some(strings::SHARE_HELP));
        assert_a11y_clean(&rt, &format!("preview-share-button-{theme}"));
        tap_button(&mut rt, strings::SHARE);
        assert_a11y_clean(&rt, &format!("share-sheet-preview-{theme}"));
        let sheet = rt
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .expect("named share sheet");
        assert_eq!(
            sheet.accessible_name.as_deref(),
            Some(strings::SHARE_SHEET_TITLE)
        );
        assert!(
            rt.find_by_role_in(&sheet.path, "heading", strings::SHARE_SHEET_TITLE)
                .is_ok()
        );
        assert!(a11y_has(&rt, "山间小记.md"));
        for action in [
            strings::COPY_MARKDOWN,
            strings::SHARE_MARKDOWN,
            strings::CANCEL,
        ] {
            let button = rt
                .find_by_role_in(&sheet.path, "button", action)
                .unwrap_or_else(|err| panic!("{theme}: sheet action {action}: {err}"));
            assert!(button.focusable);
        }
        tap_button(&mut rt, strings::CANCEL);
        assert_a11y_clean(&rt, &format!("share-sheet-closed-{theme}"));

        // Edit share sheet + copy status notice.
        tap_button(&mut rt, strings::EDIT);
        let share = rt
            .find_by_role("button", strings::SHARE)
            .unwrap_or_else(|err| panic!("{theme}: edit share: {err}"));
        assert!(share.focusable);
        tap_button(&mut rt, strings::SHARE);
        assert_a11y_clean(&rt, &format!("share-sheet-edit-{theme}"));
        tap_button(&mut rt, strings::COPY_MARKDOWN);
        advance(&mut rt, 0.05);
        assert_a11y_clean(&rt, &format!("copy-status-notice-{theme}"));
        let notice = rt
            .find_by_role("status", strings::COPIED_MARKDOWN)
            .expect("named copy status notice");
        assert_eq!(
            notice.accessible_name.as_deref(),
            Some(strings::COPIED_MARKDOWN)
        );

        // Share failure alert notice (host default sharer is unavailable).
        tap_button(&mut rt, strings::SHARE);
        tap_button(&mut rt, strings::SHARE_MARKDOWN);
        advance(&mut rt, 0.05);
        assert_a11y_clean(&rt, &format!("share-alert-notice-{theme}"));
        let alert = rt
            .find_by_role("alert", strings::SHARE_FAILED)
            .expect("named share failure alert");
        assert_eq!(
            alert.accessible_name.as_deref(),
            Some(strings::SHARE_FAILED)
        );
        tap_button(&mut rt, strings::BACK);
        assert_a11y_clean(&rt, &format!("library-after-actions-{theme}"));
    }
}

#[test]
fn theme_editor_validation_warnings_and_delete_sheets_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("theme-editor-a11y");
        root.file("山间小记.md", "# 山间小记\n\n正文。\n");
        let mut rt = launch_state(State::new(root.path()), dark);
        tap_button(&mut rt, strings::SETTINGS);
        tap_button(&mut rt, strings::THEME);
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        for action in [strings::THEME_COPY_CURRENT, strings::THEME_NEW_BLANK] {
            let button = rt
                .find_by_role_in(&selector.path, "button", action)
                .unwrap_or_else(|err| panic!("{theme}: selector action {action}: {err}"));
            assert!(button.focusable);
            assert_eq!(button.accessible_name.as_deref(), Some(action));
        }
        tap_button(&mut rt, strings::THEME_NEW_BLANK);
        assert_a11y_clean(&rt, &format!("theme-editor-blank-{theme}"));
        let editor = rt
            .find_by_role("dialog", strings::THEME_EDITOR_TITLE)
            .expect("theme editor dialog");
        assert_eq!(
            editor.accessible_name.as_deref(),
            Some(strings::THEME_EDITOR_TITLE)
        );
        let heading = rt
            .find_by_role_in(&editor.path, "heading", strings::THEME_EDITOR_TITLE)
            .expect("theme editor heading");
        assert_eq!(heading.level, Some(2));
        for label in strings::THEME_COLOR_LABELS
            .into_iter()
            .chain(strings::THEME_SYNTAX_LABELS)
        {
            let field = rt
                .find_by_role("textbox", label)
                .unwrap_or_else(|err| panic!("{theme}: colour field {label}: {err}"));
            assert!(field.focusable, "{theme}: colour field {label} focusable");
            assert_eq!(field.accessible_name.as_deref(), Some(label));
        }
        let light_label = strings::theme_category_label(strings::THEME_GROUP_LIGHT);
        let dark_label = strings::theme_category_label(strings::THEME_GROUP_DARK);
        for label in [&light_label, &dark_label] {
            let radio = rt
                .find_by_role("radio", label)
                .unwrap_or_else(|err| panic!("{theme}: category radio {label}: {err}"));
            assert!(radio.focusable);
        }
        let sample = rt
            .find_by_role("region", strings::THEME_EDITOR_PREVIEW_LABEL)
            .expect("sample card region");
        assert_eq!(
            sample.accessible_name.as_deref(),
            Some(strings::THEME_EDITOR_PREVIEW_LABEL)
        );

        // Validation errors are named alerts and keep the editor audited.
        focus_textbox(&mut rt, strings::NAME_LABEL);
        select_all(&mut rt);
        press_key(&mut rt, Key::Backspace);
        tap_button(&mut rt, strings::SAVE);
        assert_a11y_clean(&rt, &format!("theme-editor-name-error-{theme}"));
        assert!(
            rt.find_by_role("alert", strings::THEME_NAME_EMPTY).is_ok(),
            "{theme}: empty-name alert"
        );

        // Low-contrast warnings are named alerts too.
        replace_text_input(&mut rt, strings::NAME_LABEL, "审计主题");
        let paper = input_text(&rt, strings::THEME_COLOR_PAPER);
        replace_text_input(&mut rt, strings::THEME_COLOR_INK, &paper);
        replace_text_input(&mut rt, strings::THEME_COLOR_BORDER, &paper);
        advance(&mut rt, 0.1);
        assert_a11y_clean(&rt, &format!("theme-editor-warnings-{theme}"));
        assert!(
            rt.find_by_role("alert", strings::THEME_CONTRAST_TEXT_WARNING)
                .is_ok()
        );
        assert!(
            rt.find_by_role("alert", strings::THEME_CONTRAST_BORDER_WARNING)
                .is_ok()
        );
        tap_button(&mut rt, strings::SAVE);
        assert!(
            rt.find_by_role("dialog", strings::THEME_EDITOR_TITLE)
                .is_err()
        );
        assert_a11y_clean(&rt, &format!("theme-selector-custom-card-{theme}"));

        let delete_label = strings::theme_delete_label("审计主题");
        let delete = rt
            .find_by_role("button", &delete_label)
            .expect("custom theme delete affordance");
        assert!(delete.focusable);
        assert_eq!(
            delete.accessible_name.as_deref(),
            Some(delete_label.as_str())
        );
        rt.focus_by_role("button", &delete_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        assert!(
            rt.find_by_role("dialog", strings::THEME_DELETE_TITLE)
                .is_ok(),
            "{theme}: delete confirmation opens via keyboard"
        );
        assert_a11y_clean(&rt, &format!("theme-delete-confirm-{theme}"));
        let confirm = rt
            .find_by_role("dialog", strings::THEME_DELETE_TITLE)
            .expect("delete confirm dialog");
        let cancel = rt
            .find_by_role_in(&confirm.path, "button", strings::CANCEL)
            .expect("delete cancel button");
        assert!(cancel.focusable);
        let confirm_button = rt
            .find_by_role_in(&confirm.path, "button", strings::THEME_DELETE_CONFIRM)
            .expect("delete confirm button");
        assert!(confirm_button.focusable);
        press_escape(&mut rt);
        assert_a11y_clean(&rt, &format!("theme-delete-cancelled-{theme}"));
        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::THEME).is_err());
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
        press_escape(&mut rt);
        assert_a11y_clean(&rt, &format!("settings-closed-after-editor-{theme}"));
    }
}

#[test]
fn theme_file_import_export_actions_and_notices_pass_accessibility_audit_in_both_themes() {
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let root = TempRoot::new("theme-files-a11y");
        root.file("山间小记.md", "# 山间小记\n\n正文。\n");
        let store = amarkdown::settings::MemorySettings::new();
        use amarkdown::settings::SettingsStore as _;
        let mut palette = StudyPalette::for_theme(dark);
        palette.canvas = color(if dark { "#0b1220" } else { "#dbe4ff" });
        let existing = theme::CustomTheme::new(
            "custom:a11y-export",
            "审计导出",
            theme::ThemeCategory::Light,
            palette,
            theme::ThemeSyntaxPalette::from_kit(&theme::study_kit(true)),
        );
        store
            .set(
                amarkdown::settings::KEY_CUSTOM_THEMES,
                &theme::custom_themes_to_json(std::slice::from_ref(&existing)),
            )
            .unwrap();
        let imported = theme::CustomTheme::new(
            "custom:a11y-import",
            "审计导入",
            theme::ThemeCategory::Light,
            palette,
            existing.syntax,
        );
        let io = FakeThemeFileIo::new();
        io.queue_open(amarkdown::theme_file::ThemeFileOpenOutcome::Opened(
            amarkdown::theme_file::theme_file_to_json(&imported).into_bytes(),
        ));
        io.queue_save(amarkdown::theme_file::ThemeFileSaveOutcome::Saved);
        let state =
            State::with_settings(NotesRoot::local(LocalDir::new(root.path())), store.clone())
                .with_theme_file_io(io.clone());
        let mut rt = launch_state(state, dark);
        tap_button(&mut rt, strings::SETTINGS);
        tap_button(&mut rt, strings::THEME);
        let selector = rt
            .find_by_role("dialog", strings::THEME)
            .expect("theme selector");
        for action in [
            strings::THEME_IMPORT.to_owned(),
            strings::theme_export_label(&existing.name),
        ] {
            let button = rt
                .find_by_role_in(&selector.path, "button", &action)
                .unwrap_or_else(|err| panic!("{theme}: selector action {action}: {err}"));
            assert!(button.focusable);
            assert_eq!(button.accessible_name.as_deref(), Some(action.as_str()));
        }
        assert_a11y_clean(&rt, &format!("theme-files-selector-{theme}"));

        tap_button(&mut rt, strings::THEME_IMPORT);
        let imported_notice = strings::theme_imported(&imported.name);
        let notice = rt
            .find_by_role("status", &imported_notice)
            .expect("named import success status");
        assert_eq!(
            notice.accessible_name.as_deref(),
            Some(imported_notice.as_str())
        );
        assert_a11y_clean(&rt, &format!("theme-file-import-status-{theme}"));

        io.queue_open(amarkdown::theme_file::ThemeFileOpenOutcome::Failed(
            amarkdown::theme_file::ThemeFileIoError::ReadFailed,
        ));
        tap_button(&mut rt, strings::THEME_IMPORT);
        let alert = rt
            .find_by_role("alert", strings::THEME_IMPORT_READ_FAILED)
            .expect("named import failure alert");
        assert_eq!(
            alert.accessible_name.as_deref(),
            Some(strings::THEME_IMPORT_READ_FAILED)
        );
        assert_a11y_clean(&rt, &format!("theme-file-import-alert-{theme}"));

        let export_label = strings::theme_export_label(&existing.name);
        rt.focus_by_role("button", &export_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        let exported_notice = strings::theme_exported(&existing.name);
        let notice = rt
            .find_by_role("status", &exported_notice)
            .expect("named export success status");
        assert_eq!(
            notice.accessible_name.as_deref(),
            Some(exported_notice.as_str())
        );
        assert_a11y_clean(&rt, &format!("theme-file-export-status-{theme}"));

        io.queue_save(amarkdown::theme_file::ThemeFileSaveOutcome::Failed(
            amarkdown::theme_file::ThemeFileIoError::WriteFailed,
        ));
        rt.focus_by_role("button", &export_label);
        rt.frame(0.0);
        press_key(&mut rt, Key::Enter);
        pump(&mut rt);
        let alert = rt
            .find_by_role("alert", strings::THEME_EXPORT_WRITE_FAILED)
            .expect("named export failure alert");
        assert_eq!(
            alert.accessible_name.as_deref(),
            Some(strings::THEME_EXPORT_WRITE_FAILED)
        );
        assert_a11y_clean(&rt, &format!("theme-file-export-alert-{theme}"));

        press_escape(&mut rt);
        assert!(rt.find_by_role("dialog", strings::THEME).is_err());
        assert!(
            rt.find_by_role("alert", strings::THEME_EXPORT_WRITE_FAILED)
                .is_err()
        );
        press_escape(&mut rt);
        assert_a11y_clean(&rt, &format!("theme-file-settings-closed-{theme}"));
    }
}
