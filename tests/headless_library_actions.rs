//! P3 library actions acceptance tests through the single headless app seam: header/row menus,
//! create note/folder from root and folder targets, unique defaults, `.md` handling, validation
//! and conflict errors, rename/delete with confirmation, failures keeping dialog+tree, current
//! document sync and clear, keyboard/Esc/scrim/focus, and narrow viewport geometry.

mod common;

use amarkdown::files::FileError;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::{State, strings};
use common::*;
use rune::{Key, Runtime};

fn actions_fixture() -> TempRoot {
    let root = TempRoot::new("library-actions");
    root.file("根目录笔记.md", "# 根目录\n\n正文。\n");
    root.file(
        "旅行/周末露营清单.md",
        "# 周末露营清单\n\n周六出发，营地信号差。\n",
    );
    root.file("旅行/日本/京都四日.md", "# 京都四日\n\n清晨的寺院。\n");
    root.file("项目/发布清单.md", "# 发布清单\n\n- 打包\n- 上传\n");
    root
}

fn open_new_menu(rt: &mut Runtime<State>) {
    tap_button(rt, strings::NEW);
    assert!(rt.find_by_role("dialog", strings::NEW).is_ok());
}

fn open_row_menu(rt: &mut Runtime<State>, name: &str) {
    tap_button(rt, &strings::action_label(name));
}

fn confirm(rt: &mut Runtime<State>, label: &str) {
    tap_button(rt, label);
    pump(rt);
}

/// Full relative path + file-bytes snapshot so safety assertions cover the whole tree.
fn snapshot_tree(root: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    fn visit(base: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        let mut paths: Vec<_> = std::fs::read_dir(dir)
            .expect("read snapshot directory")
            .map(|entry| entry.expect("snapshot entry").path())
            .collect();
        paths.sort();
        for path in paths {
            let rel = path
                .strip_prefix(base)
                .expect("path under snapshot root")
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                out.push((format!("{rel}/"), Vec::new()));
                visit(base, &path, out);
            } else {
                out.push((rel, std::fs::read(&path).expect("read snapshot file")));
            }
        }
    }
    let mut out = Vec::new();
    visit(root, root, &mut out);
    out
}

#[test]
fn header_new_menu_creates_note_from_default_with_md_append_and_enters_edit() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    open_new_menu(&mut rt);
    assert!(rt.find_by_role("button", strings::MENU_NEW_NOTE).is_ok());
    assert!(rt.find_by_role("button", strings::MENU_NEW_FOLDER).is_ok());
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    let dialog = rt
        .find_by_role("dialog", strings::TITLE_NEW_NOTE)
        .expect("new note dialog");
    assert!(dialog.rect[2] > 260.0);
    let input = rt
        .find_by_role("textbox", strings::NAME_LABEL)
        .expect("name input");
    assert!(input.focused, "form input autofocuses");
    assert_eq!(
        input_text(&rt, strings::NAME_LABEL),
        strings::DEFAULT_NOTE_NAME
    );

    // Enter confirms: the field omits `.md`, the created file is `未命名笔记.md` and is 0 bytes.
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.3);
    assert!(root.path().join("未命名笔记.md").is_file());
    assert_eq!(root.bytes("未命名笔记.md"), b"");
    // The created note opens on the instant preview surface with its empty block editor
    // focused, never jumping to the full-page Source editor.
    assert!(
        rt.find_by_role("navigation", strings::DOC_NAV).is_ok(),
        "new note opens the preview chrome"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "new note does not open the full-page Source editor"
    );
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("created note opens in the instant preview block editor");
    assert!(editor.focused, "inline block editor receives focus");
    assert_eq!(editor.text.as_deref(), Some(""));
    assert!(has_text_containing(&rt.elements(), "未命名笔记.md"));
    type_text(&mut rt, "# 新笔记");
    pump(&mut rt);
    assert_eq!(root.read_text("未命名笔记.md"), "# 新笔记");

    // Back to library: the new note card is listed and marked current.
    tap_button(&mut rt, strings::BACK);
    assert!(has_role_name(&rt, "button", "未命名笔记.md"));
}

#[test]
fn create_note_and_folder_defaults_are_unique_and_appends_md_only_when_needed() {
    let root = actions_fixture();
    root.file("未命名笔记.md", "# 已有\n");
    root.dir("新建文件夹");
    let mut rt = launch_in(root.path());

    // Header create note offers 未命名笔记 2 after the existing default, and trims spaces.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "未命名笔记 2");
    replace_text_input(&mut rt, strings::NAME_LABEL, "  报告  ");
    confirm(&mut rt, strings::CREATE);
    assert_eq!(root.read_text("报告.md"), "");
    tap_button(&mut rt, strings::BACK);

    // An explicit .MD suffix is kept without appending .md; default stays 2 (报告 does not
    // occupy the 未命名笔记 2 name).
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "未命名笔记 2");
    replace_text_input(&mut rt, strings::NAME_LABEL, "笔记.MD");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("笔记.MD").is_file());
    assert!(!root.path().join("笔记.MD.md").exists());
    tap_button(&mut rt, strings::BACK);

    // Creating the offered default occupies 未命名笔记 2; the next default advances to 3.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "未命名笔记 2");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("未命名笔记 2.md").is_file());
    tap_button(&mut rt, strings::BACK);
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "未命名笔记 3");
    tap_button(&mut rt, strings::CANCEL);

    // Folder default skips existing 新建文件夹; creating stays on the library.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_FOLDER);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "新建文件夹 2");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("新建文件夹 2").is_dir());
    assert!(has_text(&rt.elements(), "新建文件夹 2"));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_NEW_FOLDER)
            .is_err()
    );
    assert!(has_role_name(&rt, "button", "根目录笔记.md"));
}

