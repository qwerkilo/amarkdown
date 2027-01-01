//! Ticket 02 acceptance tests, driven through the single headless Rune app seam: the real app
//! starts on the 「我的笔记」 library, lists a local notes root, opens documents in the preview
//! and navigates back.

use std::path::{Path, PathBuf};
use std::process::Command;

use amarkdown::theme::StudyPalette;
use amarkdown::{State, strings};
use rune::{ElementInfo, Runtime};
use rune_json::Value as Json;

mod common;

use common::*;

fn card(rt: &Runtime<State>, name: &str) -> ElementInfo {
    rt.find_by_role("button", name)
        .unwrap_or_else(|err| panic!("file card {name:?}: {err}"))
}

fn library_fixture() -> TempRoot {
    let root = TempRoot::new("fixture");
    root.file("README.md", "# 根目录笔记\n\n根目录里的说明。\n");
    root.file(
        "旅行/周末露营清单.md",
        "# 周末露营清单\n\n周六出发，营地信号差。\n",
    );
    root.file("旅行/京都四日.md", "# 京都四日\n\n清晨的寺院。\n");
    root.file("项目/发布清单.md", "# 发布清单\n\n- 打包\n- 上传\n");
    root
}

// ---------------------------------------------------------------------------------------------
// Slice 1: library-first launch, grouped cards, open preview, back to library.
// ---------------------------------------------------------------------------------------------

