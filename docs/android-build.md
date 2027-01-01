# Android build, signing, and device runbook

This is the host-side checklist for producing an installable AMarkdown APK. It is split from
the on-device behavioural checklist in [`android-saf-manual-verification.md`](android-saf-manual-verification.md).

## Current status (2026-12-30 host)

- **Local debug APK build works via `bash scripts/build-apk-debug.sh`.** The script builds the
  Rust `cdylib` for `aarch64-linux-android` using the **release profile by default**
  (`opt-level = 3`, fat LTO, `codegen-units = 1`, `strip = "symbols"`) so the APK is much smaller
  and large-document rendering is not slowed by unoptimized debug frames (retrying box64 linker
  crashes and probing the NDK toolchain), compiles the Kotlin shell plus pinned Rune Android host
  sources, packages `classes.dex` **with Kotlin stdlib**, builds/aligns the APK (16 KiB `.so`
  ZIP/ELF alignment, 4-byte `resources.arsc`), signs through NP Manager `np_sign_apk`, and
  verifies the result. Pass `--profile dev` to reproduce the earlier debug-profile cdylib.
- `bash scripts/kotlin-check.sh` still type-checks the Kotlin shell alone against
  `android-34/android.jar` and the pinned Rune host sources (7 app + 23 Rune host sources →
  145 classes with the current Rune `0fd8df2`; `ExternalFileBridge.kt` is included).
- `bash scripts/check.sh --fast` skips all heavy `headless_theme*.rs` suites (including the
  ~5-minute 208-PNG golden snapshot test) for the inner loop and prints per-suite/stage timings;
  run full `bash scripts/check.sh` before merge/CI.
- Device install and every checklist item in `android-saf-manual-verification.md` remain
  **UNVERIFIED** formally (the device was installed manually by the user; no `adb` device is
  attached on this host).

Historical blockers that led to the script (still relevant to `rune android build` fixes):
`rune` CLI is not installed/runnable offline on this host; standalone `kotlinc` is absent so
the script uses Gradle's embedded compiler; build-tools 34.0.0's `zipalign` lacks `-P 16` and
`aapt2`/box64 emits a harmless `nftw` symbol message; NDK 27's `linux-x86_64` clang runs under
box64 and intermittently crashes while linking large cdylibs (the script retries). Run
`bash scripts/android-doctor.sh` for the current PASS/WARN/FAIL report (read-only).

## Prerequisites

1. **Rust** 1.99.1 (pinned by `rust-toolchain.toml`) with the `aarch64-linux-android` target.
2. **Android SDK** with a platform (`android-34` works with `--compile-sdk 34`; targetSdk 35
   needs platform 35), build-tools providing `aapt2`, `d8` and (for verification) `apksigner`.
3. **Android NDK** (local `/root/Android/Sdk/ndk/*` detected automatically; override with
   `ANDROID_NDK_HOME`). On an aarch64 host with an x86_64 NDK prebuilt, `box64` must be on PATH
   (the script creates temporary clang/ar wrappers automatically).
4. **JDK 17+ / `java`** and **Python 3** for the build script and ZIP/dex/ELF verification.
5. **Kotlin compiler** 2.0.21: preferred Gradle embedded
   `kotlin-compiler-embeddable-2.0.21.jar` + `kotlin-stdlib-2.0.21.jar` (detected from
   `GRADLE_HOME/lib` or `/opt/gradle-*/lib`), or `kotlinc` with a `kotlin-stdlib` beside it.
   The pinned Rune Android host Kotlin sources come from the cargo git checkout
   (`RUNE_ANDROID_JAVA` overrides).
6. **NP Manager** running on the device with its MCP endpoint
   `http://127.0.0.1:8787/mcp` answering (`np_sign_apk`).
7. Optional: a connected device (`adb devices`) for install and manual verification.

For the upstream `rune android build` path you additionally need Rune CLI at the pinned rev
(`cargo install --git https://github.com/anomalyco/rune --rev 0fd8df2c22868b647138cae634ff9f9911ac6344 rune-cli`)
and build-tools ≥ 35.0.0 for `zipalign -P 16`.

## Local verification

```sh
bash scripts/check.sh              # full: fmt + clippy + offline tests + Android check + Kotlin check
bash scripts/check.sh --fast       # inner loop: skips headless_theme*.rs suites (incl. 208-PNG goldens)
bash scripts/kotlin-check.sh       # Kotlin shell only (kotlinc or Gradle embedded compiler)
bash scripts/clean-targets.sh      # inspect stale /tmp/opencode/amarkdown-target-* dirs
bash scripts/clean-targets.sh --yes # remove non-active targets and prune vanished worktrees
```

`check.sh` runs `cargo check --target aarch64-linux-android --offline` and calls
`kotlin-check.sh` unless `SKIP_KOTLIN_CHECK=1`. Missing prerequisites print explicit `[skip]`
lines; set `STRICT=1` / `ANDROID_CHECK_STRICT=1` / `KOTLIN_CHECK_STRICT=1` to fail instead.
`--fast` still runs every other test, clippy, Android and Kotlin check and prints suite/stage
timings; it is only for local iteration and is never a substitute for the full check before merge or CI.

## Build, sign and verify a debug APK (local host path)

