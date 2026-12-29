# Theme motion prototype gate (ticket 01) — findings

Status: **CONDITIONAL PASS for a lightweight native motion scope; NOT validated for a faithful
full 17-theme upstream motion port.** See [Verdict](#verdict) and [Fallback](#fallback-and-recommendation).

- Date: 2026-12-26
- Worktree/branch: `ticket/01-theme-motion-prototype` (base `2a9f66c`)
- Pinned Rune: `anomalyco/rune` `dev` @ `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`
- Prototype: `prototypes/theme-motion/` (standalone, disposable; not in the production workspace,
  not linked by `src/` or `tests/`, no production `Cargo.toml`/`Cargo.lock` changes)
- Upstream reference snapshot: `Autumn-one/autumnmark` tree
  `76af0a94217376766b7203167c82dee05d42dd09` (desktop package `0.32.16`, fetched read-only via
  `gh-proxy`) plus the local docs snapshot `/tmp/opencode/autumnmark-docs`. Upstream code/assets
  were read, not executed; no upstream assets are committed in this branch.

## Verdict

**Conditional pass (engine gate), with scope reduction required before production.**

What passed with concrete evidence:

- Rune's native renderer-driven motion (`LoopSpec::sequence` with `Beat` opacity/scale/translate/
  rotate/easing, plus `LoopSpec::rotation`/`opacity`) renders a representative featured-theme title
  decoration (SVG ornament + drifting petals + haze + orbiting moon) and optional document-edge
  particles, with zero app-side per-frame work. The prototype runs and produces distinct PNGs for
  Gentle/Full/Off/reduced/typing/background/large/source/settings scenes.
- Frame scheduling works through Rune's loop engine: a 30 fps `.fps(30)` scene reports
  `animating=true` with `next_wake=Some(33.333ms)`; headless `frame()` CPU cost is far below a
  16.7 ms budget on this host (release numbers below).
- All four protection switches work in the prototype and were exercised:
  - respect system reduced motion (`rt.set_system_reduced_motion(true)`): motion unmounts, static
    artwork remains, `animating=false`; turning the protection off restores motion even if the OS
    flag is set (`Cx::reduced_motion(false)` override).
  - pause while typing: a real `TextArea` key edit pauses motion via `El::time_scale(0.0)`;
    frozen subtree requests no frames (`animating=false`), pose stays fixed; the keyed wake
    (`Tx::wake_at_key`) resumes exactly after 1.5 s.
  - pause in background: `on_focus(false)` and `on_visibility(false)` freeze motion; restoring
    focus/visibility resumes it. `Tx::set_animated_images_paused` is wired for the animated-image
    path.
  - large-file gating: static at `>= 65,536` UTF-8 source bytes or `>= 30,000` characters, active
    at 65,535 bytes (21,845 CJK chars) and 29,999 ASCII chars; verified at boundaries.
- Asset path works for inline SVG and raster WebP/GIF/APNG decoding through `ImageCache`, including
  `is_animated()`/`AnimationControl`/global pause API for animated images. The 17-theme motion
  set needs almost no bitmap art (only one 6,501-byte SVG in the upstream index); procedurally
  native SVG/shape decoration keeps package growth tiny.

What did **not** pass / is not validated:

- A faithful port of upstream's 17-theme motion is **not** a plug-in: upstream implements motion
  with DOM + CSS keyframes (43 keyframes in the 17-theme stylesheets; animated masks, `clip-path`,
  `offset-path`/`offset-distance`, `filter`, `border-radius`, `background`, SVG
  `stroke-dashoffset`, container-query units), inline DOM/SVG shapes, canvas drawing
  (`getContext`) and click-replayed Web Animations. Rune's `LoopSpec`/`Sequence` covers only the
  core opacity/scale/translate/rotate/easing subset; the rest would need per-theme reimplementation
  (approximations), pre-rendered raster/animated assets (size/RAM cost), or WGSL element shaders
  (new, unverified on Android; headless runtime cannot execute them).
- No Android device, emulator, APK build or `rune` CLI is available on this host (see
  `docs/android-build.md`). On-device FPS, GPU compositing, battery/CPU, APK size, Android
  lifecycle delivery and Vulkan shader behaviour remain **UNVERIFIED**. All measurements below are
  host headless Rune measurements (aarch64 Linux, CPU fallback/no display) plus host binary size
  probes and source-level packaging facts.
- The gate can approve **Gentle/title-only (or lightweight procedural title + optional edge
  particles) native motion**; full pixel-faithful Full effects for all 17 themes are out of the
  validated envelope and should either stay as approximations or use the spec's fallback
  (static palette / lightweight title-only decoration) after confirmation.

## Upstream truth and licensing (preliminary)