#[test]
fn library_groups_cards_and_navigates_to_preview_and_back() {
    let root = library_fixture();
    let mut rt = launch_in(root.path());
    let elements = rt.elements();

    // Library surface, not the document preview.
    assert_eq!(by_key(&elements, "app").fill, color("#edf0eb"));
    let title = text_exact(&elements, strings::LIB_TITLE);
    assert_eq!(title.role, "heading");
    let style = title.text_style.as_ref().expect("library title style");
    assert!(
        (style.size - 26.0).abs() < 0.05,
        "title size {}",
        style.size
    );
    assert!(
        (style.weight - 800.0).abs() < 0.05,
        "title weight {}",
        style.weight
    );
    let path_pill = text_exact(&elements, strings::LIB_PATH);
    assert_eq!(
        path_pill.text_color,
        Some(color("#0e6b4f")),
        "path pill accent ink"
    );
    assert!(
        !has_text(&elements, "山间小记"),
        "preview must not be the first screen"
    );
    // Document autosave status belongs to document surfaces, not the library homepage.
    assert!(
        rt.find_by_role("status", strings::SAVED).is_err(),
        "library homepage must not show document autosave status"
    );
    // Homepage controls meet the Android 48dp touch-target floor.
    for (name, min) in [(strings::NEW, 48.0), (strings::SETTINGS, 48.0)] {
        let button = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(
            button.rect[2] >= min && button.rect[3] >= min,
            "{name} touch target too small: {:?}",
            button.rect
        );
    }
    let search_field = by_key(&elements, "library-search-field");
    assert!(
        search_field.rect[3] >= 48.0,
        "search field touch height too small: {:?}",
        search_field.rect
    );
    let path_pill = by_key(&elements, "library-path-pill");
    assert!(
        path_pill.rect[3] >= 48.0,
        "path pill touch height too small: {:?}",
        path_pill.rect
    );
    for name in [
        strings::collapse_folder("旅行"),
        strings::folder_action_label("旅行", "旅行"),
    ] {
        let button = rt
            .find_by_role("button", &name)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(
            button.rect[2] >= 48.0 && button.rect[3] >= 48.0,
            "{name} touch target too small: {:?}",
            button.rect
        );
    }

    // Folders grouped with headers and counts; root group last.
    for folder in ["旅行", "项目", "根目录"] {
        let header = elements
            .iter()
            .find(|element| {
                element.role == "heading"
                    && element.level == Some(2)
                    && element.accessible_name.as_deref() == Some(folder)
            })
            .unwrap_or_else(|| panic!("folder heading {folder:?}"));
        assert!(header.rect[2] > 20.0);
    }
    assert!(has_text(&elements, "2 个文件"), "旅行 count");
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.text.as_deref() == Some("1 个文件"))
            .count(),
        2,
        "项目 and 根目录 counts"
    );
    let travel = rt.find_by_role("heading", "旅行").expect("travel heading");
    let project = rt.find_by_role("heading", "项目").expect("project heading");
    let root_header = rt
        .find_by_role("heading", strings::ROOT_GROUP)
        .expect("root group heading");
    assert!(
        travel.rect[1] < project.rect[1],
        "folders sorted before root"
    );
    assert!(
        project.rect[1] < root_header.rect[1],
        "root group after folders"
    );
    for (folder, header) in [("旅行", travel), ("项目", project), ("根目录", root_header)] {
        assert!(
            header.rect[3] > 10.0 && header.rect[3] < 100.0,
            "{folder} header rect {:?}",
            header.rect
        );
    }
    for name in ["周末露营清单.md", "京都四日.md", "发布清单.md", "README.md"] {
        let file = card(&rt, name);
        assert_eq!(file.role, "button");
        assert!(file.focusable, "{name} card is keyboard reachable");
        assert!(file.rect[2] > 250.0, "{name} card spans the column");
        assert!(has_text(&elements, name), "{name} visible name");
    }

    // No file open yet: plain thin-border cards, no accent check dot.
    let readme = card(&rt, "README.md");
    assert_eq!(readme.fill, color("#fbfcf9"), "white paper card");
    assert_eq!(
        readme.border_color,
        Some(color("#dde4dc")),
        "hairline border"
    );
    assert!(
        readme.radius >= 14.0,
        "rounded card radius {}",
        readme.radius
    );
    assert!(
        !elements.iter().any(|element| element
            .key
            .as_deref()
            .is_some_and(|key| key.starts_with("file-check-"))),
        "no current-file check dot before opening a file"
    );

    // Tap a file card: enter that document's preview.
    rt.click_by_role("button", "周末露营清单.md");
    pump(&mut rt);
    let preview = rt.elements();
    let heading = text_exact(&preview, "周末露营清单");
    assert_eq!(heading.role, "heading");
    assert_eq!(heading.level, Some(1));
    assert!(has_text(&preview, "周六出发，营地信号差。"));
    assert!(
        !has_text(&preview, strings::LIB_TITLE),
        "library replaced by preview"
    );
    assert_eq!(
        rt.state.session.doc().map(|d| d.rel_path.as_str()),
        Some("旅行/周末露营清单.md")
    );
    assert!(rt.find_by_role("button", strings::BACK).is_ok());
    // Preview meta row classifies the document by its real library folder and shows its path/size.
    let category = by_key(&preview, "preview-category-text");
    assert_eq!(category.text.as_deref(), Some("旅行"));
    let saved = root.read_text("旅行/周末露营清单.md");
    let expected_meta = format!(
        "旅行/周末露营清单.md · {} · {}",
        strings::size_label(saved.len() as u64),
        strings::word_count(15)
    );
    assert!(
        has_text(&preview, &expected_meta),
        "preview meta row shows real path, size and exact word count: {expected_meta:?}"
    );

    // Back returns to the library with the opened file marked by accent border + check dot.
    rt.click("nav-back");
    pump(&mut rt);
    let library = rt.elements();
    assert!(
        has_text(&library, strings::LIB_TITLE),
        "back on the library"
    );
    let current = card(&rt, "周末露营清单.md");
    assert_eq!(
        current.border_color,
        Some(color("#0e6b4f")),
        "current accent border"
    );
    assert_eq!(current.fill, color("#fbfcf9"));
    let check = library
        .iter()
        .find(|element| {
            element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("file-check-"))
        })
        .expect("current check dot");
    assert_eq!(check.fill, color("#0e6b4f"), "accent check dot");
    assert!(check.rect[2] > 18.0 && check.rect[2] < 26.0);
    // The current card's meta line carries the autosave status (design C).
    let card_path = format!("{}/", current.path);
    assert!(
        library.iter().any(|element| {
            element.path.starts_with(&card_path)
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.ends_with(&format!("· {}", strings::SAVED)))
        }),
        "current card meta includes autosave status"
    );
    let other = card(&rt, "京都四日.md");
    assert_eq!(
        other.border_color,
        Some(color("#dde4dc")),
        "other cards stay hairline"
    );
    assert!(
        library
            .iter()
            .filter(|element| element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("file-check-")))
            .count()
            == 1,
        "only one current file marked"
    );
}

