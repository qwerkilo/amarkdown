use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use rune::{Env, Ime, Key, KeyEvent, Mods, Runtime, col};
use rune_kit::{InlineDecorations, Kit, Markdown};

use super::*;

const WINDOW: (f32, f32) = (390.0, 844.0);

fn launch_raw(state: State, dark: bool, size: (f32, f32)) -> Runtime<State> {
    app_with_state(state).headless_runtime(size, Env::new(dark, 2.0))
}

fn launch(state: State, dark: bool, size: (f32, f32)) -> Runtime<State> {
    let mut rt = launch_raw(state, dark, size);
    rt.frame(0.0);
    advance(&mut rt, 0.7);
    rt
}

fn advance(rt: &mut Runtime<State>, seconds: f64) {
    let step: f64 = 1.0 / 60.0;
    let mut remaining = seconds;
    while remaining > 1e-9 {
        let dt = step.min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

fn key(rt: &mut Runtime<State>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(0.0);
}

fn focus_inline(rt: &mut Runtime<State>) {
    rt.focus_by_role("textbox", "即时预览文本编辑（conceal 尝试）");
    rt.frame(0.0);
    advance(rt, 0.05);
}

fn element(rt: &Runtime<State>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("element {key} missing"))
}

fn tree_has_text(rt: &Runtime<State>, needle: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.text.as_deref().is_some_and(|t| t.contains(needle)))
}

#[test]
fn parse_marks_conceal_and_reveal() {
    let src = "清晨的**雾**还没散";
    let parsed = parse_doc(src);
    assert_eq!(parsed.inlines.len(), 1);
    let elem = &parsed.inlines[0];
    assert_eq!(elem.kind, InlineKind::Bold);
    assert_eq!(&src[elem.content.clone()], "雾");
    let hidden = conceal_ranges(&parsed, (0, 0));
    assert_eq!(hidden, elem.markers);
    let shown = conceal_ranges(&parsed, (elem.content.start + 1, elem.content.start + 1));
    assert!(shown.is_empty(), "active bold element reveals its markers");

    let headings = parse_doc("# 标题\n\n正文");
    let h = &headings.lines[0];
    assert_eq!(h.block, Block::Heading(1));
    assert_eq!(&"# 标题\n\n正文"[h.markers[0].clone()], "# ");
    let away = headings.lines[0].full_end + 1;
    assert!(!conceal_ranges(&headings, (away, away)).is_empty());
    assert!(conceal_ranges(&headings, (1, 1)).is_empty());

    let fences = parse_doc("```rust\nfn main() {}\n```");
    assert_eq!(fences.blocks[1], Block::Code);
    assert_eq!(
        &"```rust\nfn main() {}\n```"[fences.lines[0].markers[0].clone()],
        "```rust\n"
    );
}

#[test]
fn inline_conceal_hides_markers_and_caret_reveals_them() {
    let src = "清晨的**雾**还没散";
    let mut rt = launch(
        State::with_doc(src, Mode::Inline, ThemeKind::Light),
        false,
        WINDOW,
    );
    assert!(
        rt.find_by_role("textbox", "即时预览文本编辑（conceal 尝试）")
            .is_ok()
    );
    assert!(
        tree_has_text(&rt, "清晨的雾还没散"),
        "hidden markers are omitted from rendered text"
    );
    assert!(
        !tree_has_text(&rt, "**"),
        "markers hidden outside active element"
    );
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains("清晨的雾还没散"));
    assert!(!a11y.contains("**"), "a11y exposes only visible text");

    // Put the caret inside the bold element: markers become visible.
    let content_start = src.find("雾").unwrap();
    rt.update(|s, _| s.edit.set_caret(content_start));
    rt.frame(0.0);
    assert!(rt.state.edit.range() == (content_start, content_start));
    assert!(tree_has_text(&rt, "**雾**"), "active element shows markers");
}