- Docs snapshot (`/tmp/opencode/autumnmark-docs/THEMES.md`, package `0.32.16`) says **17 featured
  themes** support motion; the upstream `common/theme.ts` currently lists **40** `featuredThemes`.
  The first 17 entries are exactly the 17 themes without `themeCovers/art` entries and match the
  docs list: `pine-ink`, `begonia-letter`, `airmail`, `sakura-breeze`, `moonlit-sakura`,
  `planetary-atlas`, `konoha-dawn`, `konoha-scroll`, `violet-diary`, `night-orbit`,
  `grand-theatre`, `celestial-planet`, `spiral-galaxy`, `akatsuki-night`, `spiral-night`,
  `zodiac-cosmos`, `akatsuki-moon`. The remaining 23 are illustrated/anime cover themes
  (`themeCovers/art` = 215 files, ~28 MB) whose motion is largely canvas drawing over cover art;
  those are outside the 17-theme spec scope (and match the spec's no-per-theme-illustration
  boundary).
- `themeMotion/scene.ts` has cases for all 40 themes; all 17 core themes are procedural:
  `haze`/`sky`/`flecks`/`falls`/`satellite`/`point`/`rain`/`blooms` etc. create inline DOM/SVG
  shapes and CSS keyframe loops. Across all 7 theme-motion stylesheets (38,991 B) there are 66
  keyframes; the 17 core themes use `motion.css` (20,634 B, 33 keyframes) +
  `akatsuki-night.css` (3,955 B, 10 keyframes) = 24,589 B / 43 keyframes; the rest belong to later
  themes. `scene.ts` is 30,109 B for all 40 cases. Only one binary motion asset is referenced for
  the 17 themes: `assets/themes/akatsuki-night.svg` (6,501 B, 400×150 intrinsic).
  `themeMotion/` binaries (461,376 B of `kimimaro/*.webp`) belong to later themes.
- Upstream motion pauses via CSS `animation-play-state: paused` under
  `[data-motion-paused]`; typing uses capture-phase `beforeinput`/`input`/
  `compositionstart`/`compositionend` + `setTimeout(1500 ms)`; reduced motion uses
  `matchMedia('(prefers-reduced-motion: reduce)')`; background uses `document.hidden` / window
  focus. The prototype reproduces the same control semantics with Rune hooks/loops.
- **License check:** upstream repository `LICENSE` is MIT
  (`Copyright (c) 2017-present Luo Ran`, `2018-present MarkText Contributors`). The 17 core
  themes bundle no fonts and no audio; their only binary motion asset is the SVG above. Later
  illustrated themes carry OFL font license files (`assets/themes/{anime,fujihana,haku,hinata,jujutsu,kimimaro,xianni-mashanzheng}*`) and anime/franchise-inspired names/imagery (Naruto,
  Bleach, Inuyasha, Attack on Titan, etc.) that need IP/legal review and are outside the 17-theme
  scope. The repo README describes audio as original AI-generated and artwork/themes as original;
  keep the MIT notice/attribution if any upstream code or SVG is reused, and avoid shipping
  franchise assets without separate review.

## Rune APIs: what exists and its limits (source-verified at pinned rev)

Motion / scheduling:

- `LoopSpec` in `crates/rune-motion/src/looping.rs:53-101` constructs renderer-owned periodic or
  sequence tracks: `sequence`, `opacity`, `scale`, `rotation`, `slide`, `conic_angle`, `dash_phase`
  (plus `shadow` box-shadow sequence). `LoopKind` (`:6-35` in the same file) enumerates them.
  `.fps(f32)` (`:168`) paces a loop on its own timer (`<= 0`/non-finite returns to display rate);
  `.essential(bool)` (`:123`) bypasses reduced-motion holding; `.held(reduced_motion)` (`:138`)
  decides calm-pose holding; `.easing(...)` applies to slides.
- `Sequence`/`Beat` (`crates/rune-motion/src/sequence.rs:4-70`): keyframes with opacity, scale,
  translate (points), rotate (radians), per-beat easing; `.delay()` (`:72`), `.release()` (one-shot
  returns to base pose), `.repeating()` (`:115`), `.fps()` (`:122`). This maps CSS transform/opacity
  keyframes, but not CSS masks/paths/filters.
- `El::looping(spec)` (`crates/rune-el/src/el/motion.rs:630`), `El::cycle(Cycle)`
  (`crates/rune-el/src/el/visuals/motion.rs:498-500`). Runtime is "pure math and data structures the
  render thread drives once per frame ... no app work per frame" (`crates/rune-motion/src/lib.rs:1-8`).
- `El::time_scale(0.0)` (`crates/rune-el/src/el/visuals/motion.rs:372-391`) freezes all animations
  in that subtree, keeps their exact phase, and "a frozen subtree requests no frames"; it composes
  with the window `Cx::time_scale` (`crates/rune-el/src/runtime/cx.rs:621-624`). This is the
  prototype's pause mechanism (verified: `animating()==false`, pose frozen, only the typing wake
  remains scheduled).
- `Tx::wake_at_key` / `Tx::wake_after_key` (`crates/rune-el/src/el/tx/wake.rs:75-113`) arm a
  replaceable, cancellable timer wake that invokes `AppSpec.poll`; headless `Runtime::frame` runs
  `poll` at wakes inside a step (`Runtime::next_wake` doc; `crates/rune-runtime/src/runtime/api/frame.rs`).