#[test]
fn default_root_opens_library_with_preview_fixture_listed() {
    let rt = launch_default();
    let elements = rt.elements();
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, strings::LIB_PATH));
    assert!(has_text(&elements, strings::ROOT_GROUP));
    assert!(rt.find_by_role("button", "preview.md").is_ok());
    for name in [strings::BACK, strings::OUTLINE] {
        assert!(
            rt.find_by_role("button", name).is_err(),
            "{name} belongs to preview, not library"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Slice 2: empty states, listing errors, unreadable/missing file banners.
// ---------------------------------------------------------------------------------------------

#[test]
fn empty_root_shows_clear_empty_state_instead_of_blank_page() {
    let root = TempRoot::new("empty");
    let rt = launch_in(root.path());
    let elements = rt.elements();

    assert!(
        has_text(&elements, strings::LIB_TITLE),
        "library chrome still shown"
    );
    assert!(has_text(&elements, strings::LIB_PATH));
    let empty = by_key(&elements, "library-empty");
    assert_eq!(empty.role, "status");
    assert!(has_text(&elements, strings::LIB_EMPTY_TITLE));
    assert!(has_text(&elements, strings::LIB_EMPTY_BODY));
    let body = text_exact(&elements, strings::LIB_EMPTY_BODY);
    assert!(
        body.rect[2] > 200.0 && body.rect[3] > 15.0,
        "empty message laid out: {:?}",
        body.rect
    );
    assert!(
        !elements.iter().any(|element| element.role == "button"
            && element
                .label
                .as_deref()
                .is_some_and(|label| label.ends_with(".md"))),
        "no file cards in an empty library"
    );
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains(strings::LIB_EMPTY_TITLE), "a11y empty title");
    assert!(a11y.contains("还没有笔记"), "a11y empty message");
}

#[test]
fn empty_subfolder_shows_folder_header_with_zero_count_and_empty_message() {
    let root = TempRoot::new("empty-folder");
    root.file("README.md", "# 说明\n");
    root.dir("空文件夹");
    let rt = launch_in(root.path());
    let elements = rt.elements();

    assert!(has_text(&elements, strings::LIB_TITLE));
    let header = by_key(&elements, "folder-empty-空文件夹");
    assert_eq!(header.role, "status");
    assert!(has_text(&elements, "空文件夹"), "empty folder header shown");
    assert!(has_text(&elements, "0 个文件"), "empty folder count");
    assert!(
        has_text(&elements, strings::FOLDER_EMPTY),
        "empty folder message"
    );
    assert!(rt.find_by_role("button", "README.md").is_ok());
    let folder_header = by_key(&elements, "folder-header-空文件夹");
    assert!(
        folder_header.rect[1] < header.rect[1],
        "header above empty message"
    );
}

#[test]
fn missing_notes_root_shows_error_state_and_retry_recovers() {
    let root = TempRoot::new("missing-root");
    let missing = root.path().join("gone");
    let mut rt = launch_in(&missing);
    let elements = rt.elements();

    // Non-blocking: the library chrome stays and the error is announced.
    assert!(has_text(&elements, strings::LIB_TITLE));
    assert!(has_text(&elements, strings::LIB_PATH));
    let state = by_key(&elements, "library-error-state");
    assert_eq!(state.role, "alert");
    assert!(has_text(&elements, strings::LIB_ERROR_TITLE));
    assert!(has_text(&elements, strings::LIB_ERROR_MISSING));
    assert!(rt.find_by_role("button", strings::RETRY).is_ok());
    assert!(rt.find("library-empty").is_none());
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::LIB_ERROR_MISSING)
    );

    // Once the folder exists, the retry button reloads the library through the provider.
    std::fs::create_dir_all(&missing).unwrap();
    std::fs::write(missing.join("恢复.md"), "# 恢复了\n\n又能看了。\n").unwrap();
    rt.click("library-retry");
    pump(&mut rt);
    let recovered = rt.elements();
    assert!(
        !has_text(&recovered, strings::LIB_ERROR_TITLE),
        "error state cleared"
    );
    assert!(has_text(&recovered, strings::LIB_TITLE));
    assert!(has_text(&recovered, "恢复.md"));
    rt.click_by_role("button", "恢复.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_eq!(text_exact(&preview, "恢复了").role, "heading");
}