#[test]
fn folder_row_menu_creates_inside_folder_and_expands_parent() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    tap_button(&mut rt, &strings::collapse_folder("旅行"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));

    open_row_menu(&mut rt, "旅行");
    assert!(rt.find_by_role("dialog", "旅行").is_ok());
    assert!(
        rt.find_by_role("button", strings::MENU_NEW_NOTE_HERE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("button", strings::MENU_NEW_FOLDER_HERE)
            .is_ok()
    );
    tap_button(&mut rt, strings::MENU_NEW_FOLDER_HERE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "新建文件夹");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("旅行/新建文件夹").is_dir());
    assert!(
        has_role_name(&rt, "button", "周末露营清单.md"),
        "parent folder expanded to show the new folder"
    );
    assert!(has_text(&rt.elements(), "新建文件夹"));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_NEW_FOLDER)
            .is_err()
    );

    // Create a note inside the new folder, then enter Edit focused on the editor.
    open_row_menu(&mut rt, "新建文件夹");
    tap_button(&mut rt, strings::MENU_NEW_NOTE_HERE);
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "未命名笔记");
    replace_text_input(&mut rt, strings::NAME_LABEL, "子目录笔记");
    confirm(&mut rt, strings::CREATE);
    assert_eq!(root.read_text("旅行/新建文件夹/子目录笔记.md"), "");
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "created note opens instant preview, not the full-page editor"
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("instant preview block editor")
            .focused
    );
    tap_button(&mut rt, strings::BACK);
    assert!(has_role_name(&rt, "button", "子目录笔记.md"));
    assert!(has_role_name(
        &rt,
        "button",
        &strings::collapse_folder("新建文件夹")
    ));
}

#[test]
fn validation_errors_keep_dialog_open_and_never_write() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());

    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "   ");
    confirm(&mut rt, strings::CREATE);
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    let empty = rt.find_by_role("alert", strings::NAME_EMPTY).unwrap();
    assert_eq!(empty.accessible_name.as_deref(), Some(strings::NAME_EMPTY));
    assert!(has_text(&rt.elements(), strings::NAME_EMPTY));

    for (bad, expected) in [
        ("坏/名字", strings::NAME_INVALID),
        ("坏\\名字", strings::NAME_INVALID),
        (".隐藏", strings::NAME_INVALID),
        ("..", strings::NAME_INVALID),
        (".", strings::NAME_INVALID),
    ] {
        replace_text_input(&mut rt, strings::NAME_LABEL, bad);
        confirm(&mut rt, strings::CREATE);
        assert!(has_role_name(&rt, "alert", expected), "bad name {bad:?}");
        assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    }
    assert!(!root.path().join("坏").exists());
    assert!(!root.path().join(".隐藏.md").exists());

    // A control character pasted into the field (key typing filters it, paste carries it) is
    // rejected as an invalid name: inline error, dialog stays open, nothing is written.
    replace_text_input(&mut rt, strings::NAME_LABEL, "");
    focus_textbox(&mut rt, strings::NAME_LABEL);
    rt.paste("坏\u{0001}名字");
    rt.frame(0.0);
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::NAME_INVALID));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    assert!(!root.path().join("坏").exists());

    // A valid name clears the inline error and closes the dialog.
    replace_text_input(&mut rt, strings::NAME_LABEL, "合法");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("合法.md").is_file());
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_err());
}

#[test]
fn conflicts_and_provider_errors_show_inline_and_permission_loss_syncs_gate() {
    let root = actions_fixture();
    root.file("已有.md", "# 已有\n");
    let mut rt = launch_in(root.path());

    // In-memory case-insensitive conflict on note create.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "已有");
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::FILE_EXISTS));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    assert_eq!(root.read_text("已有.md"), "# 已有\n");

    // External exact conflict created after the library listed (provider AlreadyExists path).
    root.file("外部.md", "# 外部\n");
    replace_text_input(&mut rt, strings::NAME_LABEL, "外部");
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::FILE_EXISTS));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    assert_eq!(root.read_text("外部.md"), "# 外部\n");
    tap_button(&mut rt, strings::CANCEL);

    // In-memory folder conflict.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_FOLDER);
    replace_text_input(&mut rt, strings::NAME_LABEL, "旅行");
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::FOLDER_EXISTS));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_FOLDER).is_ok());
    // External folder conflict created after listing (provider AlreadyExists path).
    root.dir("外部目录");
    replace_text_input(&mut rt, strings::NAME_LABEL, "外部目录");
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::FOLDER_EXISTS));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_FOLDER).is_ok());
    tap_button(&mut rt, strings::CANCEL);

    // Permission lost during create closes into the revoked gate and writes nothing.
    let leak_root = TempRoot::new("library-revoke");
    leak_root.file("a.md", "# a\n");
    let (backend, control) = TestBackend::new(leak_root.path(), FolderState::Ready);
    control.revoke_on_create(true);
    let app = State::with_root(NotesRoot::new(backend));
    let mut gate_rt = launch_state(app, false);
    open_new_menu(&mut gate_rt);
    tap_button(&mut gate_rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut gate_rt, strings::NAME_LABEL, "不该写入");
    confirm(&mut gate_rt, strings::CREATE);
    assert!(!leak_root.path().join("不该写入.md").exists());
    assert!(has_text(&gate_rt.elements(), strings::REVOKED_TITLE));
    assert!(
        gate_rt
            .find_by_role("textbox", strings::SEARCH_NOTES)
            .is_err()
    );
    assert!(!has_text(&gate_rt.elements(), "a.md"));
}

