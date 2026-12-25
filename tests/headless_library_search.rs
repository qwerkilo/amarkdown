//! P3 library search acceptance tests through the single headless app seam: live filtering by
//! filename and relative path with Unicode case folding, trimmed/empty behavior, recursive
//! loading of unloaded folders, persistence across open/back, clearing on authorization changes,
//! card metadata/current marker and narrow/keyboard geometry.

mod common;

use std::path::Path;
use std::sync::{Arc, Mutex};

use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderState, NotesRoot, RootBackend};
use amarkdown::{State, strings};
use common::*;

fn search_fixture() -> TempRoot {
    let root = TempRoot::new("library-search");
    root.file("根目录笔记.md", "# 根目录\n\n正文。\n");
    root.file("旅行/周末露营清单.md", "# 周末露营清单\n\n正文。\n");
    root.file("旅行/日本/京都四日.md", "# 京都四日\n\n正文。\n");
    root.file("项目/发布清单.md", "# 发布清单\n\n正文。\n");
    root.file("项目/Straße.md", "# Straße\n\n正文。\n");
    root.file("英文/CAFÉ.md", "# CAFÉ\n\n正文。\n");
    root
}

struct AccessBackend {
    dir: LocalDir,
    state: Arc<Mutex<FolderState>>,
}

impl AccessBackend {
    fn ready(&self) -> bool {
        *self.state.lock().unwrap() == FolderState::Ready
    }
}

impl FileProvider for AccessBackend {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        self.dir.list_dir(dir)
    }
    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        self.dir.read(name)
    }
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::write(&self.dir, name, bytes)
    }
    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::create_file(&self.dir, name, bytes)
    }
    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::create_dir(&self.dir, name)
    }
    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::rename(&self.dir, from, to)
    }
    fn delete(&self, name: &str) -> Result<(), FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::delete(&self.dir, name)
    }
    fn read_text(&self, name: &str) -> Result<String, FileError> {
        if !self.ready() {
            return Err(FileError::PermissionLost);
        }
        FileProvider::read_text(&self.dir, name)
    }
}

impl RootBackend for AccessBackend {
    fn root_state(&self) -> FolderState {
        *self.state.lock().unwrap()
    }
    fn local_path(&self) -> Option<&Path> {
        Some(self.dir.root())
    }
}

fn card_labels(elements: &[rune::ElementInfo]) -> Vec<String> {
    elements
        .iter()
        .filter(|element| {
            element.role == "button"
                && element
                    .label
                    .as_deref()
                    .is_some_and(|label| label.ends_with(".md") && !label.starts_with("操作："))
        })
        .filter_map(|element| element.label.clone())
        .collect()
}

#[test]
fn search_bar_sits_under_path_row_and_filters_live_by_name_and_path() {
    let root = search_fixture();
    let mut rt = launch_in(root.path());
    let elements = rt.elements();
    let search = rt
        .find_by_role("textbox", strings::SEARCH_NOTES)
        .expect("search textbox by label");
    assert!(search.focusable);
    let path_pill = elements
        .iter()
        .find(|element| element.text.as_deref() == Some(strings::LIB_PATH))
        .expect("path pill");
    assert!(
        search.rect[1] > path_pill.rect[1] + path_pill.rect[3],
        "search bar sits below the path row"
    );
    assert!(!has_role_name(&rt, "button", strings::CLEAR_SEARCH));
    assert_eq!(input_text(&rt, strings::SEARCH_NOTES), "");

    // Live filter: typing narrows to the matching note and flat results drop folder headings.
    focus_textbox(&mut rt, strings::SEARCH_NOTES);
    type_text(&mut rt, "露营");
    advance(&mut rt, 0.2);
    let filtered = rt.elements();
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(!has_role_name(&rt, "button", "发布清单.md"));
    assert!(
        !has_text(&filtered, "旅行"),
        "tree headings hidden in results"
    );
    assert!(has_role_name(
        &rt,
        "status",
        &strings::search_match_count(1)
    ));
    assert!(has_text(&filtered, &strings::search_match_count(1)));
    assert!(has_role_name(&rt, "button", strings::CLEAR_SEARCH));
    let result = rt.find_by_role("button", "周末露营清单.md").unwrap();
    assert!(
        filtered.iter().any(|element| {
            element.path.starts_with(&format!("{}/", result.path))
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("旅行"))
        }),
        "result meta includes the relative folder path"
    );

    // Clearing restores the tree.
    tap_button(&mut rt, strings::CLEAR_SEARCH);
    assert_eq!(input_text(&rt, strings::SEARCH_NOTES), "");
    assert!(has_text(&rt.elements(), "旅行"));
    assert!(!has_role_name(&rt, "button", strings::CLEAR_SEARCH));
    assert!(has_role_name(&rt, "button", "发布清单.md"));

    // Whitespace-only queries also restore the tree.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "   ");
    let restored = rt.elements();
    assert!(has_text(&restored, "旅行"));
    assert!(has_role_name(&rt, "button", "发布清单.md"));
    assert!(!has_text(&restored, strings::NO_SEARCH_MATCHES));

    // Query matching only the relative path ("日本") still finds the nested note.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "日本");
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));
}