#[test]
fn missing_file_on_tap_shows_non_blocking_banner_and_library_stays_usable() {
    let root = library_fixture();
    let mut rt = launch_in(root.path());
    std::fs::remove_file(root.path().join("旅行/京都四日.md")).unwrap();

    rt.click_by_role("button", "京都四日.md");
    pump(&mut rt);
    let elements = rt.elements();

    // Still on the library; an alert banner explains the failure without blocking the list.
    assert!(has_text(&elements, strings::LIB_TITLE), "library remains");
    assert!(
        !has_text(&elements, "京都四日"),
        "must not enter an empty preview"
    );
    let banner = by_key(&elements, "library-error");
    assert_eq!(banner.role, "alert");
    assert!(has_text(&elements, strings::OPEN_ERROR_TITLE));
    let expected = strings::open_error("京都四日.md", amarkdown::files::FileError::NotFound);
    assert!(
        has_text(&elements, &expected),
        "banner explains missing file"
    );
    assert!(has_text_containing(&elements, "京都四日.md"));
    assert!(rt.find_by_role("button", strings::DISMISS).is_ok());
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Library);
    assert!(rt.state.session.doc().is_none());

    // Other cards still work while the banner is up; opening one clears the banner.
    rt.click_by_role("button", "周末露营清单.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_eq!(text_exact(&preview, "周末露营清单").role, "heading");
    assert!(rt.find("library-error").is_none());

    // Back returns to the library; the stale missing-file card is still listed, tapping it
    // shows the banner again, and dismiss clears it.
    rt.click("nav-back");
    pump(&mut rt);
    rt.click_by_role("button", "京都四日.md");
    pump(&mut rt);
    assert!(rt.find("library-error").is_some());
    rt.click("library-error-dismiss");
    pump(&mut rt);
    let dismissed = rt.elements();
    assert!(rt.find("library-error").is_none(), "dismiss clears banner");
    assert!(has_text(&dismissed, strings::LIB_TITLE));
    assert!(rt.find_by_role("button", "README.md").is_ok());
}

#[test]
fn corrupt_utf8_file_shows_unreadable_error_message_instead_of_crashing() {
    let root = TempRoot::new("corrupt");
    root.file("good.md", "# 好文件\n\n正文。\n");
    root.write_bytes("broken.md", &[0xff, 0xfe, 0x00, 0x80]);
    let mut rt = launch_in(root.path());

    assert!(has_text(&rt.elements(), "broken.md"));
    rt.click_by_role("button", "broken.md");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::LIB_TITLE));
    let expected = strings::open_error("broken.md", amarkdown::files::FileError::Unreadable);
    assert!(has_text(&elements, &expected), "unreadable reason shown");
    assert!(has_text_containing(&elements, "文件已损坏"));
    assert!(has_text(&elements, strings::OPEN_ERROR_TITLE));
    rt.click_by_role("button", "good.md");
    pump(&mut rt);
    assert_eq!(text_exact(&rt.elements(), "好文件").role, "heading");
}

// ---------------------------------------------------------------------------------------------
// Slice 3: virtualization for large folders, scroll restoration, a11y + CLI PNG/tree.
// ---------------------------------------------------------------------------------------------

fn visible_file_cards(elements: &[ElementInfo], viewport_bottom: f32) -> Vec<&ElementInfo> {
    elements
        .iter()
        .filter(|element| {
            element.role == "button"
                && element
                    .key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("file-card-"))
                && element
                    .label
                    .as_deref()
                    .is_some_and(|label| label.ends_with(".md"))
                && element.rect[1] >= 90.0
                && element.rect[1] + element.rect[3] <= viewport_bottom - 4.0
        })
        .collect()
}