#[test]
fn too_large_read_shows_readable_banner_and_library_stays_usable() {
    let root = TempRoot::new("too-large-ui");
    root.file("big.md", "# 大文件\n\n内容。\n");
    root.file("good.md", "# 好文件\n\n正常内容。\n");
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    control.fail_read("big.md", Some(FileError::TooLarge));
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);

    tap_button(&mut rt, "big.md");
    let elements = rt.elements();
    // Independent expected copy (not derived from strings::open_error) so breaking the helper or
    // error mapping cannot make both sides change together.
    let expected = "无法读取「big.md」：文件过大，无法读取。";
    assert!(has_text(&elements, strings::LIB_TITLE), "library remains");
    assert!(
        has_text(&elements, expected),
        "TooLarge banner shows readable reason {expected:?}"
    );
    assert!(
        has_role_name(&rt, "alert", expected),
        "TooLarge error is an accessible alert banner"
    );
    assert!(
        rt.find_by_role("button", strings::DISMISS).is_ok(),
        "banner can be dismissed without losing the library"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL).is_err(),
        "too-large note does not open an empty editor"
    );

    rt.click_by_role("button", "good.md");
    pump(&mut rt);
    assert_eq!(text_exact(&rt.elements(), "好文件").role, "heading");
}

#[test]
fn rename_note_and_folder_via_row_menus_updates_disk_tree_and_search() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());

    // Rename a note: input prefilled with the full name including `.md`; `.md` auto-appended.
    open_row_menu(&mut rt, "周末露营清单.md");
    assert!(rt.find_by_role("dialog", "周末露营清单.md").is_ok());
    tap_button(&mut rt, strings::MENU_RENAME);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "周末露营清单.md");
    replace_text_input(&mut rt, strings::NAME_LABEL, "露营新名");
    confirm(&mut rt, strings::SAVE);
    assert!(!root.path().join("旅行/周末露营清单.md").exists());
    assert!(root.path().join("旅行/露营新名.md").is_file());
    assert_eq!(
        root.read_text("旅行/露营新名.md"),
        "# 周末露营清单\n\n周六出发，营地信号差。\n"
    );
    assert!(has_role_name(&rt, "button", "露营新名.md"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));

    // Rename a folder with nested content.
    open_row_menu(&mut rt, "旅行");
    tap_button(&mut rt, strings::MENU_RENAME);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_FOLDER)
            .is_ok()
    );
    assert_eq!(input_text(&rt, strings::NAME_LABEL), "旅行");
    replace_text_input(&mut rt, strings::NAME_LABEL, "旅程");
    confirm(&mut rt, strings::SAVE);
    assert!(!root.path().join("旅行").exists());
    assert!(root.path().join("旅程/露营新名.md").is_file());
    assert!(root.path().join("旅程/日本/京都四日.md").is_file());
    assert!(has_text(&rt.elements(), "旅程"));
    assert!(!has_text(&rt.elements(), "旅行"));
    assert!(has_role_name(&rt, "button", "露营新名.md"));

    // Folder conflict keeps the rename dialog open and leaves disk untouched.
    open_row_menu(&mut rt, "项目");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "旅程");
    confirm(&mut rt, strings::SAVE);
    assert!(has_role_name(&rt, "alert", strings::FOLDER_EXISTS));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_FOLDER)
            .is_ok()
    );
    assert!(root.path().join("项目/发布清单.md").is_file());
    tap_button(&mut rt, strings::CANCEL);
}

#[test]
fn rename_note_to_same_name_closes_without_disk_error() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    confirm(&mut rt, strings::SAVE);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_err()
    );
    assert!(root.path().join("根目录笔记.md").is_file());
}

#[test]
fn delete_note_and_folder_confirm_cancel_and_recursive_delete() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());

    // Cancel a note deletion (button) and an Esc dismissal: disk and card stay.
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_ok()
    );
    assert!(has_text(
        &rt.elements(),
        &strings::delete_note_body("根目录笔记.md")
    ));
    tap_button(&mut rt, strings::CANCEL);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_err()
    );
    assert!(root.path().join("根目录笔记.md").is_file());

    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_err()
    );
    assert!(root.path().join("根目录笔记.md").is_file());

    // Confirm note delete removes file + card.
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(!root.path().join("根目录笔记.md").exists());
    assert!(!has_role_name(&rt, "button", "根目录笔记.md"));

    // Folder delete warning mentions recursive deletion; scrim cancels.
    open_row_menu(&mut rt, "旅行");
    tap_button(&mut rt, strings::MENU_DELETE);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .is_ok()
    );
    assert!(has_text(
        &rt.elements(),
        &strings::delete_folder_body("旅行")
    ));
    tap_scrim(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .is_err()
    );
    assert!(root.path().join("旅行/日本/京都四日.md").is_file());

    // Confirm deletes the folder recursively, including nested content.
    open_row_menu(&mut rt, "旅行");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(!root.path().join("旅行").exists());
    assert!(!has_text(&rt.elements(), "旅行"));
    assert!(!has_role_name(&rt, "button", "周末露营清单.md"));
    assert!(has_role_name(&rt, "button", "发布清单.md"));
}

