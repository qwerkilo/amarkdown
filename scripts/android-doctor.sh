#!/usr/bin/env bash
# Read-only readiness report for building, signing and installing AMarkdown on Android.
# Installs nothing. See docs/android-build.md for the full runbook.
set -u

ok=0
warn=0
fail=0
pass() { printf '  [ OK ] %s\n' "$*"; ok=$((ok + 1)); }
warnp() { printf '  [WARN] %s\n' "$*"; warn=$((warn + 1)); }
failp() { printf '  [FAIL] %s\n' "$*"; fail=$((fail + 1)); }
section() { printf '\n== %s ==\n' "$*"; }

section "Host and toolchain"
printf '  host: %s (%s)\n' "$(uname -m)" "$(uname -sr)"
if command -v cargo >/dev/null 2>&1; then
  pass "cargo $(cargo --version 2>/dev/null | awk '{print $2}') (repo pins Rust 1.99.1 via rust-toolchain.toml)"
else
  failp "cargo not found (Rust 1.99.1 required)"
fi
if command -v rustup >/dev/null 2>&1; then
  installed="$(rustup target list --installed 2>/dev/null || true)"
  if grep -qx "aarch64-linux-android" <<<"$installed"; then
    pass "rust target aarch64-linux-android installed"
  else
    failp "rust target aarch64-linux-android missing (rustup target add aarch64-linux-android)"
  fi
  if grep -qx "armv7-linux-androideabi" <<<"$installed"; then
    pass "rust target armv7-linux-androideabi installed (optional)"
  else
    warnp "rust target armv7-linux-androideabi missing (optional; needed only for 32-bit ARM builds)"
  fi
else
  failp "rustup not found; cannot verify Android Rust targets"
fi

section "Android SDK / build-tools"
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$sdk" || ! -d "$sdk" ]]; then
  for candidate in /root/Android/Sdk /opt/android-sdk /opt/android; do
    if [[ -d "$candidate" ]]; then sdk="$candidate"; break; fi
  done
fi
if [[ -z "$sdk" || ! -d "$sdk" ]]; then
  failp "Android SDK not found (set ANDROID_HOME)"
else
  pass "SDK at $sdk"
  if ls "$sdk"/platforms/android-*/android.jar >/dev/null 2>&1; then
    latest_platform="$(ls -d "$sdk"/platforms/android-* 2>/dev/null | sort -V | tail -1)"
    pass "platform $(basename "$latest_platform") (targetSdk 35 needs platform 35 or --compile-sdk 34)"
  else
    failp "no platforms/android-*/android.jar under $sdk"
  fi
  if [[ -d "$sdk/build-tools" ]]; then
    bt="$(ls -1 "$sdk/build-tools" 2>/dev/null | sort -V | tail -1)"
    zipalign="$sdk/build-tools/$bt/zipalign"
    if [[ -x "$zipalign" ]] && "$zipalign" -h 2>&1 | grep -q -- '-P'; then
      pass "build-tools $bt zipalign supports -P (needed by Rune's 16 KiB page alignment)"
    else
      failp "build-tools ${bt:-missing} zipalign lacks -P 16 support; install build-tools 35.0.0+"
    fi
    if [[ -x "$sdk/build-tools/$bt/aapt2" ]]; then
      pass "aapt2 present in build-tools $bt"
    else
      failp "aapt2 missing in build-tools ${bt:-missing}"
    fi
  else
    failp "build-tools missing under $sdk"
  fi
fi

section "NDK / clang"
ndk="${ANDROID_NDK_HOME:-${ANDROID_NDK_LATEST_HOME:-}}"
if [[ -z "$ndk" && -n "${sdk:-}" && -d "$sdk/ndk" ]]; then
  ndk="$sdk/ndk/$(ls -1 "$sdk/ndk" 2>/dev/null | sort -V | tail -1)"
fi
if [[ -z "$ndk" || ! -d "$ndk" ]]; then
  failp "Android NDK not found (set ANDROID_NDK_HOME)"