fn scroll_library_to(rt: &mut Runtime<State>, target: f32) {
    for _ in 0..400 {
        let offset = rt
            .scroll_offset_f64("library-scroll")
            .map(|(_, y)| y)
            .unwrap_or(0.0) as f32;
        if offset >= target {
            break;
        }
        let step = ((target - offset) * 0.5).clamp(120.0, 1200.0);
        rt.wheel(195.0, 500.0, -step);
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn large_folder_is_virtualized_with_bounded_element_tree_and_scrolling() {
    let root = TempRoot::new("large");
    root.dir("大目录");
    for index in 0..3000 {
        root.file(
            &format!("大目录/note-{index:04}.md"),
            &format!("# 笔记 {index:04}\n\n内容 {index:04}。\n"),
        );
    }

    let mut rt = launch_in(root.path());
    rt.set_wheel_glide(false);
    let elements = rt.elements();
    assert!(has_text(&elements, "大目录"));
    assert!(has_text(&elements, "3000 个文件"));
    assert!(has_text(&elements, "note-0000.md"), "first row mounted");
    assert!(
        !has_text(&elements, "note-2999.md"),
        "far row not mounted at top"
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
    assert!(
        (8..80).contains(&cards),
        "only a window of cards mounted for 3000 files: {cards}"
    );
    assert!(
        elements.len() < 600,
        "element tree stays bounded: {} elements for 3000 files",
        elements.len()
    );
    let (_, max_y) = rt
        .scroll_max_f64("library-scroll")
        .expect("library scroll range");
    assert!(
        max_y > 150_000.0,
        "virtual extent covers all 3001 rows: {max_y}"
    );

    // Scroll deep into the folder: far rows mount, early rows unmount, tree stays bounded.
    scroll_library_to(&mut rt, 150_000.0);
    let offset = rt.scroll_offset_f64("library-scroll").unwrap().1;
    assert!(
        offset > 120_000.0,
        "wheel scrolled the virtual list: {offset}"
    );
    let deep = rt.elements();
    assert!(
        deep.iter().any(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("note-2"))
        }),
        "deep rows are mounted after scrolling to {offset}"
    );
    assert!(!has_text(&deep, "note-0000.md"), "early rows unmounted");
    assert!(
        deep.len() < 600,
        "element tree bounded deep in the list: {} elements",
        deep.len()
    );
    let deep_cards = deep
        .iter()
        .filter(|element| {
            element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("file-card-"))
        })
        .count();
    assert!(
        (8..80).contains(&deep_cards),
        "deep mounted cards: {deep_cards}"
    );

    // A deep card still opens the right document.
    let deep_card = visible_file_cards(&deep, WINDOW.1)
        .into_iter()
        .next()
        .expect("a visible deep file card")
        .clone();
    let name = deep_card.label.clone().unwrap();
    let index = name
        .trim_start_matches("note-")
        .trim_end_matches(".md")
        .to_owned();
    rt.click(deep_card.key.as_deref().expect("card key"));
    pump(&mut rt);
    let preview = rt.elements();
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some(name.as_str())
    );
    let heading = format!("笔记 {index}");
    assert!(
        has_text(&preview, &heading),
        "opened deep card {name:?} renders its heading {heading:?}"
    );
    assert!(rt.find("preview-card").is_some());
}

#[test]
fn returning_from_preview_restores_library_scroll_and_marks_current_card() {
    let root = TempRoot::new("scroll-restore");
    for index in 0..60 {
        root.file(
            &format!("note-{index:02}.md"),
            &format!("# 笔记 {index:02}\n\n正文 {index:02}。\n"),
        );
    }
    let mut rt = launch_in(root.path());
    rt.set_wheel_glide(false);
    scroll_library_to(&mut rt, 900.0);
    let before = rt.scroll_offset_f64("library-scroll").unwrap().1;
    assert!(before > 600.0, "scrolled down before opening: {before}");
    let elements = rt.elements();
    let cards = visible_file_cards(&elements, WINDOW.1);
    assert!(!cards.is_empty(), "visible cards after scrolling");
    let picked = cards[0].clone();
    let name = picked.label.clone().unwrap();
    let key = picked.key.clone().unwrap();

    let index = name
        .trim_start_matches("note-")
        .trim_end_matches(".md")
        .to_owned();
    rt.click(&key);
    pump(&mut rt);
    let preview = rt.elements();
    let heading = format!("笔记 {index}");
    assert!(has_text(&preview, &heading), "preview shows {heading:?}");
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some(name.as_str())
    );

    rt.click("nav-back");
    pump(&mut rt);
    let after = rt.scroll_offset_f64("library-scroll").unwrap().1;
    assert!(
        (after - before).abs() < 4.0,
        "library scroll restored: before {before}, after {after}"
    );
    let library = rt.elements();
    assert!(has_text(&library, strings::LIB_TITLE));
    let current = card(&rt, &name);
    assert_eq!(current.border_color, Some(color("#0e6b4f")));
    let check = library
        .iter()
        .find(|element| {
            element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("file-check-"))
        })
        .expect("check dot on current card after return");
    assert_eq!(check.fill, color("#0e6b4f"));
}

// ---------------------------------------------------------------------------------------------
// Slice 4: library accessibility, CLI PNG + tree JSON, current marker PNG.
// ---------------------------------------------------------------------------------------------

struct CliRun {
    dir: PathBuf,
    png: PathBuf,
    tree: Json,
}