#[test]
fn failures_keep_dialog_tree_and_disk_intact() {
    let root = actions_fixture();
    let (mut rt, dir) = launch_with_local(root.path());
    dir.set_writable(false);

    // Create failure: inline FileError reason, dialog stays open, no file.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "写不进去");
    confirm(&mut rt, strings::CREATE);
    let reason = strings::file_error_reason(FileError::Unwritable);
    assert!(has_role_name(&rt, "alert", reason));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    assert!(!root.path().join("写不进去.md").exists());
    assert!(has_text(&rt.elements(), "周末露营清单.md"));
    tap_button(&mut rt, strings::CANCEL);
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));

    // Rename failure keeps edit dialog open with old tree and disk intact.
    open_row_menu(&mut rt, "周末露营清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "新名字");
    confirm(&mut rt, strings::SAVE);
    assert!(has_role_name(&rt, "alert", reason));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    assert!(root.path().join("旅行/周末露营清单.md").is_file());
    assert!(!root.path().join("旅行/新名字.md").exists());
    assert!(has_text(&rt.elements(), "周末露营清单.md"));
    tap_button(&mut rt, strings::CANCEL);
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));

    // Delete failure keeps confirm dialog open and files intact.
    open_row_menu(&mut rt, "旅行");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(has_role_name(&rt, "alert", reason));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .is_ok()
    );
    assert!(root.path().join("旅行/日本/京都四日.md").is_file());
    assert!(has_text(&rt.elements(), "旅行"));
    assert!(!has_role_name(&rt, "button", "写不进去.md"));
}

#[test]
fn current_document_follows_rename_and_clears_on_delete_while_unrelated_stays() {
    let root = actions_fixture();
    root.file("备用.md", "# 备用\n\n正文。\n");
    let mut rt = launch_in(root.path());

    // Open a nested note, return: current marker is on its card.
    tap_button(&mut rt, &strings::expand_folder("日本"));
    open_card(&mut rt, "京都四日.md");
    assert!(has_text(&rt.elements(), "京都四日"));
    tap_button(&mut rt, strings::BACK);
    let p = amarkdown::theme::StudyPalette::light();
    assert_eq!(
        rt.find_by_role("button", "京都四日.md")
            .unwrap()
            .border_color,
        Some(p.accent)
    );

    // Rename the current note: current marker follows the new path.
    open_row_menu(&mut rt, "京都四日.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "京都新名.md");
    confirm(&mut rt, strings::SAVE);
    let renamed = rt.find_by_role("button", "京都新名.md").unwrap();
    assert_eq!(renamed.border_color, Some(p.accent));
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_ok());
    assert!(!has_role_name(&rt, "button", "京都四日.md"));
    open_card(&mut rt, "京都新名.md");
    let preview = rt.elements();
    assert!(has_text_containing(&preview, "旅行/日本/京都新名.md"));
    tap_button(&mut rt, strings::BACK);

    // Rename ancestor folder 旅行 -> 旅游: current marker follows the descendant path.
    open_row_menu(&mut rt, "旅行");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "旅游");
    confirm(&mut rt, strings::SAVE);
    let descendant = rt.find_by_role("button", "京都新名.md").unwrap();
    assert_eq!(descendant.border_color, Some(p.accent));
    assert!(has_text_containing(&rt.elements(), "旅游"));
    open_card(&mut rt, "京都新名.md");
    assert!(has_text_containing(&rt.elements(), "旅游/日本/京都新名.md"));
    tap_button(&mut rt, strings::BACK);

    // Renaming an unrelated note leaves the current marker untouched.
    open_row_menu(&mut rt, "发布清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "发布清单2");
    confirm(&mut rt, strings::SAVE);
    assert_eq!(
        rt.find_by_role("button", "京都新名.md")
            .unwrap()
            .border_color,
        Some(p.accent)
    );
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_ok());

    // Delete the ancestor folder of the open document: current marker and folder disappear.
    open_row_menu(&mut rt, "旅游");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(!has_text(&rt.elements(), "旅游"));
    assert!(!has_role_name(&rt, "button", "京都新名.md"));
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_err());
    assert_eq!(
        rt.find_by_role("button", "备用.md").unwrap().border_color,
        Some(p.border)
    );

    // Open another note; deleting that current note clears the marker and leaves others plain.
    open_card(&mut rt, "备用.md");
    tap_button(&mut rt, strings::BACK);
    open_row_menu(&mut rt, "备用.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(!has_role_name(&rt, "button", "备用.md"));
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_err());
    assert!(
        rt.elements()
            .iter()
            .filter(|element| {
                element.role == "button"
                    && element
                        .label
                        .as_deref()
                        .is_some_and(|label| label.ends_with(".md") && !label.starts_with("操作："))
            })
            .all(|element| element.border_color == Some(p.border))
    );
    open_card(&mut rt, "发布清单2.md");
    assert!(has_text(&rt.elements(), "发布清单"));
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_ok());
}

#[test]
fn deleting_current_note_clears_preview_and_derived_session_state() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    open_card(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::BACK);
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(rt.find_by_role("image", strings::CURRENT_FILE).is_err());
    // Opening another note still works and starts from its own content.
    open_card(&mut rt, "发布清单.md");
    let preview = rt.elements();
    assert!(has_text(&preview, "发布清单"));
    assert!(!has_text_containing(&preview, "根目录里的说明"));
    tap_button(&mut rt, strings::BACK);
    let p = amarkdown::theme::StudyPalette::light();
    assert_eq!(
        rt.find_by_role("button", "发布清单.md")
            .unwrap()
            .border_color,
        Some(p.accent)
    );
}