#[test]
fn inline_caret_skips_concealed_markers_and_selection_copy_delete_undo() {
    let src = "a**b**c";
    let mut rt = launch(
        State::with_doc(src, Mode::Inline, ThemeKind::Light),
        false,
        WINDOW,
    );
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    focus_inline(&mut rt);
    rt.update(|s, _| s.edit.set_caret(0));
    rt.frame(0.0);

    let mut stops = vec![rt.state.edit.focus];
    for _ in 0..4 {
        key(&mut rt, Key::Right, Mods::default());
        stops.push(rt.state.edit.focus);
    }
    assert_eq!(stops[0], 0);
    assert!(
        stops.contains(&rt.state.edit.text.len()),
        "caret reaches end: {stops:?}"
    );
    // Recorded behaviour of dynamic conceal + reveal: while the bold element is active, its
    // markers are un-concealed, so arrow navigation then lands between the `*` bytes (4, 5).
    assert_eq!(
        stops,
        vec![0, 3, 4, 5, 7],
        "dynamic reveal exposes marker bytes to caret"
    );
    // Static conceal (never revealing while inside) still steps over hidden bytes; prove it with
    // the underlying TextEdit model used by the gate.
    let mut static_edit = TextEdit::new("a**b**c").with_concealed([1..3, 4..6]);
    static_edit.set_caret(0);
    let mut static_stops = vec![static_edit.focus];
    for _ in 0..4 {
        static_edit.key(&KeyEvent::from(Key::Right), None);
        static_stops.push(static_edit.focus);
    }
    assert_eq!(static_stops, vec![0, 3, 6, 7, 7]);
    // Restore the UI field to the start before select-all.
    rt.update(|s, _| s.edit.set_caret(0));
    rt.frame(0.0);

    // Select all visible text (Cmd+A) and copy: Rune copies the full model incl. hidden markers.
    key(&mut rt, Key::Command('a'), Mods::CMD);
    key(&mut rt, Key::Command('c'), Mods::CMD);
    assert_eq!(clipboard.text().as_deref().map(String::as_str), Some(src));

    // Delete selection through the keyboard, then undo/redo restores it.
    key(&mut rt, Key::Backspace, Mods::default());
    assert_eq!(rt.state.edit.text, "");
    rt.frame(0.0);
    assert_eq!(rt.state.session.source, "");
    key(&mut rt, Key::Command('z'), Mods::CMD);
    assert_eq!(rt.state.edit.text, src);
    rt.frame(0.0);
    assert_eq!(rt.state.session.source, src);
    key(&mut rt, Key::Command('z'), Mods::CMD | Mods::SHIFT);
    assert_eq!(rt.state.edit.text, "");

    // Paste text at the caret (empty) inserts into the source and arms autosave.
    clipboard.set_content(rune::ClipboardContent::new("粘贴"));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    assert_eq!(rt.state.edit.text, "粘贴");
    assert_eq!(rt.state.session.source, "粘贴");
}