impl Drop for CliRun {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run_cli(tag: &str, args: &[&str], envs: &[(&str, &str)]) -> CliRun {
    let dir = std::env::temp_dir().join(format!("amarkdown-lib-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for headless run");
    let png = dir.join("snap.png");
    let tree_path = dir.join("tree.json");
    let mut command = Command::new(env!("CARGO_BIN_EXE_amarkdown"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("AMARKDOWN_ROOT")
        .env_remove(amarkdown::app::THEME_PRESET_ENV)
        .env_remove("AMARKDOWN_OPEN");
    command
        .arg("--snap")
        .arg(&png)
        .arg("--tree")
        .arg(&tree_path)
        .arg("--theme")
        .arg("light")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("spawn amarkdown headless binary");
    assert!(
        output.status.success(),
        "amarkdown {args:?} failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let tree_text = std::fs::read_to_string(&tree_path).expect("--tree writes tree.json");
    let tree = rune_json::parse_owned(&tree_text).expect("tree.json is valid JSON");
    CliRun { dir, png, tree }
}

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

fn j_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("element rect");
    [
        match &rect[0] {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect number"),
        },
        match &rect[1] {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect number"),
        },
        match &rect[2] {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect number"),
        },
        match &rect[3] {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect number"),
        },
    ]
}

fn tree_elements(tree: &Json) -> &[Json] {
    tree.get("elements")
        .and_then(Json::as_array)
        .expect("tree elements")
}

fn j_find_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "key") == Some(key))
        .unwrap_or_else(|| panic!("tree element with key {key:?}"))
}

fn png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = std::fs::read(path).expect("PNG readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
    let image = cache.load(bytes);
    let [width, height] = image.wait().expect("PNG decodes");
    let (decoded_w, decoded_h, rgba) = image
        .pixels()
        .to_rgba()
        .expect("PNG pixels readable as RGBA");
    assert_eq!((decoded_w, decoded_h), (width, height));
    (width, height, rgba)
}

fn rgb(hex_color: &str) -> [u8; 3] {
    let h = hex_color.trim_start_matches('#');
    [
        u8::from_str_radix(&h[0..2], 16).unwrap(),
        u8::from_str_radix(&h[2..4], 16).unwrap(),
        u8::from_str_radix(&h[4..6], 16).unwrap(),
    ]
}

fn count_rgb(rgba: &[u8], target: [u8; 3]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[..3] == target[..])
        .count()
}

fn count_rgb_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    target: [u8; 3],
) -> usize {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            if rgba[i..i + 3] == target {
                count += 1;
            }
        }
    }
    count
}

fn pixel_at(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * width + x) * 4) as usize;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

#[test]
fn library_accessibility_exposes_title_groups_cards_and_controls() {
    let root = library_fixture();
    let rt = launch_in(root.path());
    assert!(
        rt.find_by_role("navigation", strings::LIB_NAV).is_ok(),
        "library header landmark"
    );
    let new_button = rt
        .find_by_role("button", strings::NEW)
        .expect("new button by role + name");
    assert!(new_button.focusable);
    assert_eq!(new_button.accessible_name.as_deref(), Some(strings::NEW));
    let search = rt
        .find_by_role("textbox", strings::SEARCH_NOTES)
        .expect("search textbox by role + label");
    assert!(search.focusable);
    assert_eq!(
        search.accessible_name.as_deref(),
        Some(strings::SEARCH_NOTES)
    );

    let title = rt
        .find_by_role("heading", strings::LIB_TITLE)
        .expect("library title heading");
    assert_eq!(title.level, Some(1));
    for folder in ["旅行", "项目", "根目录"] {
        let heading = rt
            .find_by_role("heading", folder)
            .unwrap_or_else(|err| panic!("folder heading {folder}: {err}"));
        assert_eq!(heading.level, Some(2));
    }
    for name in ["周末露营清单.md", "京都四日.md", "发布清单.md", "README.md"] {
        let card = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("file card {name}: {err}"));
        assert!(card.focusable);
        assert_eq!(card.label.as_deref(), Some(name));
        assert_eq!(card.accessible_name.as_deref(), Some(name));
        assert!(card.rect[2] > 250.0);
    }

    let a11y = rt.accessibility_json().to_string();
    let action_travel = strings::action_label("旅行");
    let collapse_travel = strings::collapse_folder("旅行");
    for expected in [
        strings::LIB_TITLE,
        strings::LIB_PATH,
        strings::LIB_NAV,
        strings::NEW,
        strings::SEARCH_NOTES,
        action_travel.as_str(),
        collapse_travel.as_str(),
        "旅行",
        "项目",
        "根目录",
        "2 个文件",
        "周末露营清单.md",
        "京都四日.md",
        "发布清单.md",
        "README.md",
    ] {
        assert!(
            a11y.contains(expected),
            "accessibility tree missing {expected:?}"
        );
    }
}