- `Runtime::set_system_reduced_motion` (`crates/rune-runtime/src/runtime/api/settings.rs:420-426`)
  drives `Cx::system_reduced_motion()` and the effective `reduced_motion`; views can override per
  commit via `Cx::reduced_motion(bool)` (`crates/rune-el/src/runtime/cx.rs:619-624`).
- Lifecycle: `App::on_focus` and `App::on_visibility` (`crates/rune-host/src/app/hooks.rs:43-76`)
  fire on native focus/visibility transitions (headless tests drive via `Runtime::window_focus`
  and `Runtime::set_live_visible`; both were observed updating the prototype state).
- Image/animation transport: `El::pixels`/`pixels_fit`/`pixels_wrap`/`pixels_tile`/`pixels_tint`/
  `image_filter` (`crates/rune-el/src/el/visuals/image.rs:1-133`), `ImageCache::load`/`load_scaled`/
  `svg` (`crates/rune-image/src/cache/load.rs:77,253,389`), `Image::pixels()`/`controlled()`/
  `decoded_bytes()`/`is_animated()`/`wait()` (`crates/rune-image/src/image.rs:34-66,112-155,273`).
  Animated GIF/WebP/APNG frames and `AnimationControl` playback exist; `Tx::set_animated_images_paused`
  (`crates/rune-el/src/el/tx/appearance.rs:27-53`) pauses all animated images in the window
  without a view rebuild (per-frame advancement then schedules no image wakes).
- Custom WGSL element shader: `El::shader(ElementShader)` (`crates/rune-el/src/el/shader.rs:525`,
  docs `:291-305` and `:488-529`) can run a custom fragment shader over an element subtree, with
  `u_rune` uniforms (64 floats / 4 textures; `crates/rune-paint/src/shader_spec.rs:17-24`), up to
  4 `Pixels` textures, and opt-in runtime clock `u_rune.time` via `.clock(true)`/`.with_clock()`.
  However Rune explicitly falls back to drawing the subtree unshaded when shaders cannot run
  (CpuPainter, unavailable layer isolation, compile failure); headless runtime reports shader
  status as Pending unless a host sets it (`runtime/api/settings.rs:171-176,627`). This path was
  code-read only, not executed/validated on Android.
- Limits vs upstream CSS: no general CSS `clip-path`, `mask-image`, `filter` animation,
  `offset-path`/`offset-distance`, `border-radius` morphing, gradient/background movement, SVG
  `stroke-dashoffset`, canvas drawing, DOM layout, container-query units, or Web Animations replay
  in `LoopSpec`. `El::mask_linear`/`clip_rounded`/`pixels` are static styling. Complex upstream
  transforms (`scale + translate + rotate + counter-scale`) need nested elements instead of a single
  transform stack. Container units (`cqh`/`cqi`) must be computed from viewport in points by app
  code. Responsive breakpoints/viewport changes require rebuilding the view (Rune layouts rerun
  the view on state/window changes).

## Prototype and what was actually run

`prototypes/theme-motion/` is a standalone Cargo crate pinned to the same Rune git rev
(`rune` default features, `rune-kit` default-features=false for `TextArea` only). `src/lib.rs`
contains the view, policy, lifecycle/poll hooks and motion layer; `src/bin/bench.rs` is the
measurement harness; `assets/title-branch.svg` is a self-authored 1,228-byte test ornament (no
upstream asset committed).

Run in this session (all on host Linux aarch64, `/tmp/opencode/t01-theme-motion-target`):

```sh
cd prototypes/theme-motion
CARGO_TARGET_DIR=/tmp/opencode/t01-theme-motion-target CARGO_BUILD_JOBS=3 \
  cargo build --offline --bins
CARGO_TARGET_DIR=/tmp/opencode/t01-theme-motion-target cargo build --release --offline --bins
$CARGO_TARGET_DIR/release/bench policy
$CARGO_TARGET_DIR/release/bench runtime
$CARGO_TARGET_DIR/release/bench pacing
$CARGO_TARGET_DIR/release/bench assets
$CARGO_TARGET_DIR/release/theme-motion-prototype --scene full --at 0.9 \
  --snap /tmp/opencode/t01-snap-full-09.png --size 390x844 --scale 1
# ...same for gentle/off/reduced/reduced-unprotected/typing/background/large/source/settings
```

### Policy and runtime checks

- `bench policy`: **24/24 checks passed**. Covers default settings (`Gentle` + four protections),
  malformed/missing settings fallback, 64 KiB/30,000 char and UTF-8 byte boundaries,
  Gentle/Full/Off, reduced-motion respect/override, typing pause on/off, background focus/hidden
  pause on/off, large-file gate on/off, and preview vs SourceEditor/Settings surface gating.