#[test]
fn menus_and_dialogs_close_with_esc_scrim_cancel_and_return_focus() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());

    // Header menu: Esc closes and restores focus to 新建.
    open_new_menu(&mut rt);
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::NEW).is_err());
    assert!(rt.find_by_role("button", strings::NEW).unwrap().focused);

    // Header menu cancel button closes and restores focus too.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::CANCEL);
    assert!(rt.find_by_role("dialog", strings::NEW).is_err());
    assert!(rt.find_by_role("button", strings::NEW).unwrap().focused);

    // Scrim tap closes the form dialog opened from the header menu.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    tap_scrim(&mut rt);
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_err());

    // Row menu: scrim closes and returns focus to the row action trigger.
    open_row_menu(&mut rt, "发布清单.md");
    tap_scrim(&mut rt);
    assert!(rt.find_by_role("dialog", "发布清单.md").is_err());
    assert!(
        rt.find_by_role("button", &strings::action_label("发布清单.md"))
            .unwrap()
            .focused
    );

    // Rename dialog: Esc closes and returns focus to the row action trigger.
    open_row_menu(&mut rt, "发布清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_err()
    );
    assert!(
        rt.find_by_role("button", &strings::action_label("发布清单.md"))
            .unwrap()
            .focused
    );

    // Form cancel button closes too.
    open_row_menu(&mut rt, "发布清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    tap_button(&mut rt, strings::CANCEL);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_err()
    );
}

#[test]
fn dialogs_and_search_fit_390x844_and_360x640_without_overflow() {
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        let root = actions_fixture();
        let mut rt = launch_in_viewport(root.path(), viewport);

        // Header controls fit inside the viewport.
        let new_button = rt.find_by_role("button", strings::NEW).unwrap();
        assert_rect_inside_viewport(new_button.rect, viewport, "new button");
        let search = rt.find_by_role("textbox", strings::SEARCH_NOTES).unwrap();
        assert_rect_inside_viewport(search.rect, viewport, "search field");

        // Long delete-folder confirmation fits with buttons reachable inside the dialog.
        open_row_menu(&mut rt, "旅行");
        tap_button(&mut rt, strings::MENU_DELETE);
        let dialog = rt
            .find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .expect("delete folder dialog");
        assert_rect_inside_viewport(dialog.rect, viewport, "delete dialog");
        let cancel = rt.find_by_role("button", strings::CANCEL).unwrap();
        let delete = rt.find_by_role("button", strings::DELETE).unwrap();
        assert_rect_inside_viewport(cancel.rect, viewport, "cancel button");
        assert_rect_inside_viewport(delete.rect, viewport, "delete button");
        assert!(
            dialog.rect[0] <= cancel.rect[0]
                && cancel.rect[0] + cancel.rect[2] <= dialog.rect[0] + dialog.rect[2] + 0.5,
            "buttons inside dialog width"
        );
        tap_button(&mut rt, strings::CANCEL);

        // Form dialog with keyboard-open style narrow width still fits.
        open_new_menu(&mut rt);
        tap_button(&mut rt, strings::MENU_NEW_NOTE);
        let form = rt
            .find_by_role("dialog", strings::TITLE_NEW_NOTE)
            .expect("new note dialog");
        assert_rect_inside_viewport(form.rect, viewport, "form dialog");
        let input = rt.find_by_role("textbox", strings::NAME_LABEL).unwrap();
        assert_rect_inside_viewport(input.rect, viewport, "name input");
        let create = rt.find_by_role("button", strings::CREATE).unwrap();
        assert_rect_inside_viewport(create.rect, viewport, "create button");
        assert!(input.focused);
        tap_button(&mut rt, strings::CANCEL);
    }
}

