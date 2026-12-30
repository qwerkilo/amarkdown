#!/usr/bin/env bash
# Type-check the thin Android Kotlin shell against the pinned Rune Android host sources.
# Uses kotlinc when available, otherwise Gradle's embedded Kotlin compiler jar.
# Missing prerequisites are reported explicitly and skipped (exit 0) unless KOTLIN_CHECK_STRICT=1.
set -euo pipefail

cd "$(dirname "$0")/.."

skip() {
  printf '[skip] kotlin-check: %s\n' "$*"
  if [[ "${KOTLIN_CHECK_STRICT:-0}" == "1" ]]; then
    exit 1
  fi
  exit 0
}

java_bin="${JAVA_HOME:+$JAVA_HOME/bin/}java"
command -v "$java_bin" >/dev/null 2>&1 || skip "java not found (set JAVA_HOME or PATH)"

# 1. Locate the Kotlin compiler: PATH/KOTLIN_HOME kotlinc, else Gradle embedded compiler.
compiler_kind=""
kotlinc_bin=""
gradle_lib=""
if command -v kotlinc >/dev/null 2>&1; then
  compiler_kind="kotlinc"
  kotlinc_bin="$(command -v kotlinc)"
elif [[ -n "${KOTLIN_HOME:-}" && -x "$KOTLIN_HOME/bin/kotlinc" ]]; then
  compiler_kind="kotlinc"
  kotlinc_bin="$KOTLIN_HOME/bin/kotlinc"
else
  for candidate in "${GRADLE_HOME:-}/lib" /opt/gradle-*/lib; do
    [[ -d "$candidate" ]] || continue
    if compgen -G "$candidate/kotlin-compiler-embeddable-*.jar" >/dev/null; then
      gradle_lib="$candidate"
      break
    fi
  done
  [[ -n "$gradle_lib" ]] || skip "kotlinc not found and no Gradle kotlin-compiler-embeddable-*.jar (set KOTLIN_HOME or GRADLE_HOME)"
  compiler_kind="gradle-embedded"
fi

# 2. Locate an Android platform jar.
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$sdk" || ! -d "$sdk" ]]; then
  for candidate in /root/Android/Sdk /opt/android-sdk /opt/android; do
    if [[ -d "$candidate" ]]; then sdk="$candidate"; break; fi
  done
fi
android_jar=""
if [[ -n "$sdk" && -d "$sdk/platforms" ]]; then
  latest_platform="$(ls -d "$sdk"/platforms/android-* 2>/dev/null | sort -V | tail -1 || true)"
  if [[ -n "$latest_platform" && -f "$latest_platform/android.jar" ]]; then
    android_jar="$latest_platform/android.jar"
  fi
fi
[[ -n "$android_jar" ]] || skip "Android platform android.jar not found (set ANDROID_HOME; see docs/android-build.md)"

# 3. Locate the pinned Rune Android host Kotlin sources in the cargo git checkout.
rune_java=""
if [[ -n "${RUNE_ANDROID_JAVA:-}" && -d "$RUNE_ANDROID_JAVA" ]]; then
  rune_java="$RUNE_ANDROID_JAVA"
else
  cargo_home="${CARGO_HOME:-$HOME/.cargo}"
  rune_rev="$(sed -n 's/^rune = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml | head -1 || true)"
  rune_rev_short="${rune_rev:0:7}"
  if [[ -d "$cargo_home/git/checkouts" ]]; then
    if [[ -n "$rune_rev_short" ]]; then
      rune_java="$(find "$cargo_home/git/checkouts" -maxdepth 10 -type d -path "*/${rune_rev_short}*/crates/rune/android/src/main/java" 2>/dev/null | head -1 || true)"
    fi
    if [[ -z "$rune_java" ]]; then
      rune_java="$(find "$cargo_home/git/checkouts" -maxdepth 10 -type d -path '*/crates/rune/android/src/main/java' 2>/dev/null | head -1 || true)"
    fi
  fi
fi
[[ -n "$rune_java" ]] || skip "Rune Android host Kotlin sources not found under cargo git checkouts (set RUNE_ANDROID_JAVA)"

mapfile -t app_sources < <(find android/src/dev/amarkdown -name '*.kt' -type f | sort)
mapfile -t rune_sources < <(find "$rune_java" -name '*.kt' -type f | sort)
[[ ${#app_sources[@]} -gt 0 ]] || skip "no app Kotlin sources under android/src/dev/amarkdown"

out_dir="$(mktemp -d "${TMPDIR:-/tmp}/amarkdown-kotlin-check.XXXXXX")"
trap 'rm -rf "$out_dir"' EXIT

printf '[kotlin] compiler=%s\n' "$compiler_kind"
printf '[kotlin] android=%s\n' "$android_jar"
printf '[kotlin] rune_host=%s\n' "$rune_java"

if [[ "$compiler_kind" == "kotlinc" ]]; then
  "$kotlinc_bin" -nowarn -cp "$android_jar" -d "$out_dir" \
    "${app_sources[@]}" "${rune_sources[@]}"
else
  stdlib="$(ls "$gradle_lib"/kotlin-stdlib-*.jar 2>/dev/null | head -1 || true)"
  [[ -n "$stdlib" ]] || skip "kotlin-stdlib jar not found beside Gradle embedded compiler"
  "$java_bin" -cp "$gradle_lib/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler \
    -nowarn -no-stdlib -no-reflect -cp "$android_jar:$stdlib" -d "$out_dir" \
    "${app_sources[@]}" "${rune_sources[@]}"
fi

classes="$(find "$out_dir" -name '*.class' -type f | wc -l | tr -d ' ')"
printf '[kotlin] OK: %d app sources + %d Rune host sources -> %s classes\n' \
  "${#app_sources[@]}" "${#rune_sources[@]}" "$classes"