- `bench runtime` (through `App::headless_runtime`, the same headless app seam as production):
  **35/35 checks passed** (see output below). Observed:
  - initial Gentle preview: 43 elements, `animating=true`, `next_wake=Some(33.333ms)`, 7 title
    petals; renderer-driven `presented("petal-0")` pose changed over 0.6 s; Full mounts 24 edge
    petals (71 elements).
  - typing through the real focused `TextArea` + `Key::Text` edit entered `typing_paused`:
    `animating=false`, `next_wake=Some(500ms)` at the 1.0 s mark (1.5 s deadline from edit), pose
    frozen for 1.0 s, resumed after 1.55 s, pose advanced again. A second edit before the new
    deadline re-paused and reset the timer: still paused 1.0 s after the last edit, resuming
    1.5 s after it.
  - `rt.window_focus(false)`: `on_focus(false)` fired, pose frozen, `animating=false`; focus
    restore resumed. `rt.set_live_visible(false)`: `on_visibility(false)` fired, motion frozen;
    visibility restore resumed.
  - `rt.set_system_reduced_motion(true)`: motion layer absent (`animating=false`); with
    `respect_reduced_motion=false` the motion layer remounted and ran. Off also unmounts; large
    file thresholds matched the policy matrix; Source/Settings surfaces had no motion layer and
    `animating=false`.
- Snapshot/tree checks (dev binary, `--size 390x844 --scale 1 --at 0.9`):
  - element counts: gentle 43, full 71, off/reduced/large 31, reduced-unprotected 71, typing/
    background 71 (frozen), source 15, settings 22.
  - `animating` in `--tree` JSON: true for gentle/full/reduced-unprotected; false for off/reduced/
    typing/background/large/source/settings.
  - pixel diffs at `--at 0.9` (PIL): off vs gentle changed 21,939 px, off vs full 48,244 px,
    gentle vs full 29,340 px; reduced vs off differed only in the 2,880 px status-line/
    selected-control text area (static artwork identical); reduced-unprotected vs full was
    byte-identical. Snapshots render the SVG title ornament and petals visibly.

### Frame pacing / CPU (release build, headless Rune)

Three 600-frame runs (`bench pacing`; 600 forced `rt.frame(1/60)` steps = 10 s virtual time;
release build `opt-level=3`; scene uses the same `build_motion_layer` as the preview):

| scene | elements | p50/frame | p95/frame | mean/frame | `animating` | `next_wake` |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| static (no motion layer) | 2 | 1.7–2.3 µs | 1.8–2.4 µs | 1.8–2.5 µs | false | None |
| gentle @30 fps (7 title petals + 2 haze + orbit) | 14 | 58.6–59.3 µs | 59.7–72.3 µs | 61.5–138.4 µs | true | 33.333 ms |
| full @30 fps (+24 edge petals, +4 edge haze) | 42 | 176.5–177.5 µs | 188–192 µs (run 1 outlier p95 1.8 ms) | 175–401 µs | true | 33.333 ms |
| full @60 fps | 42 | 175.9–176.7 µs | 187–237 µs | 175–205 µs | true | 16.667 ms |
| full + 120 edge petals @30 fps | 138 | 410–616 µs | 422–1034 µs | 403–721 µs | true | 33.333 ms |
| full @30 fps, frozen (`time_scale(0)`) | 42 | 79–114 µs | 80–131 µs | 80–136 µs | false | None |

(Ranges span the three runs; occasional first-run host-scheduling outliers of 0.9–8.3 ms are
reflected in the mean range, while p50/p95 were stable. Host process RSS before pacing 5,544 KiB,
23,492 KiB after 3×600 frames + scene allocation; these are per-process headless numbers, not
Android app memory.)

Interpretation: headless `Runtime::frame()` advances the virtual clock, layout, motion state and
view commits; it does not rasterize/GPU-present. Even at the pure-CPU level, full 38-node motion
costs ~0.18 ms/frame median on this aarch64 host (gentle ~0.06 ms; 138 nodes ~0.4–0.6 ms), far
under the 16.67 ms 60 Hz budget; a frozen/static scene requests no animation wakes (`animating=false`,
`next_wake=None`), so a real host would stop calling frames until the pending timer. Forced frames
through a frozen scene still pay layout/instance work (~0.08–0.11 ms) because the benchmark
keeps stepping 60 times per second. Android on-device FPS/GPU/battery remain **UNVERIFIED**.

### Asset decoding / memory (release build)

| asset (source) | file bytes | decode (release, one pass) | decoded dims / intrinsic | decoded RGBA bytes | animated |
| --- | ---: | ---: | --- | ---: | --- |
| `title-branch.svg` (self-authored fixture) | 1,228 | 1.04 ms | 520×128 (260×64 intrinsic, 2×) | 266,240 | no |
| `akatsuki-night.svg` (upstream, first 17) | 6,501 | 2.43 ms | 800×300 (400×150 intrinsic, 2×) | 960,000 | no |
| `themeMotion/kimimaro/divide.webp` (upstream, later theme) | 86,644 | 23.75 ms | 6804×70 | 2,381,400 | no |
| `kimimaro/lake.webp` (upstream, later theme) | 27,934 | 13.26 ms | 540×810 | 1,749,600 | no |
| `anime/attack-on-titan.webp` (upstream, later theme) | 441,568 | 84.45 ms | 2172×724 | 6,290,112 | no |
| generated animated WebP `petals-anim.webp` | 6,044 | 3.64 ms | 120×120, 12 frames | 864,000 | yes |
| generated animated WebP `air-anim-390x300.webp` | 29,434 | 32.60 ms | 390×300, 12 frames | 7,020,000 | yes |