```sh
bash scripts/build-apk-debug.sh
# signed output: /sdcard/Download/amarkdown-debug.apk  (also /mnt/sdcard/Download/...)
bash scripts/build-apk-debug.sh --no-sign --output /tmp/opencode/amarkdown-debug-unsigned.apk
bash scripts/build-apk-debug.sh --profile dev --keep-build --version-name 0.1.1+debug-manual
bash scripts/build-apk-debug.sh --clean-target   # remove the target dir after the final build
bash scripts/release.sh --version 0.1.2          # bump refs, build/sign/verify, copy release asset
bash scripts/release.sh --publish --notes-file release-notes.md  # also push main/tag and create release
```

The script prints each stage, the target-dir state and total elapsed time, and fails loudly on
packaging mistakes that previously crashed the device at startup. Reuse the same `--target-dir`
(default `/tmp/opencode/amarkdown-target-apk`) across consecutive rebuilds in one fix cycle so
unchanged release/LTO crates are reused; a fresh target can take several minutes. After the
build the script reports whether the target was retained or cleaned; pass `--clean-target` to
remove the target automatically after the final APK (or use `--keep-target`, the default, to
reuse it for the next rebuild):

- Rust `cdylib` build with `--release` by default (`opt-level = 3`, fat LTO, stripped symbols),
  `-Wl,-z,max-page-size=0x4000` (16 KiB ELF LOAD alignment) and up to 8 retries for the box64
  clang `free(): invalid next size` link crash.
- Kotlin compile + D8 **with `kotlin-stdlib`**, then a DEX check requiring
  `Ldev/amarkdown/MainActivity;` and `Lkotlin/jvm/internal/Intrinsics;` (the first APK crashed
  because stdlib was omitted).
- ZIP builder: stored `resources.arsc` (4 KiB aligned), stored `.png` (4-byte aligned), stored
  `lib/arm64-v8a/libamarkdown.so` (16 KiB aligned); sign via NP MCP `np_sign_apk`; retry pad
  sizes until NP's re-layout keeps `.so` at a 16 KiB-aligned offset.
- Final gate: `zipfile.testzip`, ELF `PT_LOAD` alignment ≥ `0x4000`, stored-entry alignment,
  `apksigner verify --verbose --print-certs` (V2/V3) and SHA-256/size printout. Default
  `versionName` is `0.1.1+<short git sha>`; `--version-code` defaults to 2. Scratch files live
  under `/tmp/opencode/apkbuild-debug` unless `--keep-build`; the Android target dir defaults to
  `/tmp/opencode/amarkdown-target-apk` (`APK_CARGO_TARGET_DIR` overrides).
- `--no-sign` builds and verifies the unsigned APK locally (must be under `/sdcard` only when
  signing). Signing requires the NP MCP endpoint to be reachable; if unreachable, start NP
  Manager first (the script exits with that message).

### Upstream `rune android build` outline

The project follows Rune's Android conventions (`rune.toml` `[android]` block,
`AndroidManifest.xml`, `android/src/dev/amarkdown/`). On a host with a working Rune CLI and
native NDK/Kotlin toolchain:

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-android
rune android build --release --abi arm64-v8a -o /tmp/opencode/amarkdown-apk
```

See Rune's `ANDROID.md` and `crates/rune-cli/README.md` for all flags.

## Signing: use NP Manager (decided 2026-12-24)

**APK signing is done with NP Manager, not a repo keystore or ad-hoc `apksigner` invocation.**
`scripts/build-apk-debug.sh` automates the MCP flow; the manual steps are:

1. Open NP Manager on the device and make sure the MCP endpoint is up:
   `curl -s -m 3 -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8787/mcp` → `200`.
2. In an agent session with the `np` MCP tools available, call
   `np_sign_apk({ "apk_path": "<path NP can read>", "outputPath": "<target>", "overwrite": true })`.
   Input/output paths must be under `/sdcard` for NP to read/write.
3. The script verifies `apksigner verify --verbose --print-certs` (V2/V3) and records the
   final SHA-256/size. If NP is unreachable (`ECONNREFUSED`), start NP Manager first.

## Device logs and real-device feedback

- Export device logs into the gitignored `logs/` directory (e.g.
  `logs/30_12-20-19-07_021.log`). For a real-device behaviour report, inspect the newest
  exported log first: `bash scripts/android-log-summary.sh` (or pass a path). It prints the
  device header and bounded app/crash/input lines.
- Direct device reads via NP tools (`np_device_crash_report`, `np_device_logcat`) require
  **explicit user confirmation** for each call (`confirm=true`); explain what will be read and
  wait for the user before calling them. `np_device_status` is read-only and needs no confirm.
- Include the `versionName` (now `0.1.1+<short sha>`) and APK SHA-256 when reporting a result
  so the exact build is identifiable.

## After install

Walk through [`android-saf-manual-verification.md`](android-saf-manual-verification.md) on the
device (SAF first-run grant/persistence/revocation, list/read/write, editor/autosave flush,
soft keyboard/IME, back gesture, dark `uiMode`, gallery picker, clipboard paste image,
non-truncating SAF write, theme entries on gate/library/preview/edit). Each item is currently
UNVERIFIED until checked on hardware.