#[test]
fn inline_ime_autosave_failure_retry_and_theme_palette() {
    let src = "**bold** end";
    let mut rt = launch(
        State::with_doc(src, Mode::Inline, ThemeKind::Light),
        false,
        WINDOW,
    );
    focus_inline(&mut rt);
    rt.update(|s, _| s.edit.set_caret(8));
    rt.frame(0.0);

    rt.ime(Ime::Preedit("日本".to_owned(), Some((0, 6)), Vec::new()));
    rt.frame(0.0);
    assert!(rt.state.edit.is_composing(), "IME preedit is active");
    assert_eq!(rt.state.session.source, src, "preedit is not yet in source");
    rt.finish_composition();
    rt.frame(0.0);
    assert_eq!(rt.state.session.source, "**bold**日本 end");
    assert_eq!(rt.state.session.status, SaveStatus::Saving);
    let due = rt.state.session.due.expect("debounce armed");
    assert!(
        (due - (rt.clock() + DEBOUNCE)).abs() < 0.05,
        "debounce is 600ms"
    );

    // Debounced autosave writes once.
    advance(&mut rt, 0.75);
    assert_eq!(rt.state.session.status, SaveStatus::Saved);
    assert_eq!(rt.state.session.writes, 1);
    assert_eq!(rt.state.session.disk, "**bold**日本 end");

    // Failed write retains the in-memory draft and shows failure.
    rt.state.session.fail_writes = true;
    rt.update(|s, tx| {
        s.edit.insert("!");
        s.on_inline_edit(tx);
    });
    rt.frame(0.0);
    advance(&mut rt, 0.75);
    assert_eq!(rt.state.session.status, SaveStatus::Failed);
    assert_eq!(rt.state.session.source, "**bold**日本! end");
    assert_eq!(rt.state.session.disk, "**bold**日本 end");

    // Retry succeeds and flushes latest source.
    rt.state.session.fail_writes = false;
    rt.update(|s, tx| {
        if let Some(due) = s.session.retry(tx.clock()) {
            tx.wake_at(due);
        }
    });
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    assert_eq!(rt.state.session.status, SaveStatus::Saved);
    assert_eq!(rt.state.session.disk, "**bold**日本! end");

    // Undo/redo cover the source edit and flow through autosave.
    key(&mut rt, Key::Command('z'), Mods::CMD);
    assert_eq!(rt.state.session.source, "**bold**日本 end");
    key(&mut rt, Key::Command('z'), Mods::CMD | Mods::SHIFT);
    assert_eq!(rt.state.session.source, "**bold**日本! end");

    // Theme chips change resolved tokens (canvas fill), including extreme and partial palettes.
    let expected = [
        (ThemeKind::Dark, "theme-dark", Palette::dark().canvas),
        (
            ThemeKind::Extreme,
            "theme-extreme",
            Palette::extreme().canvas,
        ),
        (
            ThemeKind::Partial,
            "theme-partial",
            Palette::partial().canvas,
        ),
        (ThemeKind::Light, "theme-light", Palette::light().canvas),
    ];
    for (kind, key_name, canvas) in expected {
        rt.click(key_name);
        rt.frame(0.0);
        // Rune interpolates explicit fill changes on the retained tree over ~0.4s.
        advance(&mut rt, 0.7);
        assert_eq!(rt.state.theme, kind);
        let root = element(&rt, "proto-root");
        assert_eq!(root.fill, canvas, "canvas token applied for {kind:?}");
    }
}

#[test]
fn preview_hit_testing_returns_only_rendered_offsets() {
    let src = "**粗体** 文字";
    let mut rt = launch(
        State::with_doc(src, Mode::Preview, ThemeKind::Light),
        false,
        WINDOW,
    );
    // Rune exposes heading/text roles from the Markdown component.
    let rect = element(&rt, "markdown-root").rect;
    let mut hit = None;
    for x in [rect[0] + 20.0, rect[0] + 40.0, rect[0] + 80.0] {
        for y in [rect[1] + 12.0, rect[1] + 30.0] {
            if let Some(h) = rt.text_at_in("markdown-root", x, y, true) {
                hit = Some(h);
                break;
            }
        }
        if hit.is_some() {
            break;
        }
    }
    let hit = hit.expect("text_at_in finds rendered Markdown text");
    assert!(
        hit.offset() <= "粗体 文字".len(),
        "offset is in rendered text bytes: {}",
        hit.offset()
    );
    eprintln!(
        "preview TextHit: path={} key={:?} rect={:?} local={:?} offset={}",
        hit.path(),
        hit.key(),
        hit.rect(),
        hit.local(),
        hit.offset()
    );

    // Right-click diagnostic in the prototype UI stores TextHit details in hit_log.
    rt.secondary_down(rect[0] + 30.0, rect[1] + 12.0);
    rt.secondary_up(rect[0] + 30.0, rect[1] + 12.0);
    rt.frame(0.0);
    assert!(
        rt.state.hit_log.starts_with("TextHit:"),
        "got {:?}",
        rt.state.hit_log
    );

    // on_inline_text hooks observe rendered text (no Markdown markers) and expose no source offsets.
    let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut rt2 = Runtime::new(seen.clone(), hook_view, (200.0, 100.0), Env::new(true, 1.0));
    rt2.frame(0.0);
    let texts = seen.borrow().clone();
    assert!(
        texts.iter().any(|t| t == "粗体 文字"),
        "hook sees rendered text without markers: {texts:?}"
    );
    assert!(texts.iter().all(|t| !t.contains("**")));
}