#[test]
fn headless_cli_renders_library_png_and_tree_with_groups_and_current_marker() {
    let root = library_fixture();
    let root_str = root.path().to_str().expect("utf-8 temp path");

    // 1. Startup library snapshot through the real binary: PNG + element tree JSON.
    let run = run_cli(
        "library",
        &["--size", "390x844", "--scale", "1"],
        &[("AMARKDOWN_ROOT", root_str)],
    );
    assert_eq!(
        run.tree.get("title").and_then(Json::as_str),
        Some("AMarkdown")
    );
    let elements = tree_elements(&run.tree);
    let all_text = elements
        .iter()
        .filter_map(|element| j_str(element, "text"))
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        strings::LIB_TITLE,
        strings::LIB_PATH,
        "旅行",
        "项目",
        "根目录",
        "2 个文件",
        "1 个文件",
        "周末露营清单.md",
        "京都四日.md",
        "发布清单.md",
        "README.md",
    ] {
        assert!(
            all_text.contains(expected),
            "library tree text missing {expected:?}"
        );
    }
    let title = j_find_key(elements, "library-title");
    assert_eq!(j_str(title, "role"), Some("heading"));
    let travel_header = j_find_key(elements, "folder-header-旅行");
    let project_header = j_find_key(elements, "folder-header-项目");
    let root_header = elements
        .iter()
        .find(|element| {
            j_str(element, "role") == Some("heading")
                && j_str(element, "label") == Some(strings::ROOT_GROUP)
        })
        .expect("root group heading in CLI tree");
    for header in [travel_header, project_header, root_header] {
        assert_eq!(j_str(header, "role"), Some("heading"));
    }
    assert!(j_rect(travel_header)[1] < j_rect(project_header)[1]);
    assert!(j_rect(project_header)[1] < j_rect(root_header)[1]);
    let first_card = elements
        .iter()
        .find(|element| {
            j_str(element, "role") == Some("button")
                && j_str(element, "label") == Some("周末露营清单.md")
        })
        .expect("first file card in tree");
    assert_eq!(j_str(first_card, "fill"), Some("#fbfcf9ff"));
    assert_eq!(j_str(first_card, "borderColor"), Some("#dde4dcff"));
    assert!(elements.iter().all(|element| !j_str(element, "key").is_some_and(|key| key.starts_with("file-check-"))));

    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 844));
    let paper = rgb("#fbfcf9");
    let canvas = rgb("#edf0eb");
    let border = rgb("#dde4dc");
    let accent = rgb("#0e6b4f");
    assert!(count_rgb(&rgba, canvas) > 50_000, "canvas pixels");
    assert!(count_rgb(&rgba, paper) > 50_000, "paper card pixels");
    assert!(count_rgb(&rgba, border) > 500, "hairline border pixels");
    assert!(count_rgb(&rgba, accent) > 80, "accent pixels");
    let card_rect = j_rect(first_card);
    let inside = pixel_at(
        &rgba,
        width,
        (card_rect[0] + card_rect[2] - 30.0) as u32,
        (card_rect[1] + card_rect[3] / 2.0) as u32,
    );
    assert_eq!(inside[..3], paper[..], "card interior is white paper");
    let outside = pixel_at(&rgba, width, 6, (card_rect[1] + 20.0) as u32);
    assert_eq!(outside[..3], canvas[..], "canvas outside the cards");

    // 2. Scripted navigation: open 周末露营清单.md then back; snapshot shows current marker.
    let script = root.path().join("script.json");
    std::fs::write(
        &script,
        r#"[
            {"t": 0.2, "type": "click", "key": "file-card-旅行/周末露营清单.md"},
            {"t": 0.9, "type": "click", "key": "nav-back"}
        ]"#,
    )
    .unwrap();
    let script_str = script.to_str().unwrap();
    let after = run_cli(
        "current",
        &[
            "--script", script_str, "--at", "1.6", "--size", "390x844", "--scale", "1",
        ],
        &[("AMARKDOWN_ROOT", root_str)],
    );
    let after_elements = tree_elements(&after.tree);
    let current_card = j_find_key(after_elements, "file-card-旅行/周末露营清单.md");
    assert_eq!(j_str(current_card, "label"), Some("周末露营清单.md"));
    assert_eq!(j_str(current_card, "borderColor"), Some("#0e6b4fff"));
    let other_card = j_find_key(after_elements, "file-card-旅行/京都四日.md");
    assert_eq!(j_str(other_card, "label"), Some("京都四日.md"));
    assert_eq!(j_str(other_card, "borderColor"), Some("#dde4dcff"));
    let check = j_find_key(after_elements, "file-check-旅行/周末露营清单.md");
    assert_eq!(j_str(check, "role"), Some("image"));
    assert_eq!(j_str(check, "label"), Some(strings::CURRENT_FILE));
    assert_eq!(j_str(check, "fill"), Some("#0e6b4fff"));
    assert_eq!(
        after_elements
            .iter()
            .filter(
                |element| j_str(element, "key").is_some_and(|key| key.starts_with("file-check-"))
            )
            .count(),
        1
    );

    let (width, height, rgba) = png_rgba(&after.png);
    let check_rect = j_rect(check);
    let check_accent = count_rgb_in_rect(&rgba, width, height, check_rect, accent);
    assert!(
        check_accent > 200,
        "accent check dot drawn in PNG: {check_accent} px"
    );
    let card_rect = j_rect(current_card);
    let card_accent = count_rgb_in_rect(&rgba, width, height, card_rect, accent);
    assert!(
        card_accent > 300,
        "accent border + dot pixels in current card: {card_accent}"
    );
    let other_rect = j_rect(other_card);
    let other_accent = count_rgb_in_rect(&rgba, width, height, other_rect, accent);
    assert!(
        other_accent < 120,
        "other card has no accent border/check: {other_accent}"
    );
}

