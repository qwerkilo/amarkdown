//! Supplementary provider tests for `LocalDir` edge semantics and shared path validation (listed
//! in `docs/amarkdown-audit.md`; the headless libraries/actions suites remain the feature seam it
//! supports). These directly exercise the `FileProvider` contract and atomic no-overwrite/
//! no-resurrect behavior that the UI cannot deterministically force.

use std::sync::{Arc, Barrier};

use amarkdown::files::{FileError, FileProvider, LocalDir, valid_relative_path};
use amarkdown::library::{NameError, child_under, is_same_or_within, same_name, validate_name};
use amarkdown::saf::{SafProvider, SafTransport};
use common::TempRoot;

mod common;

fn assert_no_visible_temps(root: &TempRoot) {
    let mut stack = vec![root.path().to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read directory") {
            let entry = entry.expect("dir entry");
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(
                !name.starts_with(".amarkdown-tmp-") && !name.starts_with(".amarkdown-bak-"),
                "leftover temp/backup {name:?}"
            );
            if entry.path().is_dir() {
                stack.push(entry.path());
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn local_dir_symlinks_stay_within_the_canonical_root() {
    use std::os::unix::fs::symlink;

    let root = TempRoot::new("provider-symlink");
    let outside = TempRoot::new("provider-symlink-outside");
    root.file("real.md", "inside");
    root.file("folder/kept.md", "kept");
    outside.file("secret.md", "outside");
    outside.dir("workspace");

    symlink(
        outside.path().join("secret.md"),
        root.path().join("escape.md"),
    )
    .unwrap();
    symlink(
        outside.path().join("missing.md"),
        root.path().join("dangling.md"),
    )
    .unwrap();
    symlink(
        outside.path().join("workspace"),
        root.path().join("escape-dir"),
    )
    .unwrap();
    symlink("real.md", root.path().join("inside-link.md")).unwrap();
    symlink("folder", root.path().join("folder-link")).unwrap();

    let dir = LocalDir::new(root.path());

    // Escaping symlinks (including dangling ones) are rejected by every operation and never touch
    // outside files. Regression: before canonical containment these operations followed the
    // symlink and returned Ok or wrote outside the notes root.
    assert_eq!(dir.read("escape.md").unwrap_err(), FileError::InvalidName);
    assert_eq!(dir.read("dangling.md").unwrap_err(), FileError::InvalidName);
    assert_eq!(
        dir.write("dangling.md", b"x").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.create_file("dangling.md", b"x").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.create_dir("dangling.md").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.delete("dangling.md").unwrap_err(),
        FileError::InvalidName
    );
    assert!(!outside.path().join("missing.md").exists());
    assert_eq!(
        dir.write("escape.md", b"changed").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.create_file("escape.md", b"changed").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.create_file("escape-dir/new.md", b"x").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.create_dir("escape-dir/sub").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.rename("escape.md", "moved.md").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.rename("real.md", "escape.md").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.rename("real.md", "escape-dir/moved.md").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(dir.delete("escape.md").unwrap_err(), FileError::InvalidName);
    assert_eq!(
        dir.delete("escape-dir").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(
        dir.list_dir("escape-dir").unwrap_err(),
        FileError::InvalidName
    );
    assert_eq!(outside.read_text("secret.md"), "outside");
    assert!(!outside.path().join("workspace/new.md").exists());
    assert!(!outside.path().join("workspace/sub").exists());
    assert!(!outside.path().join("workspace/moved.md").exists());
    assert_eq!(root.read_text("real.md"), "inside");

    // Listing skips escaping symlinks but retains in-root links.
    let listed: Vec<String> = dir
        .list_dir("")
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert!(listed.contains(&"inside-link.md".to_owned()), "{listed:?}");
    assert!(listed.contains(&"folder-link".to_owned()), "{listed:?}");
    assert!(!listed.contains(&"escape.md".to_owned()), "{listed:?}");
    assert!(!listed.contains(&"escape-dir".to_owned()), "{listed:?}");
    assert!(!listed.contains(&"dangling.md".to_owned()), "{listed:?}");

    // In-root symlinks keep working and mutations land inside the root.
    assert_eq!(dir.read("inside-link.md").unwrap(), b"inside");
    assert_eq!(dir.read("folder-link/kept.md").unwrap(), b"kept");
    assert_eq!(
        dir.list_dir("folder-link").unwrap()[0].name,
        "kept.md".to_owned()
    );
    dir.write("inside-link.md", b"updated").unwrap();
    assert_eq!(root.read_text("real.md"), "updated");
    dir.create_file("folder-link/new.md", b"new").unwrap();
    assert_eq!(root.read_text("folder/new.md"), "new");

    // A notes root that is itself a symlink still uses its canonical target as the boundary.
    let link_root = outside.path().join("notes-link");
    symlink(root.path(), &link_root).unwrap();
    let linked = LocalDir::new(&link_root);
    assert_eq!(linked.read("real.md").unwrap(), b"updated");
    assert_eq!(
        linked.read("escape.md").unwrap_err(),
        FileError::InvalidName
    );
    linked.write("real.md", b"via-link").unwrap();
    assert_eq!(root.read_text("real.md"), "via-link");
}

#[test]
fn shared_path_rule_rejects_empty_dot_and_duplicate_segments() {
    assert!(valid_relative_path("", true));
    assert!(!valid_relative_path("", false));
    for path in ["/abs", "../escape", "a/../b", "a//b", "a/", "..", "."] {
        assert!(
            !valid_relative_path(path, true),
            "valid_relative_path({path:?})"
        );
        assert!(
            !valid_relative_path(path, false),
            "valid_relative_path({path:?})"
        );
    }
    for path in ["a.md", "旅行/周末.md", ".hidden.md"] {
        assert!(valid_relative_path(path, false), "{path:?}");
    }
    for path in ["a\\b.md", "a\u{1}b.md", "旅行/\u{7}"] {
        assert!(!valid_relative_path(path, false), "invalid {path:?}");
        assert!(!valid_relative_path(path, true), "invalid {path:?}");
    }

    let root = TempRoot::new("provider-paths");
    let dir = LocalDir::new(root.path());
    for path in [
        "",
        "/abs",
        "../escape",
        "a/../b",
        "a//b",
        "./a.md",
        "a/",
        "..",
        ".",
    ] {
        assert_eq!(
            dir.read(path).unwrap_err(),
            FileError::InvalidName,
            "read({path:?})"
        );
        assert_eq!(
            dir.create_file(path, b"x").unwrap_err(),
            FileError::InvalidName,
            "create_file({path:?})"
        );
        assert_eq!(
            dir.create_dir(path).unwrap_err(),
            FileError::InvalidName,
            "create_dir({path:?})"
        );
        assert_eq!(
            dir.rename(path, "ok.md").unwrap_err(),
            FileError::InvalidName,
            "rename({path:?}, ok)"
        );
        assert_eq!(
            dir.rename("ok.md", path).unwrap_err(),
            FileError::InvalidName,
            "rename(ok, {path:?})"
        );
        assert_eq!(
            dir.delete(path).unwrap_err(),
            FileError::InvalidName,
            "delete({path:?})"
        );
    }
    assert_eq!(dir.list_dir("").unwrap(), []);
    assert_eq!(dir.list_dir("missing").unwrap_err(), FileError::NotFound);
}

struct RejectAllTransport;
impl SafTransport for RejectAllTransport {
    fn root_status(&self) -> String {
        "ready".to_owned()
    }
    fn pick_folder(&self) -> String {
        "ok".to_owned()
    }
    fn list_dir(&self, _path: &str) -> String {
        r#"{"ok":false,"error":"invalid_name"}"#.to_owned()
    }
    fn read_file(&self, _path: &str) -> Option<Vec<u8>> {
        None
    }
    fn last_error(&self) -> String {
        "invalid_name".to_owned()
    }
    fn write_file(&self, _path: &str, _bytes: &[u8]) -> String {
        "invalid_name".to_owned()
    }
    fn create_file(&self, _path: &str, _bytes: &[u8]) -> String {
        "invalid_name".to_owned()
    }
    fn create_dir(&self, _path: &str) -> String {
        "invalid_name".to_owned()
    }
    fn rename(&self, _from: &str, _to: &str) -> String {
        "invalid_name".to_owned()
    }
    fn delete(&self, _path: &str) -> String {
        "invalid_name".to_owned()
    }
}

#[test]
fn saf_provider_uses_the_same_path_rule_before_crossing_the_bridge() {
    let provider = SafProvider::new(RejectAllTransport);
    for path in [
        "/abs",
        "../escape",
        "a/../b",
        "a//b",
        "./a",
        "a/",
        "..",
        ".",
    ] {
        assert_eq!(
            provider.list_dir(path).unwrap_err(),
            FileError::InvalidName,
            "list_dir({path:?})"
        );
        assert_eq!(
            provider.read(path).unwrap_err(),
            FileError::InvalidName,
            "read({path:?})"
        );
        assert_eq!(
            provider.write(path, b"x").unwrap_err(),
            FileError::InvalidName,
            "write({path:?})"
        );
        assert_eq!(
            provider.create_file(path, b"x").unwrap_err(),
            FileError::InvalidName,
            "create_file({path:?})"
        );
        assert_eq!(
            provider.create_dir(path).unwrap_err(),
            FileError::InvalidName,
            "create_dir({path:?})"
        );
        assert_eq!(
            provider.delete(path).unwrap_err(),
            FileError::InvalidName,
            "delete({path:?})"
        );
        assert_eq!(
            provider.rename(path, "ok.md").unwrap_err(),
            FileError::InvalidName,
            "rename({path:?}, ok)"
        );
        assert_eq!(
            provider.rename("ok.md", path).unwrap_err(),
            FileError::InvalidName,
            "rename(ok, {path:?})"
        );
    }
    assert_eq!(provider.read("").unwrap_err(), FileError::InvalidName);
}

#[test]
fn create_file_and_dir_enforce_parent_absence_and_writability() {
    let root = TempRoot::new("provider-create");
    let dir = LocalDir::new(root.path());

    assert_eq!(
        dir.create_file("missing/note.md", b"x").unwrap_err(),
        FileError::NotFound
    );
    assert_eq!(
        dir.create_dir("missing/sub").unwrap_err(),
        FileError::NotFound
    );

    dir.create_file("note.md", b"hello").expect("create file");
    assert_eq!(root.bytes("note.md"), b"hello");
    assert_eq!(
        dir.create_file("note.md", b"other").unwrap_err(),
        FileError::AlreadyExists
    );
    assert_eq!(root.bytes("note.md"), b"hello");
    dir.create_dir("folder").expect("create dir");
    assert_eq!(
        dir.create_file("folder", b"x").unwrap_err(),
        FileError::AlreadyExists
    );
    assert_eq!(
        dir.create_dir("note.md").unwrap_err(),
        FileError::AlreadyExists
    );
    assert!(root.path().join("folder").is_dir());

    dir.set_writable(false);
    assert_eq!(
        dir.create_file("blocked.md", b"x").unwrap_err(),
        FileError::Unwritable
    );
    assert_eq!(
        dir.create_dir("blocked").unwrap_err(),
        FileError::Unwritable
    );
    assert!(!root.path().join("blocked.md").exists());
    assert!(!root.path().join("blocked").exists());
    assert_no_visible_temps(&root);
}

#[test]
fn rename_and_delete_report_missing_sources_and_preserve_existing_destinations() {
    let root = TempRoot::new("provider-rename-delete");
    root.file("from.md", "source");
    root.file("existing.md", "existing");
    root.file("keep/child.md", "child");
    let dir = LocalDir::new(root.path());

    assert_eq!(
        dir.rename("missing.md", "to.md").unwrap_err(),
        FileError::NotFound
    );
    assert_eq!(
        dir.rename("from.md", "existing.md").unwrap_err(),
        FileError::AlreadyExists
    );
    assert_eq!(root.read_text("from.md"), "source");
    assert_eq!(root.read_text("existing.md"), "existing");
    assert_eq!(
        dir.rename("from.md", "missing-parent/to.md").unwrap_err(),
        FileError::NotFound
    );
    assert_eq!(root.read_text("from.md"), "source");

    dir.rename("from.md", "renamed.md").expect("rename file");
    assert!(!root.path().join("from.md").exists());
    assert_eq!(root.read_text("renamed.md"), "source");
    dir.rename("keep", "kept").expect("rename folder");
    assert!(!root.path().join("keep").exists());
    assert_eq!(root.read_text("kept/child.md"), "child");

    assert_eq!(dir.delete("missing.md").unwrap_err(), FileError::NotFound);
    assert_eq!(
        dir.delete("missing-folder").unwrap_err(),
        FileError::NotFound
    );
    dir.delete("kept").expect("recursive folder delete");
    assert!(!root.path().join("kept").exists());
    assert_no_visible_temps(&root);
}

#[test]
fn concurrent_rename_race_never_overwrites_destination_or_loses_source() {
    let root = TempRoot::new("provider-rename-race");
    let dir = LocalDir::new(root.path());
    for round in 0..64 {
        let src = format!("round-{round}.md");
        let dst = format!("dest-{round}.md");
        root.file(&src, "source");
        let barrier = Arc::new(Barrier::new(2));
        let dir_a = dir.clone();
        let src_a = src.clone();
        let dst_a = dst.clone();
        let barrier_a = Arc::clone(&barrier);
        let rename = std::thread::spawn(move || {
            barrier_a.wait();
            dir_a.rename(&src_a, &dst_a)
        });
        let root_path = root.path().to_path_buf();
        let dst_b = dst.clone();
        let barrier_b = Arc::clone(&barrier);
        let create = std::thread::spawn(move || {
            barrier_b.wait();
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(root_path.join(&dst_b))
                .map(|mut file| {
                    use std::io::Write;
                    let _ = file.write_all(b"external");
                })
        });
        let rename_result = rename.join().unwrap();
        let create_result = create.join().unwrap();
        let source_exists = root.path().join(&src).exists();
        let source_bytes = std::fs::read(root.path().join(&src)).ok();
        let dest_bytes = std::fs::read(root.path().join(&dst)).expect("destination exists");
        match rename_result {
            Ok(()) => {
                assert_eq!(dest_bytes, b"source");
                assert!(!source_exists);
                assert!(create_result.is_err(), "creator must not overwrite rename");
            }
            Err(FileError::AlreadyExists) => {
                assert_eq!(dest_bytes, b"external");
                assert_eq!(source_bytes.as_deref(), Some(b"source".as_slice()));
                assert!(create_result.is_ok());
            }
            Err(other) => panic!("unexpected rename error: {other:?}"),
        }
    }
}

#[test]
fn validate_name_rejects_control_characters_and_trims_outer_space() {
    for raw in [
        "坏\u{0001}名字",
        "坏\t名字",
        "坏\n名字",
        "坏\r名字",
        " 坏\u{0007}名字 ",
    ] {
        assert_eq!(validate_name(raw), Err(NameError::Invalid), "{raw:?}");
    }
    assert_eq!(validate_name("  合法名字  "), Ok("合法名字".to_owned()));
    assert_eq!(validate_name("   "), Err(NameError::Empty));
}

#[test]
fn same_name_uses_unicode_fold_symmetrically() {
    assert!(same_name("Straße.md", "STRASSE.md"));
    assert!(same_name("STRASSE.md", "Straße.md"));
    assert!(same_name("CAFÉ.md", "café.md"));
    assert!(!same_name("CAFÉ.md", "cafe.md"));
    assert!(!same_name("周末.md", "周日.md"));
    assert!(!same_name("a.md", "b.md"));
}

#[test]
fn child_under_and_is_same_or_within_respect_slash_boundaries() {
    assert_eq!(
        child_under("旅行/日本/京都.md", "旅行"),
        Some("日本/京都.md")
    );
    assert_eq!(child_under("旅行", "旅行"), None);
    assert_eq!(child_under("旅行者/a.md", "旅行"), None);
    assert_eq!(child_under("a.md", ""), Some("a.md"));
    assert!(is_same_or_within("旅行", "旅行"));
    assert!(is_same_or_within("旅行/日本", "旅行"));
    assert!(!is_same_or_within("旅行者", "旅行"));
}