fn hook_view(seen: &Rc<RefCell<Vec<String>>>, _cx: &mut Cx<Rc<RefCell<Vec<String>>>>) -> El {
    let sink = seen.clone();
    let kit = Kit::neutral(true);
    let md = Markdown::new("**粗体** 文字")
        .on_inline_text(move |_ctx, content| {
            sink.borrow_mut().push(content.to_owned());
            InlineDecorations::new()
        })
        .build(&kit);
    col().child(md)
}

#[test]
fn fallback_click_opens_inline_block_editor_and_keeps_other_blocks_rendered() {
    let mut initial = State::with_doc(DEMO_DOC, Mode::Fallback, ThemeKind::Light);
    initial.active_block = None;
    let mut rt = launch(initial, false, WINDOW);
    assert!(rt.find("block-1").is_some());
    assert!(rt.find("block-markdown-1").is_some());
    assert!(rt.find("block-markdown-2").is_some());
    assert!(
        rt.find("source-editor").is_none(),
        "never jumps to full-page source"
    );

    rt.click("block-1");
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    assert_eq!(rt.state.active_block, Some(1));
    let editor = rt
        .find_by_role("textbox", "块 Markdown 源码")
        .expect("inline block editor is a labelled textbox");
    assert!(editor.focused, "clicking a block focuses its inline editor");
    assert!(
        rt.find("block-markdown-0").is_some(),
        "other blocks stay rendered"
    );
    assert!(rt.find("block-markdown-2").is_some());
    assert!(
        rt.find("block-live-preview").is_some(),
        "active block has live re-render"
    );

    rt.update(|s, _| {
        let end = s.block_edit.text.len();
        s.block_edit.set_caret(end);
    });
    rt.frame(0.0);
    type_text(&mut rt, "新增");
    rt.frame(0.0);
    assert!(rt.state.block_edit.text.ends_with("新增"));
    assert!(rt.state.session.source.contains("新增"));
    assert!(
        tree_has_text(&rt, "新增"),
        "live preview re-rendered the edit"
    );
    assert_eq!(rt.state.session.status, SaveStatus::Saving);
    advance(&mut rt, 0.75);
    assert_eq!(rt.state.session.status, SaveStatus::Saved);
    assert!(rt.state.session.disk.contains("新增"));

    rt.click("block-done");
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    assert_eq!(rt.state.active_block, None);
    assert!(rt.find("block-markdown-1").is_some());
}

#[test]
fn compact_viewport_geometry_and_a11y_for_all_modes() {
    let size = (360.0, 640.0);
    for mode in Mode::all() {
        let mut state = State::with_doc(DEMO_DOC, mode, ThemeKind::Light);
        if mode == Mode::Fallback {
            state.active_block = Some(1);
            state.load_active_block();
        }
        let rt = launch(state, false, size);
        let root = element(&rt, "proto-root");
        assert_eq!(root.rect, [0.0, 0.0, 360.0, 640.0]);
        for key_name in [
            "mode-inline",
            "mode-preview",
            "mode-fallback",
            "theme-light",
        ] {
            let r = element(&rt, key_name).rect;
            assert!(
                r[0] >= -0.5 && r[0] + r[2] <= 360.5 && r[1] >= -0.5 && r[1] + r[3] <= 640.5,
                "{key_name} rect {r:?} inside 360x640"
            );
        }
        let main_key = match mode {
            Mode::Inline => "inline-card",
            Mode::Preview => "preview-scroll",
            Mode::Fallback => "fallback-scroll",
        };
        let main = element(&rt, main_key).rect;
        assert!(main[3] > 100.0, "main surface has usable height: {main:?}");
        assert!(
            main[1] + main[3] <= 640.5,
            "{main_key} does not overflow 360x640: {main:?}"
        );
        let a11y = rt.accessibility_json().to_string();
        assert!(a11y.contains("Conceal 尝试"));
        assert!(a11y.contains("块级退路"));
        if mode == Mode::Inline {
            assert!(a11y.contains("即时预览文本编辑（conceal 尝试）"));
        }
        if mode == Mode::Fallback {
            assert!(rt.find_by_role("textbox", "块 Markdown 源码").is_ok());
        }
    }
}