else
  pass "NDK at $ndk"
  for prebuilt in "$ndk"/toolchains/llvm/prebuilt/*; do
    [[ -d "$prebuilt" ]] || continue
    clang="$(ls "$prebuilt"/bin/aarch64-linux-android*-clang 2>/dev/null | head -1)"
    if [[ -z "$clang" ]]; then
      failp "no aarch64-linux-android*-clang in $(basename "$prebuilt")"
    elif [[ "$(basename "$prebuilt")" != *"$(uname -m)"* && "$(uname -m)" == "aarch64" ]]; then
      if timeout 8 "$clang" --version >/dev/null 2>&1; then
        warnp "NDK prebuilt is $(basename "$prebuilt") on $(uname -m) but clang executes (foreign emulation in use)"
      else
        failp "NDK prebuilt is $(basename "$prebuilt") on $(uname -m); clang cannot execute here (use a native NDK or wire box64/qemu)"
      fi
    elif timeout 8 "$clang" --version >/dev/null 2>&1; then
      pass "clang executes: $(basename "$clang") ($(basename "$prebuilt"))"
    else
      failp "clang found but failed to execute: $clang"
    fi
  done
fi

section "Kotlin / Rune CLI"
kotlin_found=0
if command -v kotlinc >/dev/null 2>&1; then
  pass "kotlinc on PATH ($(command -v kotlinc))"
  kotlin_found=1
elif [[ -n "${KOTLIN_HOME:-}" && -x "${KOTLIN_HOME}/bin/kotlinc" ]]; then
  pass "kotlinc at $KOTLIN_HOME/bin/kotlinc"
  kotlin_found=1
else
  for candidate in "${GRADLE_HOME:-}/lib" /opt/gradle-*/lib; do
    [[ -d "$candidate" ]] || continue
    if compgen -G "$candidate/kotlin-compiler-embeddable-*.jar" >/dev/null; then
      pass "Kotlin compiler via Gradle embedded jar in $candidate (used by scripts/kotlin-check.sh)"
      kotlin_found=1
      break
    fi
  done
fi
if [[ "$kotlin_found" -eq 0 ]]; then
  failp "no Kotlin compiler: install Kotlin 2.0.21 (KOTLIN_HOME) or provide GRADLE_HOME/lib/kotlin-compiler-embeddable-*.jar"
else
  pass "run 'bash scripts/kotlin-check.sh' to type-check the thin Kotlin shell against Rune host sources"
fi
if command -v rune >/dev/null 2>&1; then
  pass "rune CLI on PATH ($(command -v rune))"
else
  failp "rune CLI not found (needed for 'rune android build'; see docs/android-build.md)"
fi

section "Device (adb)"
if command -v adb >/dev/null 2>&1; then
  devices="$(adb devices 2>/dev/null | awk 'NR > 1 && $2 == "device" { print $1 }')"
  if [[ -n "$devices" ]]; then
    pass "adb device(s): $(tr '\n' ' ' <<<"$devices")"
  else
    failp "no adb device/emulator attached (on-device install and manual checks blocked)"
  fi
else
  failp "adb not found"
fi

section "APK signing (NP Manager)"
np_code="$(curl -s -m 3 -o /dev/null -w '%{http_code}' http://127.0.0.1:8787/mcp 2>/dev/null || true)"
if [[ "$np_code" == "200" ]]; then
  pass "NP Manager MCP reachable at http://127.0.0.1:8787/mcp — sign the built APK with NP tool np_sign_apk"
else
  failp "NP Manager MCP unreachable at http://127.0.0.1:8787/mcp — start NP Manager on the device; APK signing uses NP"
fi

printf '\nSummary: %d ok, %d warn, %d fail\n' "$ok" "$warn" "$fail"
if (( fail > 0 )); then
  echo "Android build/install is not ready here. See docs/android-build.md."
  exit 1
fi
echo "Android build prerequisites look ready."
