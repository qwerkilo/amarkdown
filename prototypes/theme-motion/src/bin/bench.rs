use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use rune::{App, AppSpec, Cx, El, Env, Image, Key, KeyEvent, Pixels, Runtime, Tx};
use theme_motion_prototype::{
    AIR_PETALS, LARGE_FILE_BYTES, LARGE_FILE_CHARS, MotionIntensity, MotionPlan, MotionSettings,
    PAPER_H, PAPER_W, State, Surface, TITLE_PETALS, WINDOW, app, build_motion_layer, decode_asset,
    is_large_document,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("all");
    match mode {
        "policy" => policy(),
        "runtime" => runtime_checks(),
        "pacing" => pacing(),
        "assets" => assets(args.get(1..).unwrap_or(&[])),
        "anim" => anim(args.get(1).map(String::as_str)),
        "all" => {
            policy();
            runtime_checks();
            pacing();
            assets(&[]);
            anim(None);
        }
        other => {
            eprintln!("unknown bench mode {other:?}; use policy|runtime|pacing|assets|anim|all");
            std::process::exit(2);
        }
    }
}

fn ok(name: &str, pass: bool) {
    println!("[{}] {name}", if pass { "PASS" } else { "FAIL" });
    if !pass {
        std::process::exit(1);
    }
}

fn mem_rss_kb() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }
    0
}

fn mem_hwm_kb() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            return rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }
    0
}

fn policy() {
    println!("\n== Policy matrix ==");
    let d = MotionSettings::default();
    ok(
        "default settings = Gentle + all four protections",
        d.intensity == MotionIntensity::Gentle
            && d.respect_reduced_motion
            && d.pause_while_typing
            && d.pause_in_background
            && d.disable_large_files,
    );
    let fallback = MotionSettings::from_stored(Some("loud"), None, None, None, None);
    ok(
        "malformed/missing settings fall back to Gentle + four protections",
        fallback == d,
    );

    ok(
        "63 KiB boundary: 65535 active",
        !is_large_document(LARGE_FILE_BYTES - 1, 0),
    );
    ok(
        "64 KiB boundary: 65536 large",
        is_large_document(LARGE_FILE_BYTES, 0),
    );
    ok(
        "char boundary: 29999 active",
        !is_large_document(29_999, LARGE_FILE_CHARS - 1),
    );
    ok(
        "char boundary: 30000 large",
        is_large_document(30_000, LARGE_FILE_CHARS),
    );
    // 21,845 CJK chars = 65,535 UTF-8 bytes (below both), one more char crosses 64 KiB.
    ok(
        "UTF-8 byte threshold crosses before char threshold",
        !is_large_document(21_845 * 3, 21_845) && is_large_document(21_846 * 3, 21_846),
    );

    let mut s = State::default();
    s.surface = Surface::Preview;
    let full = |s: &mut State| s.settings.intensity = MotionIntensity::Full;
    full(&mut s);
    ok(
        "preview/full active",
        s.motion_plan(false) == MotionPlan::Active { full: true },
    );

    s.settings.intensity = MotionIntensity::Off;
    ok("off = static", s.motion_plan(false) == MotionPlan::Static);
    full(&mut s);

    s.settings.respect_reduced_motion = true;
    ok(
        "system reduced motion respected = static",
        s.motion_plan(true) == MotionPlan::Static,
    );
    s.settings.respect_reduced_motion = false;
    ok(
        "unprotected reduced motion = active",
        s.motion_plan(true) == MotionPlan::Active { full: true },
    );
    s.settings.respect_reduced_motion = true;

    s.typing_paused = true;
    ok(
        "typing pause = frozen",
        s.motion_plan(false) == MotionPlan::Frozen { full: true },
    );
    s.settings.pause_while_typing = false;
    ok(
        "typing pause disabled = active",
        s.motion_plan(false) == MotionPlan::Active { full: true },
    );
    s.settings.pause_while_typing = true;
    s.typing_paused = false;

    s.focused = false;
    ok(
        "background (unfocused) = frozen",
        s.motion_plan(false) == MotionPlan::Frozen { full: true },
    );
    s.settings.pause_in_background = false;
    ok(
        "background pause disabled = active",
        s.motion_plan(false) == MotionPlan::Active { full: true },
    );
    s.settings.pause_in_background = true;
    s.focused = true;

    s.visible = false;
    ok(
        "background (hidden) = frozen",
        s.motion_plan(false) == MotionPlan::Frozen { full: true },
    );
    s.visible = true;

    s.set_document("a".repeat(LARGE_FILE_BYTES));
    ok(
        "large file = static",
        s.motion_plan(false) == MotionPlan::Static,
    );
    s.settings.disable_large_files = false;
    ok(
        "large-file protection disabled = active",
        s.motion_plan(false) == MotionPlan::Active { full: true },
    );
    s.settings.disable_large_files = true;
    // 21,845 CJK chars = 65,535 UTF-8 bytes, still under both gates (char count < 30,000).
    s.set_document("字".repeat(21_845));
    ok(
        "just below 64 KiB (65,535 UTF-8 bytes, 21,845 chars) = active",
        s.motion_plan(false) == MotionPlan::Active { full: true },
    );
    s.set_document("a".repeat(LARGE_FILE_CHARS));
    ok(
        "30,000 ASCII chars = static",
        s.motion_plan(false) == MotionPlan::Static,
    );
    s.set_document("字".repeat(21_846));
    ok(
        "multi-byte UTF-8 crosses 64 KiB = static",
        s.motion_plan(false) == MotionPlan::Static,
    );

    s.set_document("small");
    for surface in [Surface::SourceEditor, Surface::Settings] {
        s.surface = surface;
        ok(
            &format!("{surface:?} surface = static"),
            s.motion_plan(false) == MotionPlan::Static,
        );
    }
    s.surface = Surface::Preview;
    ok("back to preview = active", s.motion_plan(false).active());
}