(Decode times are cold per-asset `ImageCache::load` + `Image::wait` measurements on host; RSS
deltas from the first load include worker/cache startup (+2.3 MB RSS for the first SVG, +1.0 MB
next; WebP decoded bytes tracked `decoded_bytes()` exactly). The runtime check process RSS was
30,344 KiB with the prototype view/TextArea; pacing RSS above is separate.)

Notes:

- `ImageCache::load` rasterizes SVG with default 2× supersampling (title SVG 260×64 → 520×128;
  upstream `akatsuki-night.svg` 400×150 → 800×300), so decoded RGBA is ~4× the intrinsic pixel
  count before mips. `ImageCache::svg(bytes, size_pt, scale)`/`load_scaled` can dial raster size
  down for decorative headers; worker decode is off the UI thread in native hosts (the
  prototype calls `Image::wait()` at startup for deterministic headless measurement; production
  should let the async cache decode and draw nothing/static until ready).
- Ticket 08 production (`ThemeMotionAssets::pixels`) still decodes the pine-branch ornament
  synchronously on first use (UI thread `ImageCache::load_scaled(...).wait()`, then cached per
  ornament); host measurement is ~1 ms, while Android first-decode/first-frame timing remains
  **UNVERIFIED**. This is documented as a host-only measurement in audit §29 and tracked as a
  device checklist item in `docs/android-saf-manual-verification.md` §15; async worker decode
  with a static/empty fallback remains a future optimization if device timing shows jank.
- WebP decode latency/decoded memory for large art (e.g. 441,568 B → 6.29 MB RGBA, 84 ms)
  shows why full-scene bitmap motion clips need an explicit memory budget; the procedural
  17-theme path avoids most of this (only a 6.5 KB SVG, 960 KB RGBA at default 2× rasterization).
- Animated WebP test (generated, not committed): **decoded as 12 frames and registered image
  frame wakes in headless** — see below.

### Package size impact

- Measured model: `include_bytes!` in a tiny Rust 1.99.1 `-C opt-level=s -C strip=symbols` binary:
  1 MiB random asset added **+1,048,576 B** to the stripped binary; a 200 KiB asset added
  +196,608 B (page-aligned section effects); an unstripped 6,501 B asset probe added +6,632 B of
  `.text`. Rune apps embed assets through `include_bytes!` (no runtime Android asset loader found
  in Rune); the Android build packages `lib/<abi>/*.so` **STORED/uncompressed by default**
  (`crates/rune-cli/src/android/zip.rs:1-6,28-34,152`), with opt-in
  `--compress-native-libs` / `--compact` (`crates/rune-cli/src/android/cli.rs:25-27`).
- Therefore the expected APK impact of the 17-theme procedural motion bundle is roughly its raw
  code + 6.5 KB SVG (plus prototype-only code, not shipped) — a few KB to low tens of KB, not MBs.
  By contrast, pre-rendering motions as animated WebP/GIF would add asset bytes plus decoded
  frame memory (see table); upstream's 23 illustrated cover themes bring ~28 MB cover art and are
  out of scope. No APK was built here; actual APK delta remains **UNVERIFIED**.

### Animated image path

A small generated 120×120, 12-frame animated WebP (`/tmp/opencode/t01-assets/petals-anim.webp`,
6,044 B, not committed) was decoded and drawn in a headless `App` view with a poll hook calling
`Tx::set_animated_images_paused(s.paused)`. Observed output (`bench anim`):

```
file=6044 B decode=6.52 ms animated=true dims=[120,120] decoded=864000 B
t=0.0 pinned: animating=false next_wake=Some(80ms)
t=0.2 unpaused: animating=false next_wake=Some(40ms)
paused: animating=false next_wake=None
paused +0.2s: animating=false next_wake=None
resumed: animating=false next_wake=Some(40ms)
```

So Rune decodes multi-frame WebP and schedules image frame wakes (`next_wake` advances), and the
global pause API removes those wakes and restores them on resume. Caveat: headless
`Runtime::animating()` stayed `false` for the animated-image-only scene even while `next_wake`
was 80/40 ms; tests/telemetry must inspect waits/deadlines (or rendered pixels) rather than rely
on `animating()` for image playback. `Image::controlled(&AnimationControl)` (per-image play/
pause/seek/rate/loop, wall-clock based) exists per source but was not exercised; the larger
390×300 12-frame clip costs 7,020,000 decoded bytes (vs 29,434 B on disk), illustrating the
memory trade-off of the animated-image fallback. Android on-device animated-image behavior is
**UNVERIFIED**.

## Risks and open items

1. **Android verification gap**: no device/emulator/APK/`rune` CLI on this host; all on-device
   claims (GPU frame pacing, real Android lifecycle/focus/visibility events, SVG/WebP decode on
   device, battery, APK size, shader support) are UNVERIFIED. A device smoke test is required
   before claiming production perf.
2. **Fidelity / per-theme effort**: upstream motion is CSS/DOM/SVG/canvas; mapping 17 themes
   faithfully needs per-theme native choreography. `LoopSpec` lacks mask/clip/offset-path/SVG
   dash/background animations; container units need app-computed geometry; some effects need
   approximations or raster assets. Start with title decorations (Gentle) and a bounded palette
   of native primitives (`Sequence` transform/opacity, rotation/scale/opacity loops, rounded
   shapes, raster SVG ornaments); review screenshots per theme before promising Full parity.