#[test]
fn rename_and_delete_refresh_active_search_results() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "发布");
    assert!(has_role_name(&rt, "button", "发布清单.md"));

    // Rename a matched note to a different name: query no longer matches -> empty result.
    open_row_menu(&mut rt, "发布清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "其他清单");
    confirm(&mut rt, strings::SAVE);
    assert!(!has_role_name(&rt, "button", "发布清单.md"));
    assert!(!has_role_name(&rt, "button", "其他清单.md"));
    assert!(has_role_name(&rt, "status", strings::NO_SEARCH_MATCHES));
    assert!(root.path().join("项目/其他清单.md").is_file());

    // Clear restores the tree including the renamed card.
    tap_button(&mut rt, strings::CLEAR_SEARCH);
    assert!(has_role_name(&rt, "button", "其他清单.md"));

    // Delete a matched note while searching: result disappears and the tree no longer lists it.
    replace_text_input(&mut rt, strings::SEARCH_NOTES, "其他");
    assert!(has_role_name(&rt, "button", "其他清单.md"));
    open_row_menu(&mut rt, "其他清单.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(has_role_name(&rt, "status", strings::NO_SEARCH_MATCHES));
    assert!(!root.path().join("项目/其他清单.md").exists());
    tap_button(&mut rt, strings::CLEAR_SEARCH);
    assert!(!has_role_name(&rt, "button", "其他清单.md"));
}

#[test]
fn root_group_menu_creates_in_root_and_stays_distinct_from_real_root_named_folder() {
    let root = TempRoot::new("library-root-group-collision");
    root.file("根笔记.md", "# 根\n");
    root.file("根目录/夹内笔记.md", "# 夹内\n");
    let mut rt = launch_in(root.path());

    let root_heading = rt
        .find_by_role("heading", strings::ROOT_GROUP)
        .expect("virtual root group heading");
    assert_eq!(
        root_heading.accessible_name.as_deref(),
        Some(strings::ROOT_GROUP)
    );
    assert_eq!(rt.find_all_by_role("heading", strings::ROOT_GROUP).len(), 1);
    let real_heading_label = strings::folder_heading_label("根目录", "根目录");
    let real_heading = rt
        .find_by_role("heading", &real_heading_label)
        .expect("real folder 根目录 heading is path/kind qualified");
    assert_eq!(
        real_heading.accessible_name.as_deref(),
        Some(real_heading_label.as_str())
    );

    let root_action_name = strings::action_label(strings::ROOT_GROUP);
    let real_action_name = strings::folder_action_label("根目录", "根目录");
    assert_eq!(root_action_name, "操作：根目录");
    assert_eq!(real_action_name, "操作：根目录（文件夹）");
    assert!(rt.find_all_by_role("button", &root_action_name).len() == 1);
    assert!(rt.find_all_by_role("button", &real_action_name).len() == 1);

    // Root group menu only offers create-at-root actions (no rename/delete), and creating from it
    // writes directly under the notes root.
    tap_button(&mut rt, &root_action_name);
    assert!(rt.find_by_role("dialog", strings::ROOT_GROUP).is_ok());
    assert!(
        rt.find_by_role("button", strings::MENU_NEW_NOTE_HERE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("button", strings::MENU_NEW_FOLDER_HERE)
            .is_ok()
    );
    assert!(rt.find_by_role("button", strings::MENU_RENAME).is_err());
    assert!(rt.find_by_role("button", strings::MENU_DELETE).is_err());
    tap_button(&mut rt, strings::MENU_NEW_NOTE_HERE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "根组新建");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("根组新建.md").is_file());
    assert!(!root.path().join("根目录/根组新建.md").exists());
    tap_button(&mut rt, strings::BACK);

    // The real folder named 根目录 has the full folder menu and creates inside itself.
    tap_button(&mut rt, &real_action_name);
    assert!(rt.find_by_role("dialog", &real_heading_label).is_ok());
    assert!(rt.find_by_role("button", strings::MENU_RENAME).is_ok());
    assert!(rt.find_by_role("button", strings::MENU_DELETE).is_ok());
    tap_button(&mut rt, strings::MENU_NEW_NOTE_HERE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "夹内新建");
    confirm(&mut rt, strings::CREATE);
    assert!(root.path().join("根目录/夹内新建.md").is_file());
    tap_button(&mut rt, strings::BACK);
    assert!(has_role_name(&rt, "button", "夹内新建.md"));
}

#[test]
fn deleting_current_note_clears_derived_blocks_outline_and_find_state() {
    let root = TempRoot::new("library-current-delete-derived");
    root.file(
        "甲.md",
        "# 甲\n\n<!-- tabs -->\n# | 标签甲一\n甲一正文\n# | 标签甲二\n甲二正文\n<!-- /tabs -->\n\n<!-- fold -->\n## 甲的折叠\n\n甲折叠正文\n<!-- /fold -->\n",
    );
    root.file(
        "乙.md",
        "# 乙\n\n<!-- tabs -->\n# | 标签乙一\n乙一正文\n# | 标签乙二\n乙二正文\n<!-- /tabs -->\n\n<!-- fold -->\n## 乙的折叠\n\n乙折叠正文\n<!-- /fold -->\n",
    );
    let mut rt = launch_in(root.path());

    open_card(&mut rt, "甲.md");
    assert!(has_text(&rt.elements(), "甲一正文"));
    rt.click_by_role("tab", "标签甲二");
    advance(&mut rt, 0.2);
    assert!(has_text(&rt.elements(), "甲二正文"));
    assert!(!has_text(&rt.elements(), "甲一正文"));
    tap_button(&mut rt, "甲的折叠");
    assert!(has_text(&rt.elements(), "甲折叠正文"));
    tap_button(&mut rt, strings::BACK);

    open_row_menu(&mut rt, "甲.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    confirm(&mut rt, strings::DELETE);
    assert!(!root.path().join("甲.md").exists());

    open_card(&mut rt, "乙.md");
    let preview = rt.elements();
    assert!(has_text(&preview, "乙一正文"));
    assert!(
        !has_text(&preview, "乙二正文"),
        "old selected tab did not migrate into the next document"
    );
    assert!(
        !has_text(&preview, "乙折叠正文"),
        "old expanded fold did not migrate into the next document"
    );
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("button", strings::READING).is_ok());

    // Outline/stats are recomputed for the next document and no stale overlay remains open.
    tap_button(&mut rt, strings::OUTLINE);
    let outline = rt.elements();
    assert!(has_text(&outline, "乙"));
    assert!(!has_text(&outline, "甲"));
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    press_escape(&mut rt);

    // Opening find on the next document starts with an empty query and closed panel state.
    tap_button(&mut rt, strings::SOURCE);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
    tap_button(&mut rt, strings::FIND);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_ok());
    let query = rt
        .find_by_role("textbox", strings::FIND_QUERY_LABEL)
        .expect("find query");
    assert_eq!(query.text.as_deref(), Some(""));
}

#[test]
fn external_rename_conflicts_for_note_and_folder_stay_inline_without_overwrite() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());

    // External note target appears after listing: provider AlreadyExists keeps both files and
    // leaves the rename dialog open.
    root.file("旅行/外部新名.md", "# 外部\n");
    open_row_menu(&mut rt, "周末露营清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "外部新名");
    confirm(&mut rt, strings::SAVE);
    assert!(has_role_name(&rt, "alert", strings::FILE_EXISTS));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    assert_eq!(
        root.read_text("旅行/周末露营清单.md"),
        "# 周末露营清单\n\n周六出发，营地信号差。\n"
    );
    assert_eq!(root.read_text("旅行/外部新名.md"), "# 外部\n");
    tap_button(&mut rt, strings::CANCEL);

    // External folder target appears after listing: provider AlreadyExists keeps source folder.
    root.dir("外部目录");
    root.file("外部目录/保持.md", "# 保持\n");
    open_row_menu(&mut rt, "项目");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "外部目录");
    confirm(&mut rt, strings::SAVE);
    assert!(has_role_name(&rt, "alert", strings::FOLDER_EXISTS));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_FOLDER)
            .is_ok()
    );
    assert!(root.path().join("项目/发布清单.md").is_file());
    assert_eq!(root.read_text("外部目录/保持.md"), "# 保持\n");
    tap_button(&mut rt, strings::CANCEL);
}