fn long_doc(blocks: usize) -> String {
    let mut s = String::new();
    for i in 0..blocks {
        match i % 5 {
            0 => s.push_str(&format!("## 第 {} 节\n\n", i / 5 + 1)),
            1 => s.push_str(&format!(
                "这是第 {i} 段正文，包含**重点**与 `code`，以及中文内容测试换行布局。\n\n"
            )),
            2 => s.push_str(&format!("- 列表项 {i}\n- 第二项内容\n\n")),
            3 => s.push_str(&format!("> 引用块 {i}，山路很静。\n\n")),
            _ => s.push_str(&format!(
                "```rust\nfn f{i}() {{ println!(\"{i}\"); }}\n```\n\n"
            )),
        }
    }
    s
}

#[test]
fn long_document_performance_notes() {
    let src = long_doc(360);
    eprintln!(
        "long doc: {} blocks / {} bytes",
        block_ranges(&src).len(),
        src.len()
    );

    // Preview (Markdown component with windowed virtualization).
    let mut rt = launch_raw(
        State::with_doc(&src, Mode::Preview, ThemeKind::Light),
        false,
        WINDOW,
    );
    let t0 = Instant::now();
    rt.frame(0.0);
    let preview_initial = t0.elapsed();
    let mut edited = src.clone();
    let insert_at = edited.find("这是第 1 段").unwrap_or(0);
    edited.insert_str(insert_at, "测");
    let t1 = Instant::now();
    rt.update(|s, _| s.session.source = edited);
    rt.frame(0.0);
    let preview_edit = t1.elapsed();
    eprintln!(
        "preview markdown: first frame={preview_initial:?}, one edit rebuild={preview_edit:?}"
    );
    assert!(preview_edit.as_secs_f64() < 10.0);

    // Single TextArea + conceal attempt.
    let mut rt = launch_raw(
        State::with_doc(&src, Mode::Inline, ThemeKind::Light),
        false,
        WINDOW,
    );
    let t_first = Instant::now();
    rt.frame(0.0);
    let conceal_initial = t_first.elapsed();
    advance(&mut rt, 0.1);
    focus_inline(&mut rt);
    rt.update(|s, _| s.edit.set_caret(40));
    rt.frame(0.0);
    let t2 = Instant::now();
    rt.key(KeyEvent::from(Key::Text("测".into())));
    rt.frame(0.0);
    let conceal_key = t2.elapsed();
    eprintln!(
        "conceal TextArea: first frame={conceal_initial:?}, one keystroke rebuild={conceal_key:?}"
    );
    assert!(conceal_key.as_secs_f64() < 10.0);

    // Fallback: active block editor with other blocks rendered (prototype rebuilds every block
    // each frame; production can memoize inactive blocks).
    let mut rt = launch_raw(
        State::with_doc(&src, Mode::Fallback, ThemeKind::Light),
        false,
        WINDOW,
    );
    let t3 = Instant::now();
    rt.frame(0.0);
    let fallback_initial = t3.elapsed();
    advance(&mut rt, 0.1);
    let editor = rt
        .find_by_role("textbox", "块 Markdown 源码")
        .expect("active block editor");
    assert!(!editor.focused);
    rt.focus_by_role("textbox", "块 Markdown 源码");
    rt.frame(0.0);
    rt.update(|s, _| s.block_edit.set_caret(0));
    rt.frame(0.0);
    let t4 = Instant::now();
    rt.key(KeyEvent::from(Key::Text("测".into())));
    rt.frame(0.0);
    let fallback_key = t4.elapsed();
    eprintln!(
        "fallback blocks: first frame={fallback_initial:?}, active-block keystroke rebuild={fallback_key:?}"
    );
    assert!(fallback_key.as_secs_f64() < 10.0);

    // Pure parser cost for conceal ranges on long doc (useful for budget separation).
    let t5 = Instant::now();
    let parsed = parse_doc(&src);
    let _ = conceal_ranges(&parsed, (20, 20));
    let parse_time = t5.elapsed();
    eprintln!("conceal parse+conceal ranges={parse_time:?}");
}
