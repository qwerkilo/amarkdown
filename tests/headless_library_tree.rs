//! P3 library tree acceptance tests through the single headless app seam: recursive folders,
//! default top-level expansion, on-demand nested loading, direct file counts, empty/error rows
//! with retry, depth indentation, current-file marker and bounded nested virtualization.

mod common;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderState, NotesRoot, RootBackend};
use amarkdown::{State, strings};
use common::*;
use rune::Runtime;

fn nested_fixture() -> TempRoot {
    let root = TempRoot::new("library-tree");
    root.file("根目录笔记.md", "# 根目录\n\n正文。\n");
    root.file("旅行/周末露营清单.md", "# 周末露营清单\n\n正文。\n");
    root.file("旅行/日本/京都.md", "# 京都\n\n正文。\n");
    root.file("项目/发布清单.md", "# 发布清单\n\n正文。\n");
    root
}

#[test]
fn nested_tree_expands_collapses_with_default_top_level_open_and_direct_counts() {
    let root = nested_fixture();
    let mut rt = launch_in(root.path());

    // Top-level folders are expanded by default; the deeper folder is visible but collapsed, so
    // its note is not loaded into the list yet.
    assert!(has_text(&rt.elements(), "旅行"));
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(has_text(&rt.elements(), "日本"));
    assert!(!has_text(&rt.elements(), "京都.md"), "deeper note lazy");
    let elements = rt.elements();
    let travel_header = rt.find_by_role("heading", "旅行").expect("travel heading");
    assert_eq!(travel_header.level, Some(2));
    assert!(has_text(&elements, "1 个文件"), "旅行 direct count");
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.text.as_deref() == Some("1 个文件"))
            .count(),
        3,
        "旅行, 项目 and 根目录 direct counts; unloaded 日本 has no count yet"
    );

    // Expand the deeper folder: it loads on demand and shows its note + direct count.
    tap_button(&mut rt, &strings::expand_folder("日本"));
    assert!(has_role_name(&rt, "button", "京都.md"));
    assert!(has_role_name(
        &rt,
        "button",
        &strings::collapse_folder("日本")
    ));
    assert!(has_text(&rt.elements(), "1 个文件"));
    assert_eq!(text_count(&rt.elements(), "1 个文件"), 4);

    // Collapse it again: its note disappears while the sibling top-level tree stays.
    tap_button(&mut rt, &strings::collapse_folder("日本"));
    assert!(!has_role_name(&rt, "button", "京都.md"));
    assert!(has_role_name(
        &rt,
        "button",
        &strings::expand_folder("日本")
    ));
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));

    // Collapsing a top-level folder hides its direct notes and nested folders.
    tap_button(&mut rt, &strings::collapse_folder("旅行"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(!has_text(&rt.elements(), "日本"));
    assert!(has_role_name(
        &rt,
        "button",
        &strings::expand_folder("旅行")
    ));
    tap_button(&mut rt, &strings::expand_folder("旅行"));
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(has_text(&rt.elements(), "日本"));

    // The root group stays last with its root-level note.
    let root_heading = rt
        .find_by_role("heading", strings::ROOT_GROUP)
        .expect("root group heading");
    let travel_heading = rt.find_by_role("heading", "旅行").expect("travel heading");
    assert!(travel_heading.rect[1] < root_heading.rect[1]);
    assert!(has_role_name(&rt, "button", "根目录笔记.md"));
}

#[test]
fn hidden_and_non_markdown_entries_are_skipped_and_empty_folder_says_so() {
    let root = TempRoot::new("library-hidden");
    root.file("可见.md", "# 可见\n");
    root.file(".隐藏.md", "# 隐藏\n");
    root.file("说明.txt", "not markdown");
    root.file(".隐藏目录/秘密.md", "# 秘密\n");
    root.file("纯文本/说明.txt", "not markdown");
    root.dir("空文件夹");
    let rt = launch_in(root.path());
    let elements = rt.elements();

    assert!(has_role_name(&rt, "button", "可见.md"));
    assert!(!has_text(&elements, ".隐藏.md"));
    assert!(!has_text(&elements, "说明.txt"));
    assert!(!has_text(&elements, "秘密.md"));
    assert!(!has_text(&elements, ".隐藏目录"));
    assert!(has_text(&elements, "纯文本"));
    assert!(has_text(&elements, "空文件夹"));
    assert_eq!(
        text_count(&elements, "0 个文件"),
        2,
        "both md-empty folders show a zero direct count"
    );

    // Empty folders show the explicit empty copy once expanded; hidden entries are skipped.
    assert!(has_text(&elements, strings::FOLDER_EMPTY));
    assert_eq!(text_count(&elements, strings::FOLDER_EMPTY), 2);
    assert!(
        elements
            .iter()
            .filter(|element| {
                element.role == "status"
                    && element.accessible_name.as_deref() == Some(strings::FOLDER_EMPTY)
            })
            .count()
            == 2
    );
}

#[test]
fn folder_with_subfolders_but_no_direct_files_shows_no_empty_message() {
    let root = TempRoot::new("library-subfolders-only");
    root.file("外层/内层/笔记.md", "# 笔记\n");
    let mut rt = launch_in(root.path());
    let elements = rt.elements();
    assert!(has_text(&elements, "外层"));
    assert!(has_text(&elements, "内层"));
    assert!(has_text(&elements, "0 个文件"));
    assert!(
        !has_text(&elements, strings::FOLDER_EMPTY),
        "a folder with subfolders but no direct notes is not empty"
    );
    assert!(
        !has_text(&elements, "笔记.md"),
        "inner folder stays collapsed"
    );
    tap_button(&mut rt, &strings::expand_folder("内层"));
    assert!(has_role_name(&rt, "button", "笔记.md"));
}

struct DenyBackend {
    dir: LocalDir,
    deny: Arc<AtomicBool>,
}

impl FileProvider for DenyBackend {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        if dir == "坏目录" && self.deny.load(Ordering::SeqCst) {
            return Err(FileError::Unreadable);
        }
        self.dir.list_dir(dir)
    }
    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.dir.read(name)
    }
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        FileProvider::write(&self.dir, name, bytes)
    }
    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        FileProvider::create_file(&self.dir, name, bytes)
    }
    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        FileProvider::create_dir(&self.dir, name)
    }
    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        FileProvider::rename(&self.dir, from, to)
    }
    fn delete(&self, name: &str) -> Result<(), FileError> {
        FileProvider::delete(&self.dir, name)
    }
    fn read_text(&self, name: &str) -> Result<String, FileError> {
        FileProvider::read_text(&self.dir, name)
    }
}

