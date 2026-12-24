# Rune setup + headless testing on this host (aarch64 Linux, Debian 13 proot)

Rune source snapshot: `/mnt/sdcard/Download/rune-src` (anomalyco/rune `dev` @ `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`, no `.git`).
Verified by compiling and running probes on 2026-12-24. Everything marked **[verified]** was actually run here; **[unverified]** is from source/docs only.

## 0. TL;DR — the recipe that works here

1. **Toolchain:** host default `stable` is rustc/cargo **1.98.1**, which **cannot parse Rune's workspace manifest** (see §5). Rune's `rust-toolchain.toml` pins **1.99.1**. Install it once: `rustup toolchain install 1.99.1 --profile minimal` (took a few minutes), or use the already-installed `nightly` (rustc 1.100.0-nightly) via `RUSTUP_TOOLCHAIN=nightly`. Create the app's own `rust-toolchain.toml` with `channel = "1.99.1"` so plain `cargo` picks it.
2. **Target dir must NOT be on `/mnt/sdcard`** — that bind mount is `noexec`; build scripts fail with `Permission denied (os error 13)`. Always:
   `export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target` (tmpfs, exec allowed).
   Source files can live on `/mnt/sdcard` fine.
3. **Cargo.toml** depends on `rune` alone (default features):
   ```toml
   [dependencies]
   rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
   ```
4. **Fetch:** either direct GitHub (~3 min / ~300 MB full history, worked), or gh-proxy via `[net] git-fetch-with-cli = true` + git `insteadOf` rewrite (§1.3). crates.io works directly.
5. **Build (dev/debug profile):** `cargo build` → ~1.5–2 min cold here, binary ~176 MB. Debug builds automatically include the headless CLI (`--snap`, `--tree`, `--script`, ...) because default features include `devtools`/`headless` and `debug_assertions` is on. **Release builds need `rune` feature `tooling`** for those flags.
6. **Headless run (no DISPLAY, no GPU driver needed) [verified]:**
   ```sh
   BIN=target/debug/<app>
   $BIN --list-scenes
   $BIN --snap out.png --scene on [--at 0.4] [--size 320x200 --scale 1]
   $BIN --tree tree.json [--scene on] [--at 0.4]
   $BIN --script script.json --frames 48 --every 12 --strip strip.png [--out frames_dir]
   ```
   and `cargo test` for programmatic headless tests (`Runtime::new`, `App::headless_runtime`).

---

## 1. Downstream Cargo.toml, pinning, mirrors, `rune new`