#[test]
fn stale_note_rename_and_delete_show_inline_not_found_without_side_effects() {
    let root = actions_fixture();
    root.file("旅行/同行笔记.md", "# 同行\n\n保持不变。\n");
    let mut rt = launch_in(root.path());
    assert!(has_role_name(&rt, "button", "周末露营清单.md"));

    // Externally delete a listed note after the library loaded; its stale row remains clickable.
    std::fs::remove_file(root.path().join("旅行/周末露营清单.md"))
        .expect("remove listed note externally");
    let disk_after_delete = snapshot_tree(root.path());

    // Rename on the stale row reports a readable inline alert and never recreates source/target.
    open_row_menu(&mut rt, "周末露营清单.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    replace_text_input(&mut rt, strings::NAME_LABEL, "改名后");
    confirm(&mut rt, strings::SAVE);
    let not_found = strings::file_error_reason(FileError::NotFound);
    assert!(
        has_role_name(&rt, "alert", not_found),
        "stale rename shows the readable not-found alert"
    );
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok(),
        "rename dialog stays open with the inline error"
    );
    assert!(!root.path().join("旅行/周末露营清单.md").exists());
    assert!(!root.path().join("旅行/改名后.md").exists());
    assert_eq!(root.read_text("旅行/同行笔记.md"), "# 同行\n\n保持不变。\n");
    assert_eq!(snapshot_tree(root.path()), disk_after_delete);
    tap_button(&mut rt, strings::CANCEL);

    // Delete on the same stale row reports the inline alert without deleting any sibling file.
    open_row_menu(&mut rt, "周末露营清单.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_ok()
    );
    confirm(&mut rt, strings::DELETE);
    assert!(
        has_role_name(&rt, "alert", not_found),
        "stale delete shows the readable not-found alert"
    );
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_ok(),
        "delete confirmation stays open with the inline error"
    );
    assert_eq!(snapshot_tree(root.path()), disk_after_delete);
    tap_button(&mut rt, strings::CANCEL);

    // Siblings and the tree remain usable after both stale-row failures.
    tap_button(&mut rt, &strings::expand_folder("日本"));
    assert!(has_role_name(&rt, "button", "京都四日.md"));
    assert!(has_role_name(&rt, "button", "同行笔记.md"));
    assert!(has_role_name(&rt, "button", "发布清单.md"));
    open_card(&mut rt, "同行笔记.md");
    let preview = rt.elements();
    assert_eq!(text_exact(&preview, "同行").role, "heading");
    assert_eq!(root.read_text("旅行/同行笔记.md"), "# 同行\n\n保持不变。\n");
    assert_eq!(snapshot_tree(root.path()), disk_after_delete);
}

#[test]
fn revoking_permission_while_rename_dialog_open_confirms_into_gate_without_provider_call() {
    let root = TempRoot::new("library-revoke-rename");
    root.file("笔记.md", "# 笔记\n\n原始内容。\n");
    root.file("邻居.md", "# 邻居\n\n保持。\n");
    let before = snapshot_tree(root.path());
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);

    open_row_menu(&mut rt, "笔记.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    replace_text_input(&mut rt, strings::NAME_LABEL, "改名");
    control.set_state(FolderState::Revoked);
    confirm(&mut rt, strings::SAVE);

    // Regression (red before preflight authorization sync): confirming this open rename form
    // used to call the provider rename before discovering the revocation.
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::REVOKED_TITLE),
        "revoked folder gate takes over on confirm"
    );
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_err(),
        "rename dialog is cleared by the revoked gate"
    );
    assert_eq!(
        control.rename_calls(),
        0,
        "no provider rename call while revoked"
    );
    assert_eq!(
        control.delete_calls(),
        0,
        "no provider delete call while revoked"
    );
    assert_eq!(snapshot_tree(root.path()), before);
    assert!(!root.path().join("改名.md").exists());

    // Restoring authorization returns to the unchanged library listing and disk bytes.
    control.set_state(FolderState::Ready);
    rt.window_focus(false);
    rt.window_focus(true);
    advance(&mut rt, 0.3);
    let restored = rt.elements();
    assert!(has_text(&restored, strings::LIB_TITLE));
    assert!(has_role_name(&rt, "button", "笔记.md"));
    assert!(has_role_name(&rt, "button", "邻居.md"));
    assert!(!has_role_name(&rt, "button", "改名.md"));
    assert_eq!(snapshot_tree(root.path()), before);
}

#[test]
fn revoking_permission_while_delete_confirm_open_confirms_into_gate_without_provider_call() {
    let root = TempRoot::new("library-revoke-delete");
    root.file("笔记.md", "# 笔记\n\n原始内容。\n");
    root.file("邻居.md", "# 邻居\n\n保持。\n");
    let before = snapshot_tree(root.path());
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let app = State::with_root(NotesRoot::new(backend));
    let mut rt = launch_state(app, false);

    open_row_menu(&mut rt, "笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_ok()
    );
    control.set_state(FolderState::Revoked);
    confirm(&mut rt, strings::DELETE);

    // Regression (red before preflight authorization sync): confirming this delete dialog used
    // to call the provider delete before discovering the revocation.
    let elements = rt.elements();
    assert!(
        has_text(&elements, strings::REVOKED_TITLE),
        "revoked folder gate takes over on confirm"
    );
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_err(),
        "delete confirmation is cleared by the revoked gate"
    );
    assert_eq!(
        control.delete_calls(),
        0,
        "no provider delete call while revoked"
    );
    assert_eq!(
        control.rename_calls(),
        0,
        "no provider rename call while revoked"
    );
    assert_eq!(snapshot_tree(root.path()), before);
    assert_eq!(root.read_text("笔记.md"), "# 笔记\n\n原始内容。\n");

    // Restoring authorization returns to the unchanged library listing and disk bytes.
    control.set_state(FolderState::Ready);
    rt.window_focus(false);
    rt.window_focus(true);
    advance(&mut rt, 0.3);
    let restored = rt.elements();
    assert!(has_text(&restored, strings::LIB_TITLE));
    assert!(has_role_name(&rt, "button", "笔记.md"));
    assert!(has_role_name(&rt, "button", "邻居.md"));
    assert_eq!(snapshot_tree(root.path()), before);
}