fn find_element(rt: &Runtime<State>, key: &str) -> bool {
    rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
}

fn motion_layer_present(rt: &Runtime<State>) -> bool {
    find_element(rt, "motion-layer")
}

fn advance<S>(rt: &mut Runtime<S>, secs: f64) {
    let mut remaining = secs;
    while remaining > 1e-9 {
        let dt = (1.0f64 / 60.0).min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

fn pose(rt: &Runtime<State>) -> Option<([f32; 4], f32)> {
    rt.presented("petal-0")
}

fn pose_changed(a: Option<([f32; 4], f32)>, b: Option<([f32; 4], f32)>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            a.1 != b.1
                || a.0
                    .iter()
                    .zip(b.0.iter())
                    .any(|(x, y)| (x - y).abs() > 1e-4)
        }
        _ => false,
    }
}

fn runtime_checks() {
    println!("\n== Runtime checks (headless App seam) ==");
    let mut rt = app().headless_runtime(WINDOW, Env::new(false, 2.0));
    rt.frame(0.0);

    ok(
        "initial preview has motion layer",
        motion_layer_present(&rt),
    );
    ok(
        "initial state is Gentle/active",
        rt.state.settings.intensity == MotionIntensity::Gentle,
    );
    let petal_count = rt
        .elements()
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("petal-")))
        .count();
    ok(
        &format!("gentle mounts {TITLE_PETALS} title petals (observed {petal_count})"),
        petal_count == TITLE_PETALS,
    );
    ok("motion layer reports animating", rt.animating());
    println!(
        "  warmup: animating={} next_wake={:?} clock={:.3} elements={}",
        rt.animating(),
        rt.next_wake(),
        rt.clock(),
        rt.elements().len()
    );

    let p0 = pose(&rt);
    advance(&mut rt, 0.6);
    let p1 = pose(&rt);
    ok(
        "renderer-driven petal pose advances over 0.6 s",
        pose_changed(p0, p1),
    );
    ok("still animating after 0.6 s", rt.animating());

    // Full intensity mounts edge particles.
    rt.update(|s, _| s.settings.intensity = MotionIntensity::Full);
    rt.frame(0.0);
    let air_count = rt
        .elements()
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("air-") && !k.starts_with("air-haze-"))
        })
        .count();
    ok(
        &format!("full mounts {AIR_PETALS} edge petals (observed {air_count})"),
        air_count == AIR_PETALS,
    );

    // Typing pause via the real TextArea change path.
    let _ = rt.click("typing-probe");
    rt.frame(0.0);
    let before_text = rt.state.editor.text.clone();
    let _ = rt.key(KeyEvent::from(Key::Text("x".into())));
    rt.frame(0.0);
    let typed = rt.state.editor.text != before_text;
    if typed {
        ok(
            "key input edited the focused TextArea and started typing pause",
            rt.state.typing_paused,
        );
    } else {
        // Fall back to the same handler the TextArea calls, and report honestly.
        rt.update(|s, tx| s.note_typing(tx));
        rt.frame(0.0);
        ok(
            "TextArea change did not fire from synthetic click; direct note_typing handler paused",
            rt.state.typing_paused,
        );
    }
    ok(
        "typing pause freezes motion (time_scale 0)",
        !rt.animating(),
    );
    let frozen_a = pose(&rt);
    advance(&mut rt, 1.0);
    let frozen_b = pose(&rt);
    ok(
        "pose stays frozen during first 1.0 s of typing pause",
        !pose_changed(frozen_a, frozen_b),
    );
    ok(
        "still typing-paused at 1.0 s (deadline 1.5 s)",
        rt.state.typing_paused,
    );
    println!(
        "  while typing-paused: animating={} next_wake={:?}",
        rt.animating(),
        rt.next_wake()
    );
    advance(&mut rt, 0.55);
    ok("resumes after 1.5 s deadline", !rt.state.typing_paused);
    ok("animating again after resume", rt.animating());
    let resumed_a = pose(&rt);
    advance(&mut rt, 0.5);
    let resumed_b = pose(&rt);
    ok(
        "pose advances after resume",
        pose_changed(resumed_a, resumed_b),
    );

    // A second edit before the deadline resets the 1.5 s window.
    let _ = rt.key(KeyEvent::from(Key::Text("y".into())));
    rt.frame(0.0);
    ok("second typing edit pauses again", rt.state.typing_paused);
    advance(&mut rt, 1.0);
    let _ = rt.key(KeyEvent::from(Key::Text("z".into())));
    rt.frame(0.0);
    advance(&mut rt, 1.0);
    ok(
        "typing again resets the deadline (still paused 1.0 s after last edit)",
        rt.state.typing_paused && !rt.animating(),
    );
    advance(&mut rt, 0.55);
    ok(
        "resumes 1.5 s after the last edit",
        !rt.state.typing_paused && rt.animating(),
    );

    // Focus loss (background) freezes, focus regain resumes.
    rt.window_focus(false);
    rt.frame(0.0);
    ok("on_focus(false) reached state", !rt.state.focused);
    ok("focus loss freezes motion", !rt.animating());
    let bg_a = pose(&rt);
    advance(&mut rt, 0.5);
    ok(
        "pose stays frozen in background",
        !pose_changed(bg_a, pose(&rt)),
    );
    rt.window_focus(true);
    rt.frame(0.0);
    ok(
        "on_focus(true) resumes motion",
        rt.state.focused && rt.animating(),
    );

    // Visibility loss via set_live_visible(false) -> on_visibility(false).
    rt.set_live_visible(false);
    rt.frame(0.0);
    let visibility_hook_seen = !rt.state.visible;
    if visibility_hook_seen {
        ok("on_visibility(false) freezes motion", !rt.animating());
    } else {
        println!(
            "  [INFO] set_live_visible(false) did not invoke on_visibility in this headless build"
        );
    }
    rt.set_live_visible(true);
    rt.frame(0.0);
    ok("motion resumes after visibility restore", rt.animating());

    // Reduced motion through the real runtime system-preference setter.
    rt.set_system_reduced_motion(true);
    rt.frame(0.0);
    ok(
        "system reduced motion unmounts motion (static)",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    rt.update(|s, _| s.settings.respect_reduced_motion = false);
    rt.frame(0.0);
    ok(
        "unprotected reduced motion runs loops",
        motion_layer_present(&rt) && rt.animating(),
    );
    rt.update(|s, _| s.settings.respect_reduced_motion = true);
    rt.set_system_reduced_motion(false);
    rt.frame(0.0);
    ok(
        "restored motion after reduced-motion test",
        motion_layer_present(&rt) && rt.animating(),
    );

    // Large-file gating through state/view.
    rt.update(|s, _| s.set_document("字".repeat(21_845)));
    rt.frame(0.0);
    ok(
        "65,535 UTF-8 bytes / 21,845 chars still animates",
        motion_layer_present(&rt) && rt.animating(),
    );
    rt.update(|s, _| s.set_document("a".repeat(LARGE_FILE_BYTES)));
    rt.frame(0.0);
    ok(
        "65,536 bytes disables motion",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    rt.update(|s, _| s.set_document("a".repeat(LARGE_FILE_CHARS - 1)));
    rt.frame(0.0);
    ok(
        "29,999 ASCII chars still animates",
        motion_layer_present(&rt) && rt.animating(),
    );
    rt.update(|s, _| s.set_document("a".repeat(LARGE_FILE_CHARS)));
    rt.frame(0.0);
    ok(
        "30,000 ASCII chars disables motion",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    rt.update(|s, _| s.set_document("字".repeat(21_846)));
    rt.frame(0.0);
    ok(
        "65,538 UTF-8 bytes (21,846 CJK chars) disables motion",
        !motion_layer_present(&rt) && !rt.animating(),
    );

    // Surface gating.
    rt.update(|s, _| {
        s.set_document("small");
        s.surface = Surface::SourceEditor;
    });
    rt.frame(0.0);
    ok(
        "source editor has no motion layer and is not animating",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    rt.update(|s, _| s.surface = Surface::Settings);
    rt.frame(0.0);
    ok(
        "settings has no motion layer and is not animating",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    rt.update(|s, _| s.surface = Surface::Preview);
    rt.frame(0.0);
    ok(
        "preview restores motion",
        motion_layer_present(&rt) && rt.animating(),
    );

    // Off state.
    rt.update(|s, _| s.settings.intensity = MotionIntensity::Off);
    rt.frame(0.0);
    ok(
        "Off unmounts motion",
        !motion_layer_present(&rt) && !rt.animating(),
    );
    println!(
        "  process RSS after runtime checks: {} KiB, HWM {} KiB",
        mem_rss_kb(),
        mem_hwm_kb()
    );
}

// ---------------------------------------------------------------------------------------------
// Pacing / CPU benchmark
// ---------------------------------------------------------------------------------------------

struct PacingState {
    /// 0 = static (no motion layer), 1 = motion layer mounted.
    mode: u8,
    full: bool,
    fps: f32,
    air: Option<usize>,
    paused: bool,
}

fn pacing_view(s: &PacingState, _cx: &mut Cx<PacingState>) -> El {
    let paper = rune::el()
        .key("paper")
        .size(PAPER_W, PAPER_H)
        .fill(rune::color::hex("#fffdf8").unwrap())
        .radius(14.0)
        .clip_rounded(14.0);
    let paper = if s.mode == 1 {
        paper.child(build_motion_layer(
            s.full,
            s.fps,
            s.air,
            s.paused,
            MotionIntensity::Full,
        ))
    } else {
        paper
    };
    rune::el()
        .key("root")
        .size(WINDOW.0, WINDOW.1)
        .fill(rune::color::hex("#f4f1e8").unwrap())
        .child(paper.absolute(20.0, 56.0))
}

fn pacing_case(name: &str, full: bool, fps: f32, air: Option<usize>, paused: bool, mode: u8) {
    let state = PacingState {
        mode,
        full,
        fps,
        air,
        paused,
    };
    let mut rt = Runtime::new(state, pacing_view, WINDOW, Env::new(false, 2.0));
    rt.frame(0.0);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let animating_before = rt.animating();
    let next_wake_before = rt.next_wake();
    let elements = rt.elements().len();
    let rss_before = mem_rss_kb();
    let mut samples = Vec::with_capacity(600);
    let start = Instant::now();
    for _ in 0..600 {
        let t0 = Instant::now();
        rt.frame(1.0 / 60.0);
        samples.push(t0.elapsed().as_secs_f64() * 1e6);
    }
    let total_ms = start.elapsed().as_secs_f64() * 1000.0;
    let rss_after = mem_rss_kb();
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    let p50 = samples[samples.len() / 2];
    let p95 = samples[(samples.len() as f64 * 0.95) as usize];
    let max = *samples.last().unwrap();
    println!(
        "{name:>16}: mean={mean:7.1}us p50={p50:7.1}us p95={p95:7.1}us max={max:7.1}us total={total_ms:7.1}ms \
         animating={animating_before} next_wake={next_wake_before:?} elements={elements} rss_delta={:+}KiB",
        rss_after as i64 - rss_before as i64
    );
}

fn pacing() {
    println!("\n== Headless frame pacing (600 forced 60 Hz frame() steps = 10 s virtual time) ==");
    println!(
        "host: {} cores, RSS baseline {} KiB, HWM {} KiB",
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0),
        mem_rss_kb(),
        mem_hwm_kb()
    );
    pacing_case("static", false, 30.0, None, false, 0);
    pacing_case("gentle@30", false, 30.0, None, false, 1);
    pacing_case("full@30", true, 30.0, None, false, 1);
    pacing_case("full@60", true, 60.0, None, false, 1);
    pacing_case("full+120@30", true, 30.0, Some(120), false, 1);
    pacing_case("full@30paused", true, 30.0, None, true, 1);
    println!(
        "  process RSS after pacing: {} KiB, HWM {} KiB",
        mem_rss_kb(),
        mem_hwm_kb()
    );
}

// ---------------------------------------------------------------------------------------------
// Asset / animated-image benchmark
// ---------------------------------------------------------------------------------------------

fn assets(extra_args: &[String]) {
    println!("\n== Asset decode ==");
    let mut paths: Vec<PathBuf> = extra_args.iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        let embedded = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/title-branch.svg");
        paths.push(embedded);
        let samples = PathBuf::from("/tmp/opencode/t01-upstream/samples");
        for name in ["akatsuki-night.svg", "divide.webp", "lake.webp", "aot.webp"] {
            let p = samples.join(name);
            if p.is_file() {
                paths.push(p);
            }
        }
        let anim = PathBuf::from("/tmp/opencode/t01-assets/petals-anim.webp");
        if anim.is_file() {
            paths.push(anim);
        }
        let anim_big = PathBuf::from("/tmp/opencode/t01-assets/air-anim-390x300.webp");
        if anim_big.is_file() {
            paths.push(anim_big);
        }
    }
    for path in paths {
        let Ok(bytes) = fs::read(&path) else {
            println!("  skip {:?}: not found", path);
            continue;
        };
        let rss0 = mem_rss_kb();
        let report = decode_asset(bytes);
        let rss1 = mem_rss_kb();
        println!(
            "  {:?}: file={} B decode={:.2} ms dims={:?} intrinsic={:?} decoded={} B animated={} rss_delta={:+} KiB",
            path.file_name().unwrap_or_default(),
            report.bytes,
            report.decode_ms,
            report.dimensions,
            report.intrinsic,
            report.decoded_bytes,
            report.animated,
            rss1 as i64 - rss0 as i64
        );
        println!(
            "    animated={} keep_alive_pixels=true",
            report.image.is_animated()
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Animated image playback + global pause probe
// ---------------------------------------------------------------------------------------------

struct AnimState {
    pixels: Pixels,
    _image: Option<Image>,
    paused: bool,
}

impl Default for AnimState {
    fn default() -> Self {
        Self {
            pixels: Pixels::new(),
            _image: None,
            paused: false,
        }
    }
}

fn anim_view(s: &AnimState, _cx: &mut Cx<AnimState>) -> El {
    rune::el()
        .key("anim-root")
        .size(WINDOW.0, WINDOW.1)
        .fill(rune::color::hex("#fffdf8").unwrap())
        .child(
            rune::el()
                .key("anim-image")
                .absolute(20.0, 20.0)
                .size(120.0, 120.0)
                .pixels(&s.pixels),
        )
}

fn anim_poll(s: &mut AnimState, _t: f64, tx: &mut Tx) -> bool {
    tx.set_animated_images_paused(s.paused);
    false
}

fn anim(path: Option<&str>) {
    println!("\n== Animated image playback ==");
    let path = PathBuf::from(path.unwrap_or("/tmp/opencode/t01-assets/petals-anim.webp"));
    let Ok(bytes) = fs::read(&path) else {
        println!("  skip {:?}: not found", path);
        return;
    };
    let report = decode_asset(bytes);
    println!(
        "  {:?}: file={} B decode={:.2} ms animated={} dims={:?} decoded={} B",
        path.file_name().unwrap_or_default(),
        report.bytes,
        report.decode_ms,
        report.animated,
        report.dimensions,
        report.decoded_bytes
    );
    if !report.animated {
        println!("  [INFO] asset is not animated; skipping playback probe");
        return;
    }
    let mut spec = AppSpec::new("anim-probe", WINDOW, AnimState::default, anim_view);
    spec.poll = Some(anim_poll);
    let state = AnimState {
        pixels: report.pixels.clone(),
        _image: Some(report.image),
        paused: false,
    };
    let mut rt = App::new(spec)
        .with_state(state)
        .headless_runtime(WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    println!(
        "  t=0.0 pinned: animating={} next_wake={:?}",
        rt.animating(),
        rt.next_wake()
    );
    advance(&mut rt, 0.2);
    println!(
        "  t=0.2 unpaused: animating={} next_wake={:?}",
        rt.animating(),
        rt.next_wake()
    );
    rt.update(|s: &mut AnimState, _tx: &mut Tx| s.paused = true);
    rt.frame(0.0);
    let paused_animating = rt.animating();
    let paused_wake = rt.next_wake();
    println!("  paused: animating={paused_animating} next_wake={paused_wake:?}");
    advance(&mut rt, 0.2);
    println!(
        "  paused +0.2s: animating={} next_wake={:?}",
        rt.animating(),
        rt.next_wake()
    );
    rt.update(|s: &mut AnimState, _tx: &mut Tx| s.paused = false);
    rt.frame(0.0);
    println!(
        "  resumed: animating={} next_wake={:?}",
        rt.animating(),
        rt.next_wake()
    );
}