#[test]
fn library_header_settings_and_new_buttons_fit_narrow_viewports() {
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        let root = library_fixture();
        let light = StudyPalette::light();
        let mut rt = launch_in_viewport(root.path(), viewport);
        let nav = rt
            .find_by_role("navigation", strings::LIB_NAV)
            .expect("library navigation header");
        assert_rect_inside_viewport(nav.rect, viewport, "library navigation");
        let title = rt
            .find_by_role("heading", strings::LIB_TITLE)
            .expect("library title");
        let gear = rt
            .find_by_role("button", strings::SETTINGS)
            .expect("settings gear");
        let new = rt.find_by_role("button", strings::NEW).expect("new button");
        for (name, button) in [(strings::SETTINGS, &gear), (strings::NEW, &new)] {
            assert!(button.focusable, "{name} focusable");
            assert_eq!(button.accessible_name.as_deref(), Some(name));
            assert!(button.rect[2] >= 36.0 && button.rect[3] >= 36.0);
            assert_rect_inside_viewport(button.rect, viewport, name);
            assert!(
                button.rect[0] >= nav.rect[0] - 0.5
                    && button.rect[0] + button.rect[2] <= nav.rect[0] + nav.rect[2] + 0.5,
                "{name} inside library header at {viewport:?}: button={:?} nav={:?}",
                button.rect,
                nav.rect
            );
        }
        assert_eq!(gear.fill, light.paper);
        assert_eq!(gear.border_color, Some(light.border));
        assert_eq!(new.fill, light.accent);
        assert_eq!(gear.help.as_deref(), Some(strings::SETTINGS_HELP));
        // Gear precedes 新建 and the title never crowds or overlaps either button.
        assert!(
            gear.rect[0] < new.rect[0],
            "settings gear sits left of 新建 at {viewport:?}: gear={:?} new={:?}",
            gear.rect,
            new.rect
        );
        assert!(
            gear.rect[0] + gear.rect[2] <= new.rect[0] + 0.5,
            "header buttons do not overlap at {viewport:?}"
        );
        assert!(
            title.rect[0] + title.rect[2] <= gear.rect[0] + 0.5,
            "title does not crowd settings gear at {viewport:?}: title={:?} gear={:?}",
            title.rect,
            gear.rect
        );

        // Gear opens the settings dialog inside the viewport and closes back to focus on gear.
        tap_button(&mut rt, strings::SETTINGS);
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog");
        assert_rect_inside_viewport(dialog.rect, viewport, "settings dialog");
        tap_button(&mut rt, strings::CLOSE);
        assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
        assert!(
            rt.find_by_role("button", strings::SETTINGS)
                .expect("gear after close")
                .focused,
            "closing settings returns focus to the gear at {viewport:?}"
        );
    }
}