3. **Scope ambiguity**: design/spec say 17 featured themes; upstream now lists 40 (23 additional
   illustrated/anime cover themes with 28 MB cover art). Freeze the 17-theme list and upstream
   asset revision; explicitly keep the other 23 out of scope unless re-approved.
4. **Large-file byte semantics**: the prototype defines "64 KiB" as UTF-8 Markdown source bytes
   (`.len()`) plus `.chars().count()` for 30,000 chars; this should be stated in production docs
   (filesystem file size could differ for images/data URLs or newline encodings). Cache byte/char
   counts on load/edit rather than recounting per frame.
5. **Pause mechanism side effects**: `El::time_scale(0.0)` freezes all animations inside the
   motion subtree (keep decoration in its own clipped/a11y-hidden layer so input caret/hover UI
   isn't frozen). Removing loops under reduced motion/Off/large file preserves static artwork;
   tests should assert `animating=false` and static screenshot equality. The prototype's surface
   enum whitelists `Preview` only; production must include the rendered reading surface too and
   keep source editor, settings, theme thumbnails, print/PDF/share exports static.
6. **Animated-image alternative**: globally pausing animated images is simple, but decoded frame
   memory and decode latency are much larger than procedural loops, and per-image controls use
   real-time `AnimationControl`; only consider for small sprite loops, with explicit memory caps.
7. **Shader path**: WGSL `ElementShader` with `u_rune.time` could approximate gradient/mask
   effects, but has no verified Android execution, falls back to unshaded on failure, and uses the
   display-rate runtime clock (no `.fps()` throttle like `LoopSpec`). Treat as a separate spike.
8. **Licensing/attribution**: MIT repo license covers code; first 17 themes carry no fonts/audio
   and one SVG, but anime/franchise-inspired names and later themes' art need review; include MIT
   notice if upstream snippets/SVG are reused and record attribution in the audit.
9. **Settings persistence**: prototype exercised in-memory settings + fallback parsing; production
   `SettingsStore` migration/defaults still need implementation/tests in the real app (not part of
   this disposable prototype).

## Fallback and recommendation

The spec's locked fallback is available if the conditional scope is not accepted:

1. **Recommended (conditional pass)**: approve **native Gentle title decorations** for the 17
   themes first (procedural loops + small SVG/inline shapes, ~no APK growth, 30 fps, all four
   protections verified), and optionally a bounded **Full** edge-particle layer using the same
   primitives; treat upstream CSS-mask/canvas effects as out of scope or approximations pending
   per-theme visual review and an Android device smoke test.
2. **Fallback (if scope owners require faithful upstream motion or device evidence fails)**: ship
   **static palettes only** (no theme motion) or **lightweight title-only decoration** for a
   subset, and re-confirm the scope in the spec/design before production implementation. Do not
   bring unvalidated animation into `src/`.

## Suggested shared-doc paragraph (for later design/audit integration)

> 主题动效原型（`prototypes/theme-motion/`，Rune `fe9b5cf`）在 headless 应用接缝上验证了
> Rune 原生动效可行：`LoopSpec::sequence`/`rotation`/`opacity` 可在无逐帧应用开销下驱动标题
> 装饰与边缘粒子，`El::time_scale(0)` 冻结子树且不请求帧；输入经 `TextArea` 变更 + keyed
> `Tx::wake_at_key` 在 1.5 秒后恢复；`on_focus`/`on_visibility`、reduced-motion 覆盖、≥64 KiB
> 或 ≥30,000 字符大文件禁用均在原型中通过（策略 24 项、运行时断言全部通过）；30 fps 场景
> `next_wake≈33.3ms`，宿主 headless 帧耗时远低于 16.7ms 预算（release 实测见报告），17 套上游
> 主题涉及的动效二进制素材仅 6.5KB SVG（其余 23 套带 28MB 封面美术的插画/动漫主题不在范围内），
> 但上游动效依赖 CSS mask/clip-path/offset-path/SVG dash/canvas，Rune 原生循环只覆盖
> opacity/scale/translate/rotate 子集。结论为**条件通过**：建议先交付 17 套主题的原生 Gentle
> 标题装饰（以及有界的 Full 边缘粒子），Full 完整还原或需逐主题重写/素材化；若确认要求完整
> 上游观感或 Android 真机验证不达标，则按规格退路退回静态色板或仅轻量标题装饰并重新确认。
> Android 设备 FPS/CPU/内存/APK 体积与 shader 路径仍为 UNVERIFIED（本机无设备/`rune` CLI/APK
> 工具链）；完整报告与复现命令见 `docs/research/theme-motion-prototype.md` 与
> `prototypes/theme-motion/README.md`。

**生产跟进（工单 08）**：生产运行时 `src/theme_motion.rs` 采用原型同款 `LoopSpec`/`Sequence`/
`El::time_scale`/keyed `Tx::wake_at_key` 与大文件/输入阈值（65,536 UTF-8 字节、30,000 Unicode 字符、
1.5 秒输入恢复、30 fps），并将原型自绘松枝 SVG 复制为 `assets/theme-motion/title-branch.svg`
（1,228 字节，SHA-256 `2113ead3fa96430a76ff8038c105028fc0817eb020c7c9c2d3f3fad26ed2a377`，
与 `prototypes/theme-motion/assets/title-branch.svg` 字节一致；**归属/许可**：AMarkdown 项目自创
装饰素材，与原型同源、无第三方署名或外部许可/网络依赖，随项目一并分发；仅内嵌进二进制
`include_bytes!`，不新增权限/依赖/资源格式；解码为 220 像素宽小位图缓存一次，静态 SVG 体积增量
1.2 KiB、APK 运行时无外部文件）。工单 08 仅接入 1 套 featured 主题（松风明月 `pine-ink`），其余
16 套与逐主题近似/未实现清单留给工单 09；完整实现/验收/静态降级见 `docs/amarkdown-audit.md` §29
与 `docs/android-saf-manual-verification.md` §15（真机性能/视觉仍 UNVERIFIED）。

**生产跟进（工单 09，2026-12-28 用户批准范围）**：用户批准补齐缺失的 15 套 featured 上游主题
（7 浅 + 8 深）并全部接入同一原生轻量动效，因此内置目录扩至 **52 preset = 50 上游（18 浅 + 32
深）+ 书房浅/深**，冻结的 17 套 featured 主题为：`pine-ink`（松风明月，工单 08 已有）、
`begonia-letter`（海棠花笺）、`airmail`（晴空航邮）、`sakura-breeze`（落樱春信）、`moonlit-sakura`
（月下樱笺）、`planetary-atlas`（行星图志）、`konoha-dawn`（木叶初晴）、`konoha-scroll`（木叶忍卷）、
`violet-diary`（暮紫日记，工单 04 已有、工单 09 接入动效）、`night-orbit`（星轨夜航）、
`grand-theatre`（鎏金剧场）、`celestial-planet`（赤曜行星）、`spiral-galaxy`（星河旋臂）、
`akatsuki-night`（晓夜鸦影）、`spiral-night`（旋臂之夜）、`zodiac-cosmos`（星辰十二宫）、
`akatsuki-moon`（晓月写轮）。其余 23 套带封面美术的插画/动漫主题不在范围。

- **素材与归属/许可**：`assets/theme-motion/` 共 17 个自绘 SVG（保留工单 08 `title-branch.svg`
  1,228 字节；工单 09 新增 16 个，共 28,688 字节；17 个合计 **29,916 字节 ≈ 29.2 KiB**），全部为
  AMarkdown 项目自创抽象几何（`<g>` 分组与静态形状 + fill/stroke/stroke-dasharray/transform 及常规
  几何属性；统一 `260×64` viewBox，无渐变/mask/文字/脚本/外链），随项目分发、无第三方署名/许可或网络依赖，经
  `include_bytes!` 内嵌并按需解码缓存。逐文件字节：`violet-diary.svg` 1,760；`begonia-letter.svg`
  1,730；`airmail.svg` 1,618；`sakura-breeze.svg` 2,275；`moonlit-sakura.svg` 2,142；
  `planetary-atlas.svg` 1,836；`konoha-dawn.svg` 2,031；`konoha-scroll.svg` 1,710；`night-orbit.svg`
  1,519；`grand-theatre.svg` 1,941；`celestial-planet.svg` 1,695；`spiral-galaxy.svg` 1,830；
  `night-cloud.svg` 1,638；`spiral-night.svg` 1,666；`zodiac-cosmos.svg` 1,702；`crescent-moon.svg`
  1,595。`night-cloud.svg`/`crescent-moon.svg` 是面向 `akatsuki-night`/`akatsuki-moon` 主题的原创造型
  （夜云+红月 / 新月+花瓣盘），**未复制**上游 `akatsuki-night.svg`（6,501 字节）或任何动漫符号。
  上游源码/主题 CSS/场景脚本仅作参考分析，未提交到仓库。
- **运行时与通用编排**：17 套主题共用 `src/theme_motion.rs` 的同一渲染器驱动轻量运行时（30 fps、
  `El::looping`/`Sequence`/rotation/opacity、`El::time_scale(0)` 冻结、主题 palette 派生颜色）：
  Gentle 始终绘制静态装饰 SVG + 2 雾斑 + 1 轨道旋转/光点 + 7 标题花瓣；Full 追加 24 个文档左右
  边缘粒子 + 4 边缘雾斑；Off/reduced-motion/大文件/非渲染表面保留静态装饰、不挂载循环；所有 17 套
  遵循同一三档强度、四保护开关、输入时立即冻结并在最后一次输入 1.5s 后恢复、后台/失焦冻结、64 KiB/30,000 字符
  大文件禁用与静态降级。每套主题的差异来自冻结的 17 套 ornament SVG 与主题色板；未声称逐主题
  还原上游 CSS 编排。
- **逐主题近似/未实现项（相对固定快照 `scene.ts`/`motion.css`/`akatsuki-night.css`）**：

| 主题 | 上游主要效果（参考） | 原生轻量实现 | 近似 / 未实现 |
|---|---|---|---|
| `pine-ink` | 标题雾斑、全屏 landscape 滑动层、flecks、边缘雾带 | 静态松枝 SVG + 共用 Gentle/Full 循环 | 未还原多层 landscape SVG 滑动、径向渐变 mist、flecks 具体形状/分布 |
| `begonia-letter` | blooms、butterflies、flecks、边缘雾 | 静态海棠+信笺 SVG + 共用循环 | 未还原花瓣 bloom 生长、蝴蝶拍翅/飞行轨迹、具体 flecks |
| `airmail` | 纸飞机 offset-path 飞行、dash SVG 航线、mask 渐隐、雾云 | 静态纸飞机/信封/条纹 SVG + 共用循环 | 未还原 offset-path/offset-anchor、`stroke-dashoffset`、maskImage、独立航线 |
| `sakura-breeze` | 落花瓣、角落 blooms、雾斑 | 静态樱枝+花瓣 SVG + 共用花瓣循环 | 未还原 blooms、花瓣翻转/随机旋转层级（仅共用错峰花瓣） |
| `moonlit-sakura` | 月光 haze/breathe、金色 flecks、落花瓣、雾斑 | 静态月+樱枝 SVG + 共用循环 | 未还原呼吸光晕/径向渐变、金色粒点、花瓣具体轨迹 |
| `planetary-atlas` | satellite 轨道、dial arc 旋转、网格 mask、星点 | 静态行星/星环 SVG + 轨道旋转循环 | 未还原虚线 dial 反转、径向网格 mask、按半径轨道缩放 |
| `konoha-dawn` | 山坡 landscape 滑动、晨光 haze、落叶 | 静态朝阳/叶片 SVG + 共用循环 | 未还原 landscape 层滑动、落叶叶形/翻转 |
| `konoha-scroll` | 上飘落叶、雾斑、arc dial | 静态卷轴/叶印 SVG + 共用循环 | 未还原上飘叶片路径/翻转、弧形 dial |
| `violet-diary` | 新月、卫星、涟漪环、星点、模糊光球 (filter blur) | 静态紫瓣+丝带 SVG + 轨道/光点 + 共用循环 | 未还原涟漪 ripple 环、月亮形变、`filter: blur()` 光球 |
| `night-orbit` | satellite 轨道、倾斜光束、双 arc、星点闪烁 | 静态星轨 SVG + 轨道旋转/光点 | 未还原 skew/倾斜光束、多 arc 刻度、星点 glimmer |
| `grand-theatre` | conic-gradient 聚光灯光束 + mask、金色拱形、flecks、星点 | 静态剧场拱帘/面具 SVG + 共用循环 | 未还原 conic-gradient/maskImage、双侧光束摆动、金色座席弧线 |
| `celestial-planet` | 巨大 rim arc、暖色 haze、余烬 flecks、星点 | 静态带环行星+耀斑 SVG + 共用循环 | 未还原巨型 rim 旋转、径向渐变辉光、余烬粒点轨迹 |
| `spiral-galaxy` | 星云 haze、星点、流星 shooting | 静态旋臂+星点 SVG + 共用循环 | 未还原流星拖尾 shoot、星点 twinkle |
| `akatsuki-night` | 上游 `akatsuki-night.svg` 人物剪影 + 路径形变 (`d: path()`)、乌鸦 offset-path/拍翅、landscape、羽毛、余烬 | 原创夜云+红月静态 SVG + 共用循环 | 完全未使用/未复制上游 SVG；未还原 path morph、offset-path 飞行、拍翅、landscape、羽毛/余烬 |
| `spiral-night` | 星带 ribbon mask 滑动、星点、流星 | 静态旋臂+星芒 SVG（含星形多边形造型）+ 共用循环 | 未还原 mask-image 径向星带、双 band 滑动、流星 |
| `zodiac-cosmos` | 星座折线 dash 动画、双 dial arc 旋转、雾斑、星点 | 静态黄道轮盘+星座 SVG + 共用循环 | 未还原 polyline `stroke-dashoffset` 轨迹、旋转刻度弧、星点 twinkle |
| `akatsuki-moon` | 红色雾斑、倾斜 mist 条带、星点、flecks | 静态新月+花瓣盘 SVG + 共用循环 | 未还原倾斜 mist 条带、径向渐变红晕、flecks/星点闪烁 |

- **未实现效果范围**：Rune `LoopSpec` 仅覆盖 opacity/scale/translate/rotate/easing；上游 CSS mask /
  clip-path / offset-path / offset-distance / SVG dash（`stroke-dashoffset`）/ `filter: blur` /
  渐变与 conic-gradient / 背景位移动画 / DOM 布局 / canvas 绘制 / Web Animations 重放均未还原。
  快照/无头测试在 `--at 0` 虚拟时钟下只验证静态装饰与起始相位布局；Android 真机 FPS/视觉/首次
  SVG 同步解码/生命周期仍为 **UNVERIFIED**（`docs/android-saf-manual-verification.md` §16，
  审计 `docs/amarkdown-audit.md` §30）。