#[test]
fn search_folds_unicode_case_and_matches_chinese_exactly() {
    let root = search_fixture();
    let mut rt = launch_in(root.path());

    // Chinese query matches exactly and the nested note was in an unloaded directory.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    let elements = rt.elements();
    let card = rt.find_by_role("button", "京都四日.md").unwrap();
    assert!(elements.iter().any(|element| {
        element.path.starts_with(&format!("{}/", card.path))
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains("旅行/日本"))
    }));

    // Unicode full case folding: STRASSE matches Straße (ß -> ss); cafe matches CAFÉ.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "STRASSE");
    assert!(has_role_name(&rt, "button", "Straße.md"));
    assert!(!has_role_name(&rt, "button", "发布清单.md"));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "cafe");
    assert!(has_role_name(&rt, "button", "CAFÉ.md"));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "发布");
    assert!(has_role_name(&rt, "button", "发布清单.md"));
    assert!(!has_role_name(&rt, "button", "京都四日.md"));

    // No match: status message and no note cards.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "完全不存在");
    let empty = rt.elements();
    assert!(has_role_name(&rt, "status", strings::NO_SEARCH_MATCHES));
    assert!(has_text(&empty, strings::NO_SEARCH_MATCHES));
    assert!(card_labels(&empty).is_empty());
}

#[test]
fn search_results_are_path_sorted_and_clearing_restores_prior_expanded_state() {
    let root = TempRoot::new("library-search-sort");
    root.file("b/second.md", "# 第二\n");
    root.file("a/first.md", "# 第一\n");
    root.file("c/third.md", "# 第三\n");
    root.file("a/sub/deep.md", "# 深\n");
    let mut rt = launch_in(root.path());

    // Collapse folder a before searching; results still load a/sub recursively.
    tap_button(&mut rt, &strings::collapse_folder("a"));
    assert!(!has_role_name(&rt, "button", "first.md"));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "md");
    let sorted = card_labels(&rt.elements());
    assert_eq!(
        sorted,
        vec![
            "first.md".to_owned(),
            "deep.md".to_owned(),
            "second.md".to_owned(),
            "third.md".to_owned()
        ],
        "results sorted by root-relative path"
    );

    tap_button(&mut rt, strings::CLEAR_SEARCH);
    let tree = rt.elements();
    assert!(has_text(&tree, "a"));
    assert!(
        !has_role_name(&rt, "button", "first.md"),
        "prior collapsed state restored after clearing search"
    );
    assert!(
        !has_text(&tree, "sub"),
        "collapsed parent hides nested folder"
    );
    assert!(!has_role_name(&rt, "button", "deep.md"));
    tap_button(&mut rt, &strings::expand_folder("a"));
    let reopened = rt.elements();
    assert!(has_text(&reopened, "sub"));
    assert!(has_role_name(&rt, "button", "first.md"));
    assert!(!has_role_name(&rt, "button", "deep.md"));
}