#[test]
fn unicode_fold_conflicts_match_search_folding() {
    let root = actions_fixture();
    root.file("Straße.md", "# Straße\n");
    root.file("根目录/Straße.md", "# 子目录 Straße\n");
    let mut rt = launch_in(root.path());

    // Creating a note whose folded name equals an existing note (ß -> ss) is an inline conflict.
    open_new_menu(&mut rt);
    tap_button(&mut rt, strings::MENU_NEW_NOTE);
    replace_text_input(&mut rt, strings::NAME_LABEL, "STRASSE");
    confirm(&mut rt, strings::CREATE);
    assert!(has_role_name(&rt, "alert", strings::FILE_EXISTS));
    assert!(rt.find_by_role("dialog", strings::TITLE_NEW_NOTE).is_ok());
    assert!(!root.path().join("STRASSE.md").exists());
    assert_eq!(root.read_text("Straße.md"), "# Straße\n");
    tap_button(&mut rt, strings::CANCEL);

    // Renaming an existing root note to STRASSE conflicts with the root Straße.md.
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_RENAME);
    replace_text_input(&mut rt, strings::NAME_LABEL, "STRASSE");
    confirm(&mut rt, strings::SAVE);
    assert!(has_role_name(&rt, "alert", strings::FILE_EXISTS));
    assert!(
        rt.find_by_role("dialog", strings::TITLE_RENAME_NOTE)
            .is_ok()
    );
    assert!(root.path().join("根目录笔记.md").is_file());
    assert_eq!(root.read_text("Straße.md"), "# Straße\n");
}

#[test]
fn delete_confirmation_accepts_return_on_focused_delete_button() {
    let root = actions_fixture();
    let mut rt = launch_in(root.path());
    open_row_menu(&mut rt, "根目录笔记.md");
    tap_button(&mut rt, strings::MENU_DELETE);
    let delete = rt
        .find_by_role("button", strings::DELETE)
        .expect("delete confirm button");
    assert!(delete.focusable);
    rt.focus_by_role("button", strings::DELETE);
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("button", strings::DELETE).unwrap().focused);
    press_key(&mut rt, Key::Enter);
    pump(&mut rt);
    assert!(!root.path().join("根目录笔记.md").exists());
    assert!(
        rt.find_by_role("dialog", strings::TITLE_DELETE_NOTE)
            .is_err()
    );
    assert!(!has_role_name(&rt, "button", "根目录笔记.md"));
}

#[test]
fn dialogs_and_buttons_stay_above_keyboard_inset_on_both_viewports() {
    for (viewport, keyboard) in [((390.0, 844.0), 300.0), ((360.0, 640.0), 240.0)] {
        let visible = (viewport.0, viewport.1 - keyboard);
        let root = actions_fixture();
        let mut rt = launch_in_viewport(root.path(), viewport);
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.2);

        let search = rt
            .find_by_role("textbox", strings::SEARCH_NOTES)
            .expect("search field");
        assert_rect_inside_viewport(search.rect, visible, "search field with keyboard");

        // Long delete-folder confirmation fits above the keyboard with reachable buttons.
        open_row_menu(&mut rt, "旅行");
        tap_button(&mut rt, strings::MENU_DELETE);
        let dialog = rt
            .find_by_role("dialog", strings::TITLE_DELETE_FOLDER)
            .expect("delete folder dialog");
        assert_rect_inside_viewport(dialog.rect, visible, "delete dialog with keyboard");
        let cancel = rt.find_by_role("button", strings::CANCEL).unwrap();
        let delete = rt.find_by_role("button", strings::DELETE).unwrap();
        assert_rect_inside_viewport(cancel.rect, visible, "delete cancel with keyboard");
        assert_rect_inside_viewport(delete.rect, visible, "delete button with keyboard");
        tap_button(&mut rt, strings::CANCEL);

        // Form dialog and its input/buttons fit above the keyboard too.
        open_new_menu(&mut rt);
        tap_button(&mut rt, strings::MENU_NEW_NOTE);
        let form = rt
            .find_by_role("dialog", strings::TITLE_NEW_NOTE)
            .expect("new note dialog");
        assert_rect_inside_viewport(form.rect, visible, "form dialog with keyboard");
        let input = rt.find_by_role("textbox", strings::NAME_LABEL).unwrap();
        let create = rt.find_by_role("button", strings::CREATE).unwrap();
        let cancel = rt.find_by_role("button", strings::CANCEL).unwrap();
        assert_rect_inside_viewport(input.rect, visible, "name input with keyboard");
        assert_rect_inside_viewport(create.rect, visible, "create button with keyboard");
        assert_rect_inside_viewport(cancel.rect, visible, "cancel button with keyboard");
        assert!(input.focused);
    }
}