### 1.1 Exact Cargo.toml (verified to build with 1.99.1, see §5)
`/mnt/sdcard/Download/rune-probe/git-hello/Cargo.toml` (copy: `rune-setup-demo/Cargo.toml.git-pin`):
```toml
[package]
name = "git-hello"
version = "0.1.0"
edition = "2024"

[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }

[profile.dev]
debug = 0          # optional: much faster/leaner; not required
incremental = false
```
- **Only `rune` is needed.** `rune-headless` (crates/rune-headless) is *not* the headless renderer — it is "design-system-agnostic headless behavioural primitives" (ARIA widgets) and depends on `rune`. Do not add it for headless runs.
- **No `[patch.crates-io]` entries at this rev** — root `Cargo.toml` at fe9b5cf has no `[patch]` table. (`rune new` only emits `[patch.crates-io]` if Rune's root manifest has one; `rune-cli/src/pins.rs::required_patches_from_manifest`.) After bumping rev, re-check with `rune check --pins-only` or `scripts/check_rune_pins.py`.
- `rune-kit` (components: buttons, text fields, markdown, etc.) is a separate crate `rune-kit` in the same repo; not probed here.
- Features on `rune` (crates/rune/Cargo.toml:9-155):
  - `default` includes `full-runtime`, `headless`, `devtools`, `json`, `png`, `cpu-boot` (software rasterizer/CPU fallback), `text-full`, `embedded-fonts`, `retained-paint`, `a11y-tree`, `accessibility`, ... (line 10).
  - `headless` (line 149) = `full-runtime` + frame snapshot recorder/stepper + static HTML; `devtools` (line 150) = `headless` + `json` + playground; `tooling` (line 151) = `devtools` + `headless` + CLI flags in **release** builds; `keys-overlay` (line 155) adds `--keys`/`--pointer` screencast overlay.
  - Debug builds include the headless CLI with default features; **release** builds only with `features = ["tooling"]` (examples/README.md:5, crates/rune/README.md:427-428).

### 1.2 Local-source variant (fast iteration, no git fetch)
`/mnt/sdcard/Download/rune-probe/hello/Cargo.toml`:
```toml
[dependencies]
rune = { path = "/mnt/sdcard/Download/rune-src/crates/rune", default-features = true }
```
Works because every Rune sub-crate is a path dep inside the snapshot; `rune-src` itself is a Cargo workspace. (I copied `rune-src/Cargo.lock` beside it to pin the same dependency versions.) Use this for quick probes/fixes when the snapshot is acceptable; use the git pin for the real project.

### 1.3 Network fetch, mirrors, offline (crates/rune/README.md:18-46)
- Recommended pattern: keep the canonical URL in `Cargo.toml`, set `[net] git-fetch-with-cli = true`, and rewrite in git:
  - permanent: `git config --global url."https://gh-proxy.com/https://github.com/".insteadOf "https://github.com/"`
  - or per-command env (verified rewrite: `git ls-remote --get-url` printed the gh-proxy URL):
    ```sh
    GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=url.https://gh-proxy.com/https://github.com/.insteadOf \
    GIT_CONFIG_VALUE_0=https://github.com/ \
    CARGO_NET_GIT_FETCH_WITH_CLI=true cargo fetch
    ```
  - `Cargo.lock` still records `source = "git+https://github.com/anomalyco/rune?rev=fe9b5cf...#fe9b5cf..."` (verified) — lockfile stays portable across machines/mirrors.
- Measured here with gh-proxy + `git-fetch-with-cli`: **183 s**, git db `~/.cargo/git/db/rune-*` 309 MB + checkout `~/.cargo/git/checkouts/rune-*` 342 MB (full history, not shallow). Direct GitHub: `git ls-remote` 8.9 s; direct `git fetch` ~0.7 MB/s (25 MB in 35 s) — both routes are slow; budget 3–6 min one-time. After it is cached, build with `--offline`.
- crates.io: index + downloads worked directly (`https://index.crates.io/config.json` 200 in 0.7 s); no mirror needed.
- Other README options: mirror URL in manifests (must rewrite *every* Rune dep and patch line together, lock records mirror URL); `cargo vendor` + commit `[source]` config; warm a stable `CARGO_HOME` then `--offline`/`--frozen`.
- `--offline` works once fetched: `cargo build --offline` (verified with 1.99.1).

### 1.4 `rune new` scaffold (don't need the CLI)
`cargo install rune-cli` is **not required**; hand-write the scaffold. Source of truth: `crates/rune-cli/src/new.rs` (`run()` lines 175-297; templates at 300-640).
`rune new my-app` (non-Android) writes:
```
my-app/
  .gitignore          "/target\n"
  Cargo.toml          [package] name/version="0.1.0"/edition="2024"
                      [features] hot = ["rune/hot"]
                      [dependencies] rune = { git = "https://github.com/anomalyco/rune", rev = "<pinned dev sha>" }
                      (optional [patch.crates-io] only if Rune root requires; none at fe9b5cf)
                      [profile.rune-hot] inherits="dev", debug=0, incremental=true
                      [profile.rune-hot.package.png] opt-level=3   (and .fdeflate)
  rune.toml           [dev] patch = ["src/view.rs", "src/ui/**/*.rs"], features = [], bin = "my-app"
  README.md           (rune dev / rune check / cargo test / cargo run -- --snap preview.png --scene on)
  src/main.rs         State { on: bool }, main() -> rune::run(AppSpec { scenes: &[("on", ...)], ..AppSpec::new(title,(360.0,220.0),State::default,view::view) })
                      + #[cfg(test)] mod tests { tapping_the_switch_springs_the_knob_across } (uses rune::{Env, Runtime})
  src/view.rs         pub fn view(s: &State, cx: &mut Cx<State>) -> El  (switch + knob, key "switch"/"knob", on_press)
  .git/               (git init unless --no-git; Cargo.lock generated unless --no-lockfile)
```
`rune new --android my-app` writes instead/additionally: `[lib] crate-type = ["cdylib","rlib"]`, `src/app.rs` (`start()` + test using `view::view`), `src/lib.rs` (`pub use app::{State,start}; rune::android_main!(app::start);`), `src/view.rs` (safe-area + keyboard padding via `cx.safe_area()`, `cx.keyboard_inset()`), `AndroidManifest.xml`.
CLI itself: `cargo install --git https://github.com/anomalyco/rune --rev <rev> rune-cli` or `--path crates/rune-cli` (unverified build). `rune dev` needs `dx` 0.7.10 otherwise falls back to watch/restart; `rune check`, `rune doctor`, `rune android build|run`, `rune bundle`.

---

## 2. Running headlessly

### 2.1 CLI flags on the app binary (the intended agent workflow) [verified]
Any app built with `rune::run`, `App::run`, or `rune::run_windows` gets them in debug builds. Defined in `crates/rune-host/src/app/flags.rs`; implemented under `crates/rune-devtools/src/tooling/headless/`.

| Flag | Meaning |
| --- | --- |
| `--list-scenes` (`--json`) | print `AppSpec::scenes` names and exit |
| `--scene NAME` | start from a scene (mutation of initial state) |
| `--snap OUT.png` | render offscreen (no window) to PNG at `--at` seconds |
| `--at SECONDS` / `--at mark:NAME[+-S]` | virtual capture time |
| `--settle` | settle layout callbacks before each captured frame |
| `--size WxH` | viewport in points |
| `--scale F` | device scale factor (default **2**, so 320x200 → 640x400 PNG unless `--scale 1`) |
| `--theme dark|light`, `--text-scale F` | system appearance / text scale |
| `--tree OUT.json` (`--tree-at T1,T2,...`) | element tree, layout/drawn rects, styles, a11y tree as JSON |
| `--script FILE.json` | replay timestamped input events headlessly on a virtual clock |
| `--frames N` | number of frames to capture or trace |
| `--out DIR`, `--every K`, `--strip OUT.png`, `--cols N` | dump frame PNGs / sample every K-th / tile into contact sheet |
| `--trace OUT.jsonl` | per-frame rects/opacity motion trace |
| `--html OUT.html` | static HTML/CSS export |
| `--video OUT.mp4`, `--trace`, `--keys`, `--pointer` | recording/overlays (some need extra features; not probed) |

Verified invocations and outputs (binary from probe, `DISPLAY` unset):
```sh
$BIN --list-scenes                          # -> "on"
$BIN --snap hello.png                       # 2.57 s wall; log: "gpu init 888.9 ms, first frame 47.18 ms, ... 12 instances"
                                            # hello.png = 640x400 RGBA (320x200 pts @ default scale 2)
$BIN --scene on --snap hello-on.png --size 320x200 --scale 1   # 320x200 PNG
$BIN --scene on --tree tree.json            # 3.3 KB JSON
$BIN --script tap.json --frames 48 --every 12 --strip strip.png  # strip.png = 2584x400 (4 frames), exit 0
```
`tree.json` top-level keys: `t, anim_t, viewport, scale, dark_system, reduced_motion, time_scale, animating, elements, warnings, title, accessibility`. Each `elements[]` entry has `path` (`"#0/switch/knob"`), `role`, `rect` (4 floats), `opacity`, `layerOpacity`, `scale`, `blur`, `backdropBlur`, `radius`, `focusable`, `focused`, `focusVisible`, `inert`, `loopPhase`, `fill` (`"#4392f7ff"`), plus optional `key`, `label`, `text`, `color`, `textStyle`, `textSize`, `baseline`, `inkBounds`; `accessibility` is a tree `{bounds, children, name, role}`. (Produced by `crates/rune-devtools/src/tooling/trace/tree.rs::tree_json`.)

### 2.2 Scripted input JSON (`--script`) 
Parser: `crates/rune-devtools/src/tooling/script.rs`; event reference: `crates/rune-host/src/app/headless_run.rs` (`enum ScriptEvent`, lines 140-330). File is a JSON array or `{"events":[...]}`. Fields: `"t"` seconds (virtual clock, default 0), `"type"` (default `"tap"`).
```json
[
  {"t": 0.05, "type": "tap", "key": "switch", "hold": 0.03},
  {"t": 0.10, "focus_key": "body-editor"},
  {"t": 0.25, "type": "type", "text": "hello", "every": 0.02},
  {"t": 0.50, "type": "key", "name": "s", "cmd": true},
  {"t": 0.60, "type": "key-up", "name": "s", "cmd": true}
]
```
- `tap` / `click`: target by `"key"` (element key, full path, or keyed suffix `"slider/knob"`) or coordinates; `hold` seconds optional. Other pointer types: `drag`, `wheel` (modifiers + phase), `scroll` (eased swipe), `pointer-motion` (`dx`,`dy`), `pointer-leave`, `resize` (`dw`,`dh`,`dur`).
- `type`: sends `Key::Text` events to **currently focused** element; `"key"` on a `type` step is ignored. Focus first with `tap` or `{"focus_key": "KEY"}` (optional `"ring": false`, `"wait_s"`).
- `key` / `key-up`: `"name"` plus modifier flags `cmd` (cross-platform primary: Ctrl on Linux), `ctrl` (physical Control only), `shift`, `alt`, `logo`. On Linux/Windows use `"cmd": true` for Ctrl+S-style app shortcuts.
- Modifier flags also on `wheel`. Other events: `paste`, `clipboard`, `ime`, `menu`, `popup_menu`, `file-dialog`, `close_request`, `quit_request`, `open_url`, `open_files`, `mark`, `window`, `focus`.
- No `"wait"` step needed: script time gaps on the virtual clock act as waits; capture frames via `--frames`/`--every`/`--out`/`--strip` or `--at`.

### 2.3 Programmatic headless runtime (`cargo test`) [verified]
Two constructors:
- `Runtime::new(state, view, (w, h), env)` — bare view runtime (what `examples/hello` test uses). `env = Env::new(system_dark: bool, scale: f32)` or `Env { system_dark, scale }` (`crates/rune-el/src/runtime/cx.rs:22-31`).
- `App::new(spec).headless_runtime((w, h), env)` — keeps `AppSpec` (`init`, `setup`, `poll`, `on_key`, scenes), `App` hooks (`on_ready` skipped unless `headless_runtime_with_on_ready`), shared-window specs, playground. Source: `crates/rune-host/src/app/headless.rs:6-64`.

`AppSpec` fields (`crates/rune-host/src/app/spec.rs:9-56`): `title`, `size`, `init: fn() -> S`, `view: fn(&S, &mut Cx<S>) -> El`, `scenes: &'static [(&'static str, fn(&mut S))]`, `fonts`, `families`, `setup`, `poll`, `on_key: Option<fn(&mut S, &KeyEvent, &mut Tx) -> bool>`, ... Construct with `AppSpec::new(title, (w,h), init, view)` + struct update `..`. **Pitfall:** `on_key` is an `AppSpec` field — there is no `App::on_key(...)` builder method (compile error E0599).

Runtime methods used in tests (all in `crates/rune-runtime/src/runtime/api/` + `input/api.rs`):
| Method | Notes |
| --- | --- |
| `rt.frame(dt: f64) -> bool` | advance virtual clock, run handlers, re-run view on state change, layout/motion; returns animating. First frame `rt.frame(0.0)`. Wait N frames = loop `rt.frame(1.0/60.0)`. |
| `rt.state` | public field `S` |
| `rt.update(|s: &mut S, tx: &mut Tx| ...)` | mutate state outside handlers; next `frame` commits |
| `rt.find(key) -> Option<(f32,f32)>` | click point of element by key / path / suffix |
| `rt.click(key)` / `rt.try_click(key) -> Result<(), ClickError>` | settle + frame + pointer move/down/up + frame at element centre |
| `rt.click_by_role(role, name)`, `rt.find_by_role(role,name) -> Result<ElementInfo, RoleQueryError>`, `rt.find_all_by_role`, `rt.focus_by_role` | by WAI-ARIA role + accessible name |
| `rt.pointer_move(x,y)`, `rt.pointer_down(x,y)`, `rt.pointer_up(x,y)`, `rt.pointer_leave()`, `rt.secondary_down/up(x,y)`, `rt.wheel(x,y,dy)`, `rt.wheel_xy(x,y,dx,dy)`, `rt.touch(id, phase, x, y, time)` | raw pointer/scroll input (no frame run implicitly) |
| `rt.key(KeyEvent { key: Key::Text("a".into()), mods: Mods::default() })`, `rt.key_up(ev) -> bool`, `rt.paste(text)`, `rt.ime(ev)`, `rt.finish_composition()` | key/text input. `KeyEvent::from(Key::Enter)` etc.; `rune::{Key, Mods, KeyEvent}` |
| `rt.set_viewport((w, h), scale)` | resize; call followed by `rt.frame(dt)` |
| `rt.set_system_dark(bool)`, `rt.set_scale(f32)`, etc. | env changes (`api/settings.rs`) |
| `rt.elements() -> Vec<ElementInfo>` | live elements: `key`, `path`, `role`, `label`, `text`, `rect: [f32;4]`, `target`, `opacity`, `focusable`, `focused`, ... (`crates/rune-el/src/runtime/elements.rs:24`) |
| `rt.presented(key) -> Option<([f32;4], f32)>` | presented rect + opacity (animated values) |
| `rt.accessibility_json() -> rune_json::Value` | a11y tree JSON (`api/a11y.rs:137`) |
| `rt.frame_snapshot(dt) -> SnapshotFrame` | semantic pre-raster snapshot without GPU instances/atlases (`api/frame.rs:63`); `rt.step_headless(dt) -> bool` |
| `rt.window_focus(bool)`, `rt.request_close()`, `rt.request_quit()`, `rt.quitter()/quitted()` | window lifecycle tests |

Minimal in-test harness (from `examples/hello/src/main.rs` tests; verified here via probe):
```rust
use rune::{Env, Runtime};
let env = Env { system_dark: true, scale: 2.0 };
let mut rt = Runtime::new(State::default(), view, (320.0, 200.0), env);
rt.frame(0.0);
let (x, y) = rt.find("switch").unwrap();
rt.pointer_down(x, y);
rt.pointer_up(x, y);
for _ in 0..6 { rt.frame(1.0 / 60.0); }
assert!(rt.state.on);
```
Fuller verified example exercising `App::headless_runtime`, `click`, `on_key`, `elements`, `presented`, `accessibility_json`, `set_viewport`, `click_by_role`, `find_by_role`: **`rune-setup-demo/headless_api.rs`** (copied into probe as `tests/headless_api.rs`; passes in 0.05 s). Run: `cargo test --test headless_api`.

For headless output PNG programmatically: not needed — run the built binary with `--snap` (verified). For in-process pixels, `App::frame_sink(...)` / `App::on_captured_frame(|frame: &CapturedFrame| ...)` gives `CapturedFrame { width, height, scale, index, time_s, rgba: Vec<u8> }` (straight sRGB RGBA8; `crates/rune-host/src/app/frame_sink.rs:8-23, 407, 426`; tests in `crates/rune/src/tooling/frame_sink_tests.rs`) — **[unverified]** in a downstream app.

### 2.4 Display / GPU requirement
None for headless. **[verified]** with `DISPLAY` unset: `--snap`, `--tree`, `--script/--strip`, and `cargo test` all pass. Headless runs "use the real renderer and layout engine on a deterministic virtual clock with no display server" (crates/rune/README.md:430); opaque windows fall back to `CpuPainter` when no Vulkan driver (README:79-80). The probe binary links only `libc`, `libm`, `libgcc_s` (X11/Wayland are `dlopen`'d at runtime, not linked; `ldd` output).

### 2.5 How the repo's own tests/examples run
From repo root (needs toolchain 1.99.1 per `rust-toolchain.toml`; **set `CARGO_TARGET_DIR=/tmp/...`** or target lands on noexec `/mnt/sdcard` and build-script binaries fail):
```sh
cargo run -p hello -- --snap target/hello.png --scene on      # examples/README.md:11
cargo test -p hello                                            # unit test in examples/hello/src/main.rs
cargo test-fast   # alias: test -p rune -p rune-headless -p rune-mermaid -p rune-kit-core -p rune-kit --features rune-kit/markdown,rune-kit/mermaid (.cargo/config.toml:22)
```
`rune-headless`'s own tests use `app.headless_runtime((320,200), Env{..})` + `rt.pointer_down/up`, `rt.secondary_down/up`, `rt.update(...)`, `rt.frame(0.0)` (`crates/rune-headless/src/text_field_tests.rs:611+`). `examples/react-port/tests/port.rs` shows Testing-Library style: `app.headless_runtime_with_on_ready(SIZE, Env::new(true,1.0))`, `rt.accessibility_json()`, typing via `rt.key(KeyEvent::from(Key::Text(ch.to_string())))` + `rt.frame(DT)`, `rt.verify_memos(MemoVerifyMode::STRICT)`, polling with `std::thread::sleep` for real background work.

---

## 3. Minimal hello-world app and commands

`examples/hello/src/main.rs` (complete, 56 lines; copy in `rune-setup-demo/hello-main.rs`), plus `Cargo.toml` from rune workspace (`edition.workspace = true`, `rune = { workspace = true, default-features = true }`; standalone equivalent in §1.1):
```rust
#![forbid(unsafe_code)]
use rune::tok::{self, motion, type_};
use rune::{AppSpec, Cx, El, col, el, text};

#[derive(Default)]
struct State { on: bool }

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let label = text(if s.on { "Lights on" } else { "Lights off" }).font(type_::TITLE).color(t.text);
    let knob = el().key("knob").size(18.0, 18.0).radius(9.0).fill(t.knob)
        .absolute(if s.on { 18.0 } else { 2.0 }, 2.0);
    let switch = el().key("switch").role("switch").label("Lights").checked(s.on).focusable(true)
        .size(38.0, 22.0).radius(11.0)
        .fill(if s.on { tok::accent(0, true) } else { t.control_off })
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.on = !s.on)
        .child(knob);
    col().w_full().h_full().center().gap(16.0).fill(t.bg).child(label).child(switch)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[("on", |s| s.on = true)],
        ..AppSpec::new("Hello", (320.0, 200.0), State::default, view)
    });
}
```
- Run windowed: `cargo run` (needs a display; not tried here).
- Run headless: `cargo run -- --snap out.png --scene on` or directly `$CARGO_TARGET_DIR/debug/<bin> --snap out.png --scene on` (works with no DISPLAY). In the probe (`package.name = "hello-probe"`), `--snap hello.png` wrote 640x400 RGBA in 2.57 s.
- Headless test: `cargo test` (the `#[cfg(test)] mod tests` above); CLI is not `rune test` — it's plain `cargo test` plus app binary flags. `rune` CLI has no headless-test subcommand (only `new`, `dev`, `check`, `pins`, `doctor`, `android`, `bundle`, external `rune-<name>`).

---

## 4. Platform / toolchain prerequisites (aarch64 Linux)

- **Rust toolchain:** `rust-toolchain.toml` in Rune root: `channel = "1.99.1"`, components clippy+rustfmt, target wasm32-unknown-unknown. Host default `stable` = **1.98.1** → fails on Rune's manifest (Cargo ≥1.99 needed for workspace `default-features` override; see §5). `rustup toolchain install 1.99.1 --profile minimal` succeeded here (several minutes; 1.99.1 also has cargo `1.99.1 (5f94df478)`); `nightly` = rustc 1.100.0-nightly (a69a63265) is preinstalled and works too. Running `cargo` inside `rune-src` triggers rustup auto-install of 1.99.1 (slow, ~5 min).
- **noexec `/mnt/sdcard`:** `CARGO_TARGET_DIR` (and any build-script output dirs) must be on an exec mount, e.g. `/tmp/opencode/...` (tmpfs). Symptom otherwise: `could not execute process '.../build_script_build' ... Permission denied (os error 13)`.
- **System libraries:** headless needs nothing beyond glibc. For real windows/Linux keyboard tests: `libxkbcommon.so.0` and `libwayland-client.so.0` (both present at `/lib/aarch64-linux-gnu/`; loaded via `dlopen`, no `-dev` headers needed); X11 use also wants `libxkbcommon-x11-0` + `mesa-vulkan-drivers` (Debian/Ubuntu names; README:63-82). `libvulkan_lvp.so` etc. present. musl targets need `RUSTFLAGS="-C target-feature=-crt-static"` for windowed builds (README:75-77).
- **macOS/Windows notes** irrelevant here (Metal shaders precompiled etc.).
- **Resources:** 8 cores, ~14–15 GB RAM (4.5 GB available was enough with 5 cargo jobs; 8 might be tight). Disk: target dir ~3–5 GB; git db+checkout ~650 MB; crates in `~/.cargo/registry`.
- **Env vars used:** `CARGO_TARGET_DIR=/tmp/...`, `RUSTUP_TOOLCHAIN=1.99.1|nightly`, `CARGO_BUILD_JOBS=5`, `CARGO_INCREMENTAL=0`, `CARGO_TERM_PROGRESS_WHEN=never`, `CARGO_NET_GIT_FETCH_WITH_CLI=true` (+ `GIT_CONFIG_*` for rewrite). Repo `.cargo/config.toml` sets `RUNE_PAINT_KEEP_STRICT=1` only for the Rune workspace's own runs ("Cargo does not apply this file to downstream apps").
- **Network:** crates.io OK direct; GitHub OK direct and via `https://gh-proxy.com/` prefix (git `insteadOf`). gh-proxy may 429 on git through cargo libgit2 — hence `git-fetch-with-cli = true`. Fetch is ~650 MB / ~3 min; use `--offline` afterward.

---

## 5. Probe log (what was actually built/run)

Probe root `/mnt/sdcard/Download/rune-probe/` (logs in `logs/`), outputs `/tmp/opencode/rune-probe-out/`. `rune-src` and `amarkdown` were not modified.

| # | Setup | Result |
| --- | --- | --- |
| 1 | `hello` path dep to rune-src, toolchain stable **1.98.1**, target on `/mnt/sdcard/.../target` | **FAIL (3 s)**: `failed to parse manifest at .../crates/rune/Cargo.toml: error inheriting 'rune-codecs' from workspace root manifest's 'workspace.dependencies.rune-codecs': 'default-features = false' cannot override workspace's 'default-features'` |
| 2 | same, `RUSTUP_TOOLCHAIN=nightly`, target `/mnt/sdcard/.../target-nightly` | **FAIL**: `failed to run custom build command for 'libc v0.2.191' ... could not execute process '.../build_script_build' (never executed): Permission denied (os error 13)` (noexec) |
| 3 | same, nightly, `CARGO_TARGET_DIR=/tmp/opencode/rune-probe-target`, `debug=0`, `incremental=false`, 5 jobs | **OK in 96 s (1m36s)**, 57 crates compiled, 9 warnings, binary 175.9 MB. `cargo test` → 1 passed (0.08 s). `cargo test --test headless_api` → 1 passed (0.05 s). |
| 4 | headless CLI on probe binary, `DISPLAY` empty | **OK**: `--list-scenes`→`on`; `--snap hello.png` 2.57 s → 640x400; `--scene on --size 320x200 --scale 1` → 320x200; `--tree tree.json` → 3.3 KB; `--script tap.json --frames 48 --every 12 --strip strip.png` → 2584x400 |
| 5 | `git-hello` with git rev pin + `.cargo/config.toml [net] git-fetch-with-cli=true` + `GIT_CONFIG_COUNT` gh-proxy rewrite, `cargo fetch` | **OK in 183 s**; 309 MB git db + 342 MB checkout; `Cargo.lock` source = canonical `git+https://github.com/anomalyco/rune?rev=fe9b5cf...#fe9b5cf...` (fresh lock, not rune-src's). |
| 6 | `git-hello` with stable **1.98.1** | **FAIL**: `no matching package named 'rune' found` (searched git repo) — same manifest incompatibility as #1. |
| 7 | `git-hello` with **1.99.1** (installed via rustup, `--profile minimal`), target `/tmp/opencode/rune-probe-target-199`, `--offline` | **OK in 80 s (1m19s)**, binary 176.1 MB. `--list-scenes`→`on`; `--scene on --snap` → 320x200 PNG; `--tree` → 3.2 KB; `cargo test --offline` → 12 s compile + 1 passed (0.09 s). Canonical end-to-end path confirmed. |

Notes: probe `hello` reused `rune-src/Cargo.lock` (same dependency versions as snapshot); `git-hello` resolved a fresh lock from crates.io and worked. `cargo build --offline` works once git+crates are cached. First headless snap prints a one-line `rune:` perf summary to stderr (harmless; e.g. `rune: 1 frames at 60 fps, gpu init 888.9 ms, ...`).

### 1.99.1 verification (verified)
- `rustup toolchain install 1.99.1-aarch64-unknown-linux-gnu --profile minimal` completed (slow download; do it once, e.g. in background).
- With `RUSTUP_TOOLCHAIN=1.99.1` (or an app-level `rust-toolchain.toml` with `channel = "1.99.1"`), the **git-pinned** probe built offline in **1m19s** (`Finished 'dev' profile ... in 1m 19s`, `EXIT=0`) and ran headlessly: `--list-scenes` → `on`, `--scene on --snap git-hello.png --size 320x200 --scale 1` → 320x200 RGBA PNG, `--tree git-tree.json` → 3.2 KB, `cargo test --offline` → `test tests::a_tap_flips_the_switch_and_the_knob_springs_across ... ok` (0.09 s).
- `stable` (1.98.1) remains installed as rustup default; do **not** invoke plain `cargo` in the app without pinning the toolchain. (Running plain `cargo` inside `/mnt/sdcard/Download/rune-src` triggers rustup to auto-install 1.99.1 from its `rust-toolchain.toml`, which is slow the first time.)