impl RootBackend for DenyBackend {
    fn root_state(&self) -> FolderState {
        FolderState::Ready
    }
    fn local_path(&self) -> Option<&Path> {
        Some(self.dir.root())
    }
}

#[test]
fn folder_error_row_retries_and_recovers() {
    let root = TempRoot::new("library-tree-error");
    root.file("坏目录/恢复.md", "# 恢复\n\n正文。\n");
    root.file("正常.md", "# 正常\n");
    let deny = Arc::new(AtomicBool::new(true));
    let backend = DenyBackend {
        dir: LocalDir::new(root.path()),
        deny: Arc::clone(&deny),
    };
    let state = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(state, false);
    let elements = rt.elements();

    let expected = strings::folder_error(FileError::Unreadable);
    assert!(has_text(&elements, &expected), "folder error row text");
    assert!(rt.find_by_role("alert", &expected).is_ok());
    assert!(!has_role_name(&rt, "button", "恢复.md"));
    assert!(has_role_name(&rt, "button", "正常.md"));
    assert!(has_role_name(&rt, "button", strings::RETRY));

    deny.store(false, Ordering::SeqCst);
    tap_button(&mut rt, strings::RETRY);
    let recovered = rt.elements();
    assert!(!has_text(&recovered, &expected));
    assert!(has_role_name(&rt, "button", "恢复.md"));
    assert!(has_text(&recovered, "1 个文件"));
}

