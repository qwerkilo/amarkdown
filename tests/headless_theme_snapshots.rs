mod common;
use common::*;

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
