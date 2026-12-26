# Android build, signing, and device runbook

This is the host-side checklist for producing an installable AMarkdown APK. It is split from
the on-device behavioural checklist in [`android-saf-manual-verification.md`](android-saf-manual-verification.md).

## Current status (2026-12-24 host)

What ran successfully here:

- `cargo check --target aarch64-linux-android --offline` (Rust Android target type-check).
- Kotlin shell type-check with `bash scripts/kotlin-check.sh`: compiles `MainActivity.kt`,
  `SafBridge.kt`, `ImageBridge.kt`, `SettingsBridge.kt`, `ShareBridge.kt`, `Wire.kt` plus the
  pinned Rune Android host Kotlin sources via Gradle's embedded
  `kotlin-compiler-embeddable-2.0.21.jar` against `android-34/android.jar` (prefers `kotlinc`
  when installed; skips loudly when prerequisites are absent unless `KOTLIN_CHECK_STRICT=1`).

What did **not** run here (so APK build/install and every on-device flow remain UNVERIFIED):

- No `adb` device or emulator attached.
- `rune` CLI not installed; an offline build of `rune-cli` from the source snapshot failed on
  an uncached workspace dependency (`psychoscript`) and a missing wasm target.
- Standalone `kotlinc` / `KOTLIN_HOME` not installed, so `scripts/android-doctor.sh` reports the
  Gradle embedded compiler path instead; `rune android build` still expects a Kotlin compiler on
  its own PATH.
- Installed build-tools `34.0.0` `zipalign` lacks `-P 16` (Rune requires build-tools 35.0.0+).
- NDK 27 prebuilt is `linux-x86_64` on an `aarch64` host and its clang cannot execute under
  box64 here; Rust Android linking therefore failed even though `cargo check` passed.

Run `bash scripts/android-doctor.sh` to get the current PASS/WARN/FAIL report for this machine.
It is read-only and installs nothing.

## Prerequisites

1. **Rust** 1.99.1 (pinned by `rust-toolchain.toml`) with Android targets:
   `aarch64-linux-android` (and `armv7-linux-androideabi` only if building 32-bit ARM).
2. **Rune CLI** at the pinned rev — `cargo install --git https://github.com/anomalyco/rune --rev fe9b5cfd5409a32d66958d3ecad4645197ae2c75 rune-cli`
   (see Rune's `crates/rune-cli/README.md`; `rune android build` drives cargo → NDK clang →
   `aapt2` → `kotlinc` → `d8` → `zipalign -P 16 4` → signing).
3. **Android SDK** with a platform (`android-34` works with `--compile-sdk 34`; targetSdk 35
   needs platform 35), plus **build-tools ≥ 35.0.0** (for `zipalign -P 16`; 34.0.0 fails).
4. **Android NDK** whose clang can execute on this host (native `linux-aarch64` prebuilt, or
   usable foreign emulation), and **JDK 17+**.
5. **Kotlin compiler** 2.0.21: `kotlinc` via `KOTLIN_HOME` (e.g. `kotlin-compiler-2.0.21.zip`)
   for `rune android build`, or Gradle's embedded
   `kotlin-compiler-embeddable-2.0.21.jar` for the local `scripts/kotlin-check.sh` type-check
   (it needs the Android platform `android.jar` and the pinned Rune Android host Kotlin sources
   under the cargo git checkout; override with `RUNE_ANDROID_JAVA` if needed).
6. **A connected device** (`adb devices` lists it) for install and the manual checklist.
7. **NP Manager** running on the device for signing — its MCP endpoint
   `http://127.0.0.1:8787/mcp` must answer (see below).

## Local verification

```sh
bash scripts/check.sh              # fmt + clippy + offline tests + Android target check + Kotlin shell type-check
bash scripts/kotlin-check.sh       # Kotlin shell only (kotlinc or Gradle embedded compiler)
bash scripts/clean-targets.sh      # inspect stale /tmp/opencode/amarkdown-target-* dirs
bash scripts/clean-targets.sh --yes # remove non-active targets and prune vanished worktrees
```

`check.sh` runs `cargo check --target aarch64-linux-android --offline` (fixed by
`rustup target add aarch64-linux-android --toolchain 1.99.1`) and calls `kotlin-check.sh` at the end
unless `SKIP_KOTLIN_CHECK=1`. A missing Android target or Kotlin/Android toolchain prints an explicit
`[skip]` line; set `STRICT=1` / `ANDROID_CHECK_STRICT=1` (or `KOTLIN_CHECK_STRICT=1`) to fail instead.
Stale per-worktree cargo targets can grow to tens of GB: `clean-targets.sh` reports them read-only by
default, honors `CARGO_TARGET_DIR` as the active target to keep with `--yes`, and `--all` removes
every `amarkdown-target-*` directory including the active one. Restore any registered worktree
still on disk with `git worktree remove <path>`.

## Build (outline)

The project follows Rune's Android conventions (`rune.toml` `[android]` block,
`AndroidManifest.xml`, `android/src/dev/amarkdown/`). From the repo root on a ready host:

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-android
rune android build --release --abi arm64-v8a -o /tmp/opencode/amarkdown-apk
```

`rune android build` compiles the Rust cdylib/UI, Kotlin shell sources and resources, runs
`zipalign` and produces APK(s) in the output directory. See Rune's `ANDROID.md` and
`crates/rune-cli/README.md` for all flags (`--compile-sdk`, `--minify`, `--compact`, ABIs,
`build --abi` vs `run`). Exact flag availability is tied to the pinned Rune rev.

## Signing: use NP Manager (decided 2026-12-24)

**APK signing is done with NP Manager, not a repo keystore or ad-hoc `apksigner` invocation.**
Rune's build output is handed to the NP MCP tool `np_sign_apk`, which validates the APK,
signs it with the configured NP key and verifies the result (V1/V2/V3 signatures, sha256).

1. Open NP Manager on the device and make sure the MCP endpoint is up:
   `curl -s -m 3 -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8787/mcp` → `200`.
2. In an agent session with the `np` MCP tools available, call:

   ```
   np_sign_apk({ "apk_path": "<path to built apk on a path NP can read>" })
   ```

   Optional parameters: `outputPath` (exact target, lowercased `.apk`), `outputName` (file
   name only, published into NP's MCP output directory), `overwrite: true` (otherwise an
   existing output returns `OUTPUT_EXISTS`). Do not pass `outputName` and `outputPath` together.
   With no output option the signed file is written beside the input as `<inputBase>_sign.apk`.
   The tool returns input/output paths, size, sha256, duration and the signature summary.
3. Install the signed output: `adb install -r <name>_sign.apk` (or replace via NP/adb as
   appropriate).
4. Record the returned sha256 in the verification note for that build.

If `np` MCP is unreachable (`ECONNREFUSED`), start NP Manager first; this is expected when the
app is not running. The NP signing flow has not been exercised end-to-end here because no APK
could be built on this host — treat it as **UNVERIFIED** until a built APK is signed and
installed on a device.

## After install

Walk through [`android-saf-manual-verification.md`](android-saf-manual-verification.md) on the
device (SAF first-run grant/persistence/revocation, list/read/write, editor/autosave flush,
soft keyboard/IME, back gesture, dark `uiMode`, gallery picker, clipboard paste image,
non-truncating SAF write). Each item is currently unchecked.