#[test]
fn nested_rows_indent_sixteen_points_per_depth_and_current_marker_follows() {
    let root = nested_fixture();
    let mut rt = launch_in(root.path());
    tap_button(&mut rt, &strings::expand_folder("日本"));
    let levels = rt.elements();
    let travel = rt.find_by_role("heading", "旅行").expect("travel heading");
    let japan = rt.find_by_role("heading", "日本").expect("japan heading");
    let weekend = rt
        .find_by_role("button", "周末露营清单.md")
        .expect("travel direct note");
    let kyoto = rt.find_by_role("button", "京都.md").expect("nested note");
    assert!(
        (japan.rect[0] - travel.rect[0] - 16.0).abs() < 1.0,
        "nested folder heading indent: travel {} japan {}",
        travel.rect[0],
        japan.rect[0]
    );
    let note_indent = kyoto.rect[0] - weekend.rect[0];
    assert!(
        (note_indent - 16.0).abs() < 1.0,
        "nested note card indent: weekend {} kyoto {}",
        weekend.rect[0],
        kyoto.rect[0]
    );
    assert!(levels.iter().all(|element| element.rect[2] >= 0.0));

    // Open the nested note, return, and the current marker follows it in the tree.
    open_card(&mut rt, "京都.md");
    assert!(has_text(&rt.elements(), "京都"));
    tap_button(&mut rt, strings::BACK);
    let p = amarkdown::theme::StudyPalette::light();
    let current = rt.find_by_role("button", "京都.md").expect("current card");
    assert_eq!(current.border_color, Some(p.accent));
    let check = rt
        .find_by_role("image", strings::CURRENT_FILE)
        .expect("current check marker");
    assert_eq!(check.fill, p.accent);
    let other = rt
        .find_by_role("button", "周末露营清单.md")
        .expect("other card");
    assert_eq!(other.border_color, Some(p.border));
}

fn advance_until(
    rt: &mut Runtime<State>,
    what: &str,
    mut done: impl FnMut(&Runtime<State>) -> bool,
) {
    for _ in 0..500 {
        rt.frame(1.0 / 60.0);
        if done(rt) {
            return;
        }
    }
    panic!("timed out waiting for {what}");
}

#[test]
fn large_nested_tree_stays_virtualized_with_bounded_element_tree() {
    let root = TempRoot::new("library-large-nested");
    for index in 0..1500 {
        root.file(
            &format!("大目录/深层/note-{index:04}.md"),
            &format!("# 笔记 {index:04}\n\n内容 {index:04}。\n"),
        );
    }
    let mut rt = launch_in(root.path());
    rt.set_wheel_glide(false);
    let elements = rt.elements();
    assert!(has_text(&elements, "大目录"));
    assert!(has_text(&elements, "深层"));
    assert!(!has_text(&elements, "note-0000.md"));
    assert!(
        elements.len() < 700,
        "bounded initial tree: {}",
        elements.len()
    );

    tap_button(&mut rt, &strings::expand_folder("深层"));
    let expanded = rt.elements();
    assert!(has_text(&expanded, "1500 个文件"));
    assert!(
        has_role_name(&rt, "button", "note-0000.md"),
        "first row mounted"
    );
    assert!(!has_text(&expanded, "note-1499.md"), "far row unmounted");
    assert!(
        expanded.len() < 900,
        "bounded expanded tree: {} elements for 1500 nested notes",
        expanded.len()
    );

    // Wheel deep until far rows mount; the element tree stays bounded and early rows unmount.
    for _ in 0..240 {
        if has_text(&rt.elements(), "note-1499.md") {
            break;
        }
        rt.wheel(195.0, 420.0, -1500.0);
        rt.frame(1.0 / 60.0);
    }
    advance_until(&mut rt, "deep nested row", |rt| {
        has_text(&rt.elements(), "note-1499.md")
    });
    let deep = rt.elements();
    assert!(deep.len() < 900, "bounded deep tree: {}", deep.len());
    assert!(
        !has_text(&deep, "note-0000.md"),
        "early nested rows unmounted deep in the list"
    );
    assert!(rt.find_by_role("main", strings::LIB_MAIN).is_ok());
}
