//! P3 library search acceptance tests through the single headless app seam: live filtering by
//! filename and relative path with Unicode case folding, trimmed/empty behavior, recursive
//! loading of unloaded folders, persistence across open/back, clearing on authorization changes,
//! card metadata/current marker and narrow/keyboard geometry.

mod common;

use amarkdown::files::FileError;
use amarkdown::root::{FolderState, NotesRoot};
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

    // Query matching only the relative path ("日本" and a `/`-separated path) still finds the
    // nested note.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "日本");
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "旅行/日本");
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "旅行/日本/京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));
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
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let state = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(state, false);
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));

    // Revoking folder authorization shows the gate without a library search field.
    control.set_state(FolderState::Revoked);
    rt.window_focus(false);
    rt.window_focus(true);
    advance(&mut rt, 0.3);
    let gate = rt.elements();
    assert!(has_text(&gate, strings::REVOKED_TITLE));
    assert!(rt.find_by_role("textbox", strings::SEARCH_NOTES).is_err());
    assert!(!has_text(&gate, "京都四日.md"));

    // Re-authorizing clears the previous query/results and shows the full tree again.
    control.set_state(FolderState::Ready);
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

#[test]
fn search_folder_load_error_does_not_block_siblings_and_retry_recovers() {
    let root = TempRoot::new("library-search-folder-error");
    root.file("坏目录/恢复笔记.md", "# 恢复\n\n正文。\n");
    root.file("正常/匹配清单.md", "# 匹配\n\n正文。\n");
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    control.deny_list("坏目录", true);
    let state = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(state, false);

    let expected = strings::folder_error(FileError::Unreadable);
    assert!(rt.find_by_role("alert", &expected).is_ok());
    assert!(has_role_name(&rt, "button", "匹配清单.md"));

    // Recursive loading for search records the failing folder's error but still returns matches
    // in sibling folders.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "匹配");
    assert!(has_role_name(&rt, "button", "匹配清单.md"));
    assert!(has_role_name(
        &rt,
        "status",
        &strings::search_match_count(1)
    ));
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "坏目录");
    assert!(has_role_name(&rt, "status", strings::NO_SEARCH_MATCHES));
    assert!(!has_role_name(&rt, "button", "恢复笔记.md"));

    // Clear search, restore permission, retry the failed folder: the note appears and search
    // finds it too.
    tap_button(&mut rt, strings::CLEAR_SEARCH);
    let expected = strings::folder_error(FileError::Unreadable);
    assert!(rt.find_by_role("alert", &expected).is_ok());
    control.deny_list("坏目录", false);
    tap_button(&mut rt, strings::RETRY);
    assert!(has_role_name(&rt, "button", "恢复笔记.md"));
    assert!(rt.find_by_role("alert", &expected).is_err());
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "坏目录");
    assert!(has_role_name(&rt, "button", "恢复笔记.md"));
    assert!(has_role_name(
        &rt,
        "status",
        &strings::search_match_count(1)
    ));
}

#[test]
fn search_results_large_match_set_stays_virtualized_and_scrollable() {
    let root = TempRoot::new("library-search-large");
    for index in 0..1500 {
        root.file(
            &format!("大目录/深层/note-{index:04}.md"),
            &format!("# 笔记 {index:04}\n\n内容 {index:04}。\n"),
        );
    }
    let mut rt = launch_in(root.path());
    rt.set_wheel_glide(false);
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "note");
    assert!(has_role_name(
        &rt,
        "status",
        &strings::search_match_count(1500)
    ));
    let initial = rt.elements();
    assert!(has_role_name(&rt, "button", "note-0000.md"));
    assert!(!has_text(&initial, "note-1499.md"), "far match unmounted");
    assert!(
        initial.len() < 900,
        "bounded search results tree: {} elements for 1500 matches",
        initial.len()
    );

    for _ in 0..300 {
        if has_role_name(&rt, "button", "note-1499.md") {
            break;
        }
        rt.wheel(195.0, 480.0, -1500.0);
        rt.frame(1.0 / 60.0);
    }
    for _ in 0..500 {
        rt.frame(1.0 / 60.0);
        if has_role_name(&rt, "button", "note-1499.md") {
            break;
        }
    }
    assert!(has_role_name(&rt, "button", "note-1499.md"));
    let deep = rt.elements();
    assert!(
        deep.len() < 900,
        "bounded deep search results tree: {} elements",
        deep.len()
    );
    assert!(
        !has_text(&deep, "note-0000.md"),
        "early matches unmounted after scrolling"
    );
    assert!(rt.find_by_role("main", strings::LIB_MAIN).is_ok());
}

#[test]
fn hidden_search_layer_stays_inactive_on_preview_edit_and_gate() {
    let root = search_fixture();
    let mut rt = launch_in(root.path());
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));

    open_card(&mut rt, "京都四日.md");
    assert!(
        rt.find_by_role("textbox", strings::SEARCH_NOTES).is_err(),
        "search field hidden on preview"
    );
    type_text(&mut rt, "不应写入搜索");
    advance(&mut rt, 0.1);
    tap_button(&mut rt, strings::BACK);
    assert_eq!(input_text(&rt, strings::SEARCH_NOTES), "京都");
    assert!(has_role_name(&rt, "button", "京都四日.md"));

    open_card(&mut rt, "京都四日.md");
    tap_button(&mut rt, strings::SOURCE);
    assert!(
        rt.find_by_role("textbox", strings::SEARCH_NOTES).is_err(),
        "search field hidden on edit"
    );
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "!");
    pump(&mut rt);
    tap_button(&mut rt, strings::BACK);
    assert_eq!(
        input_text(&rt, strings::SEARCH_NOTES),
        "京都",
        "edit typing never reaches the hidden search input"
    );
    assert!(has_role_name(&rt, "button", "京都四日.md"));

    let gate_root = search_fixture();
    let (backend, control) = TestBackend::new(gate_root.path(), FolderState::Ready);
    let state = State::with_root(NotesRoot::new(backend));
    let mut gate = launch_state(state, false);
    replace_text_input(&mut gate, strings::SEARCH_NOTES, "京都");
    control.set_state(FolderState::Revoked);
    gate.window_focus(false);
    gate.window_focus(true);
    advance(&mut gate, 0.3);
    assert!(has_text(&gate.elements(), strings::REVOKED_TITLE));
    assert!(
        gate.find_by_role("textbox", strings::SEARCH_NOTES).is_err(),
        "search field hidden on folder gate"
    );
    type_text(&mut gate, "无输入");
    advance(&mut gate, 0.1);
    assert!(has_text(&gate.elements(), strings::REVOKED_TITLE));
}