#[test]
fn search_query_and_results_persist_across_open_back_with_current_marker() {
    let root = search_fixture();
    let mut rt = launch_in(root.path());
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
    open_card(&mut rt, "京都四日.md");
    assert!(has_text(&rt.elements(), "京都四日"));

    tap_button(&mut rt, strings::BACK);
    let library = rt.elements();
    assert_eq!(input_text(&rt, strings::SEARCH_NOTES), "京都");
    assert!(has_role_name(
        &rt,
        "status",
        &strings::search_match_count(1)
    ));
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    let p = amarkdown::theme::StudyPalette::light();
    let current = rt.find_by_role("button", "京都四日.md").unwrap();
    assert_eq!(current.border_color, Some(p.accent));
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_ok());
    let status_text = strings::search_match_count(1);
    assert!(has_text(&library, &status_text));
}

#[test]
fn search_clears_on_folder_authorization_change_and_revoke() {
    let root = search_fixture();
    let access = Arc::new(Mutex::new(FolderState::Ready));
    let backend = AccessBackend {
        dir: LocalDir::new(root.path()),
        state: Arc::clone(&access),
    };
    let state = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(state, false);
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));

    // Revoking folder authorization shows the gate without a library search field.
    *access.lock().unwrap() = FolderState::Revoked;
    rt.window_focus(false);
    rt.window_focus(true);
    advance(&mut rt, 0.3);
    let gate = rt.elements();
    assert!(has_text(&gate, strings::REVOKED_TITLE));
    assert!(rt.find_by_role("textbox", strings::SEARCH_NOTES).is_err());
    assert!(!has_text(&gate, "京都四日.md"));

    // Re-authorizing clears the previous query/results and shows the full tree again.
    *access.lock().unwrap() = FolderState::Ready;
    rt.window_focus(false);
    rt.window_focus(true);
    advance(&mut rt, 0.3);
    assert!(has_text(&rt.elements(), "旅行"));
    assert_eq!(input_text(&rt, strings::SEARCH_NOTES), "");
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(!has_text(&rt.elements(), &strings::search_match_count(1)));
}

#[test]
fn search_layout_fits_narrow_viewports_and_keyboard_inset() {
    for (viewport, keyboard) in [((390.0, 844.0), 0.0), ((360.0, 640.0), 240.0)] {
        let root = search_fixture();
        let mut rt = launch_in_viewport(root.path(), viewport);
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.2);
        replace_text_input(&mut rt, strings::SEARCH_NOTES, "清单");
        let elements = rt.elements();
        let search = rt
            .find_by_role("textbox", strings::SEARCH_NOTES)
            .expect("search textbox");
        assert_rect_inside_viewport(
            search.rect,
            (viewport.0, viewport.1 - keyboard),
            "search field",
        );
        let clear = rt
            .find_by_role("button", strings::CLEAR_SEARCH)
            .expect("clear search button");
        assert_rect_inside_viewport(
            clear.rect,
            (viewport.0, viewport.1 - keyboard),
            "clear search button",
        );
        let status = rt
            .find_by_role("status", &strings::search_match_count(2))
            .expect("search match status");
        assert_rect_inside_viewport(
            status.rect,
            (viewport.0, viewport.1 - keyboard),
            "search status",
        );
        for name in ["周末露营清单.md", "发布清单.md"] {
            let card = rt.find_by_role("button", name).unwrap();
            assert!(
                card.rect[0] >= 0.0 && card.rect[0] + card.rect[2] <= viewport.0 + 0.5,
                "{name} card fits viewport width: {:?}",
                card.rect
            );
            assert!(card.rect[2] > 220.0, "{name} card readable width");
        }
        assert!(!elements.is_empty());
    }
}
