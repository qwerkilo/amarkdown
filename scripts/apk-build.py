#!/usr/bin/env python3
"""Build, package, NP-sign and verify a debug AMarkdown APK on this host.

The host has no runnable `rune android build`; this script reproduces the manual local
pipeline that works here and fails loudly on the mistakes that caused device crashes:
missing Kotlin stdlib in classes.dex, uncompressed/aligned .so or resources.arsc errors, and
box64 linker crashes (retried).

All output is English so scripts/zh_cn_strings_audit.rs stays clean.
"""
from __future__ import annotations

import argparse
import glob
import hashlib
import json
import os
import platform
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
import zlib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
NP_URL = "http://127.0.0.1:8787/mcp"
P16K = 16384


def log(message: str) -> None:
    print(f"[apk] {message}", flush=True)


def find_first(patterns: list[str], what: str) -> Path:
    for pattern in patterns:
        matches = sorted(Path(p) for p in glob.glob(pattern))
        if matches:
            return matches[-1]
    raise SystemExit(f"[apk] missing {what}: tried {patterns}")


def android_sdk() -> Path:
    candidates = [os.environ.get("ANDROID_HOME"), os.environ.get("ANDROID_SDK_ROOT"), "/root/Android/Sdk"]
    for candidate in candidates:
        if candidate and Path(candidate).is_dir():
            return Path(candidate)
    raise SystemExit("[apk] Android SDK not found (set ANDROID_HOME)")


def android_jar(sdk: Path) -> Path:
    platforms = sorted((sdk / "platforms").glob("android-*"), key=lambda p: p.name)
    for platform in reversed(platforms):
        jar = platform / "android.jar"
        if jar.is_file():
            return jar
    raise SystemExit(f"[apk] android.jar not found under {sdk / 'platforms'}")


def build_tool(sdk: Path, name: str) -> Path:
    roots = sorted((sdk / "build-tools").glob("*"), key=lambda p: p.name)
    for root in reversed(roots):
        tool = root / name
        if tool.exists():
            return tool
    raise SystemExit(f"[apk] build-tool {name} not found under {sdk / 'build-tools'}")


def run(cmd: list[str], *, cwd: Path | None = None, env: dict[str, str] | None = None, capture: bool = False) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=capture)


def run_checked(cmd: list[str], *, cwd: Path | None = None, env: dict[str, str] | None = None, what: str = "") -> subprocess.CompletedProcess[str]:
    result = run(cmd, cwd=cwd, env=env, capture=True)
    if result.returncode != 0:
        tail = "\n".join((result.stdout + result.stderr).splitlines()[-30:])
        raise SystemExit(f"[apk] {what or 'command'} failed (rc={result.returncode}):\n{tail}")
    return result


def ndk_compiler_wrappers(build_dir: Path) -> tuple[Path, Path, Path]:
    ndk_candidates = [os.environ.get("ANDROID_NDK_HOME"), os.environ.get("ANDROID_NDK_ROOT")]
    ndks = [Path(p) for p in ndk_candidates if p and Path(p).is_dir()]
    if not ndks:
        sdk_ndk = Path(android_sdk()) / "ndk"
        ndks = sorted(sdk_ndk.glob("*"), key=lambda p: p.name)
    if not ndks:
        raise SystemExit("[apk] Android NDK not found (set ANDROID_NDK_HOME)")
    ndk = ndks[-1]
    bins = sorted((ndk / "toolchains" / "llvm" / "prebuilt").glob("*/bin"))
    if not bins:
        raise SystemExit(f"[apk] NDK LLVM prebuilt not found under {ndk}")
    bin_dir = bins[0]
    clang = bin_dir / "clang"
    llvm_ar = bin_dir / "llvm-ar"
    if not clang.is_file() or not llvm_ar.is_file():
        raise SystemExit(f"[apk] NDK clang/llvm-ar missing under {bin_dir}")
    host = platform.machine().lower()
    use_box64 = bin_dir.parent.name == "linux-x86_64" and host in ("aarch64", "arm64") and shutil.which("box64") is not None
    if use_box64:
        wrapper_dir = build_dir / "ndk-wrapper"
        wrapper_dir.mkdir(parents=True, exist_ok=True)
        cc = wrapper_dir / "aarch64-linux-android26-clang"
        ar = wrapper_dir / "llvm-ar"
        cc.write_text(f'#!/usr/bin/env bash\nexec box64 "{clang}" --target=aarch64-linux-android26 "$@"\n')
        ar.write_text(f'#!/usr/bin/env bash\nexec box64 "{llvm_ar}" "$@"\n')
        cc.chmod(0o755)
        ar.chmod(0o755)
        log(f"NDK compiler via box64: {clang}")
        return cc, ar, cc
    log(f"NDK compiler native: {clang}")
    return clang, llvm_ar, clang


def profile_dir(profile: str) -> str:
    return "debug" if profile == "dev" else "release"


def finish_target_dir(target_dir: Path, clean_target: bool) -> None:
    if clean_target:
        shutil.rmtree(target_dir, ignore_errors=True)
        log(f"cleaned target dir: {target_dir}")
    else:
        log(f"target retained: {target_dir} (use --clean-target or rm -rf to reclaim)")


def build_rust_lib(target_dir: Path, cc: Path, ar: Path, linker: Path, jobs: int, profile: str = "release") -> Path:
    env = os.environ.copy()
    env.update(
        {
            "CARGO_TARGET_DIR": str(target_dir),
            "CARGO_BUILD_JOBS": str(jobs),
            "CC_aarch64_linux_android": str(cc),
            "AR_aarch64_linux_android": str(ar),
            "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER": str(linker),
        }
    )
    cmd = [
        "cargo",
        "rustc",
        "--offline",
        "--lib",
        "--target",
        "aarch64-linux-android",
    ]
    if profile == "release":
        cmd.append("--release")
    cmd.extend(["--", "-C", "link-arg=-Wl,-z,max-page-size=0x4000"])
    last = ""
    for attempt in range(1, 9):
        log(f"building Rust cdylib [{profile}] (attempt {attempt}/8)")
        result = run(cmd, cwd=REPO, env=env, capture=True)
        if result.returncode == 0:
            break
        combined = result.stdout + result.stderr
        retryable = any(
            marker in combined
            for marker in (
                "free(): invalid next size",
                "Segmentation fault",
                "unable to execute command",
            )
        )
        last = "\n".join(combined.splitlines()[-25:])
        if not retryable:
            raise SystemExit(f"[apk] cargo rustc failed (rc={result.returncode}):\n{last}")
        log(f"box64 linker crash on attempt {attempt}; retrying")
        time.sleep(0.5)
    else:
        raise SystemExit(f"[apk] cargo rustc failed after retries:\n{last}")
    lib = target_dir / "aarch64-linux-android" / profile_dir(profile) / "libamarkdown.so"
    if not lib.is_file():
        raise SystemExit(f"[apk] built library missing: {lib}")
    verify_elf_alignment(lib)
    return lib


def verify_elf_alignment(lib: Path) -> int:
    data = lib.read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise SystemExit(f"[apk] {lib} is not a little-endian ELF64 file")
    e_phoff = struct.unpack_from("<Q", data, 32)[0]
    e_phentsize = struct.unpack_from("<H", data, 54)[0]
    e_phnum = struct.unpack_from("<H", data, 56)[0]
    aligns = []
    for i in range(e_phnum):
        base = e_phoff + i * e_phentsize
        p_type = struct.unpack_from("<I", data, base)[0]
        if p_type == 1:  # PT_LOAD
            p_align = struct.unpack_from("<Q", data, base + 48)[0]
            aligns.append(p_align)
    if not aligns or min(aligns) < P16K:
        raise SystemExit(f"[apk] ELF LOAD alignment too small in {lib}: {aligns} (need >= 0x4000)")
    log(f"ELF LOAD alignment: {', '.join(hex(a) for a in aligns)}")
    return min(aligns)


def find_kotlin_toolchain() -> tuple[str, list[str], Path]:
    """Return ('java-gradle', prefix_cmd, stdlib_jar) or ('kotlinc', kotlinc_path, stdlib_jar)."""
    gradle_roots = []
    if os.environ.get("GRADLE_HOME"):
        gradle_roots.append(Path(os.environ["GRADLE_HOME"]) / "lib")
    gradle_roots.extend(sorted(Path("/opt").glob("gradle-*/lib")))
    for root in gradle_roots:
        if not root.is_dir():
            continue
        compilers = sorted(root.glob("kotlin-compiler-embeddable-*.jar"))
        stdlibs = sorted(root.glob("kotlin-stdlib-*.jar"))
        if compilers and stdlibs:
            java = shutil.which("java")
            if not java:
                raise SystemExit("[apk] java not found on PATH")
            return (
                "java-gradle",
                [java, "-cp", str(root / "*"), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler"],
                stdlibs[-1],
            )
    kotlinc = shutil.which("kotlinc")
    if kotlinc:
        candidates = []
        if os.environ.get("KOTLIN_HOME"):
            candidates.extend(Path(os.environ["KOTLIN_HOME"]).glob("lib/kotlin-stdlib-*.jar"))
        candidates.extend(Path(kotlinc).resolve().parent.parent.glob("lib/kotlin-stdlib-*.jar"))
        if candidates:
            return ("kotlinc", [kotlinc], sorted(candidates)[-1])
    raise SystemExit("[apk] no Kotlin compiler/kotlin-stdlib found (see docs/android-build.md)")


def rune_android_sources() -> Path:
    env_override = os.environ.get("RUNE_ANDROID_JAVA")
    if env_override and Path(env_override).is_dir():
        return Path(env_override)
    rev = ""
    cargo_toml = (REPO / "Cargo.toml").read_text()
    for line in cargo_toml.splitlines():
        if line.startswith("rune = ") and 'rev = "' in line:
            rev = line.split('rev = "', 1)[1].split('"', 1)[0]
            break
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    checkouts = cargo_home / "git" / "checkouts"
    matches = []
    if rev and checkouts.is_dir():
        matches = sorted(checkouts.glob(f"*/{rev[:7]}*/crates/rune/android/src/main/java"))
    if not matches and checkouts.is_dir():
        matches = sorted(checkouts.glob("*/**/crates/rune/android/src/main/java"))
    matches = [m for m in matches if m.is_dir()]
    if not matches:
        raise SystemExit(f"[apk] Rune Android Kotlin sources not found under {checkouts} (set RUNE_ANDROID_JAVA)")
    return matches[0]


def compile_kotlin(build_dir: Path, android_jar_path: Path) -> Path:
    kind, prefix, stdlib = find_kotlin_toolchain()
    app_sources = sorted((REPO / "android/src/dev/amarkdown").rglob("*.kt"))
    rune_sources = sorted(rune_android_sources().rglob("*.kt"))
    if not app_sources:
        raise SystemExit("[apk] app Kotlin sources missing")
    if not rune_sources:
        raise SystemExit("[apk] Rune host Kotlin sources missing")
    classes_dir = build_dir / "classes"
    classes_dir.mkdir(parents=True, exist_ok=True)
    cmd = prefix + [
        "-nowarn",
        "-no-stdlib",
        "-no-reflect",
        "-cp",
        f"{android_jar_path}:{stdlib}",
        "-d",
        str(classes_dir),
        *[str(p) for p in app_sources],
        *[str(p) for p in rune_sources],
    ]
    log(f"compiling Kotlin ({kind}): {len(app_sources)} app + {len(rune_sources)} Rune host sources")
    run_checked(cmd, cwd=REPO, what="Kotlin compile")
    class_files = sorted(classes_dir.rglob("*.class"))
    if not class_files:
        raise SystemExit("[apk] Kotlin compile produced no classes")
    log(f"Kotlin classes: {len(class_files)}")
    return classes_dir


def dex_defined_classes(dex: bytes) -> set[str]:
    if dex[:4] != b"dex\n":
        raise SystemExit("[apk] invalid classes.dex header")
    def u32(offset: int) -> int:
        return struct.unpack_from("<I", dex, offset)[0]
    string_ids_off = u32(60)
    type_ids_off = u32(68)
    class_defs_size = u32(96)
    class_defs_off = u32(100)

    def string_at(idx: int) -> str:
        offset = u32(string_ids_off + idx * 4)
        pos = offset
        while dex[pos] & 0x80:
            pos += 1
        pos += 1
        end = dex.index(b"\x00", pos)
        return dex[pos:end].decode("utf-8", "replace")

    def type_name(idx: int) -> str:
        return string_at(u32(type_ids_off + idx * 4))

    return {type_name(u32(class_defs_off + i * 32)) for i in range(class_defs_size)}


def build_dex(build_dir: Path, classes_dir: Path, stdlib: Path, sdk: Path, android_jar_path: Path) -> Path:
    d8 = build_tool(sdk, "d8")
    dex_dir = build_dir / "dex"
    dex_dir.mkdir(parents=True, exist_ok=True)
    class_files = sorted(classes_dir.rglob("*.class"))
    cmd = [str(d8), "--lib", str(android_jar_path), "--min-api", "26", "--output", str(dex_dir), *[str(p) for p in class_files], str(stdlib)]
    log(f"dx/d8 including Kotlin stdlib {stdlib.name}")
    result = run(cmd, cwd=REPO, capture=True)
    if result.returncode != 0:
        tail = "\n".join((result.stdout + result.stderr).splitlines()[-30:])
        raise SystemExit(f"[apk] d8 failed (rc={result.returncode}):\n{tail}")
    dex = dex_dir / "classes.dex"
    if not dex.is_file():
        raise SystemExit("[apk] d8 produced no classes.dex")
    names = dex_defined_classes(dex.read_bytes())
    missing = [n for n in ("Ldev/amarkdown/MainActivity;", "Lkotlin/jvm/internal/Intrinsics;") if n not in names]
    if missing:
        raise SystemExit(f"[apk] classes.dex missing required classes: {missing}")
    kotlin_defs = sum("kotlin/" in n for n in names)
    log(f"classes.dex: {len(names)} defined classes ({kotlin_defs} kotlin/*)")
    return dex


def link_resources(build_dir: Path, sdk: Path, android_jar_path: Path, version_code: int, version_name: str) -> Path:
    aapt2 = build_tool(sdk, "aapt2")
    res_zip = build_dir / "res.zip"
    base_apk = build_dir / "base.apk"
    run_checked([str(aapt2), "compile", "--dir", "res", "-o", str(res_zip)], cwd=REPO, what="aapt2 compile")
    run_checked(
        [
            str(aapt2),
            "link",
            "-o",
            str(base_apk),
            "-I",
            str(android_jar_path),
            "--manifest",
            "AndroidManifest.xml",
            str(res_zip),
            "--min-sdk-version",
            "26",
            "--target-sdk-version",
            "35",
            "--version-code",
            str(version_code),
            "--version-name",
            version_name,
        ],
        cwd=REPO,
        what="aapt2 link",
    )
    if not base_apk.is_file():
        raise SystemExit("[apk] aapt2 link produced no base.apk")
    return base_apk


def build_unsigned_zip(base_apk: Path, out: Path, dex: Path, lib: Path, pad: int) -> None:
    entries: list[tuple[str, bytes, int, int]] = []
    with zipfile.ZipFile(base_apk) as zf:
        for info in zf.infolist():
            data = zf.read(info.filename)
            if info.filename == "resources.arsc":
                method, align = 0, 4096
            elif info.filename.endswith(".png"):
                method, align = 0, 4
            else:
                method, align = 8, 0
            entries.append((info.filename, data, method, align))
    entries.append(("classes.dex", dex.read_bytes(), 8, 0))
    if pad > 0:
        entries.append(("assets/pad.bin", b"\x00" * pad, 0, 0))
    entries.append(("lib/arm64-v8a/libamarkdown.so", lib.read_bytes(), 0, P16K))

    buf = bytearray()
    central = []
    for name, data, method, align in entries:
        name_b = name.encode("utf-8")
        crc = zlib.crc32(data) & 0xFFFFFFFF
        if method == 8:
            comp = zlib.compressobj(9, zlib.DEFLATED, -15)
            payload = comp.compress(data) + comp.flush()
        else:
            payload = data
        lho = len(buf)
        extra = b""
        if align:
            p = (align - ((lho + 30 + len(name_b) + 4) % align)) % align
            extra = struct.pack("<HH", 0xD935, p) + b"\x00" * p
        header = struct.pack(
            "<4s5H3I2H",
            b"PK\x03\x04",
            20,
            0,
            method,
            0,
            0x21,
            crc,
            len(payload),
            len(data),
            len(name_b),
            len(extra),
        )
        buf += header + name_b + extra + payload
        central.append((name_b, method, crc, len(payload), len(data), lho))
    cd_start = len(buf)
    for name_b, method, crc, csize, usize, lho in central:
        buf += struct.pack(
            "<4s6H3I5H2I",
            b"PK\x01\x02",
            20,
            20,
            0,
            method,
            0,
            0x21,
            crc,
            csize,
            usize,
            len(name_b),
            0,
            0,
            0,
            0,
            0,
            lho,
        ) + name_b
    cd_size = len(buf) - cd_start
    buf += struct.pack("<4s4H2IH", b"PK\x05\x06", 0, 0, len(central), len(central), cd_size, cd_start, 0)
    out.write_bytes(buf)


def zip_entry_info(path: Path) -> dict[str, tuple[int, int, int]]:
    """Return name -> (method, data_offset, size) from central directory."""
    data = path.read_bytes()
    eocd = data.rfind(b"PK\x05\x06")
    if eocd < 0:
        raise SystemExit(f"[apk] {path} has no EOCD")
    cd_off = struct.unpack_from("<I", data, eocd + 16)[0]
    cd_size = struct.unpack_from("<I", data, eocd + 12)[0]
    off = cd_off
    end = cd_off + cd_size
    result = {}
    while off < end:
        if data[off : off + 4] != b"PK\x01\x02":
            raise SystemExit("[apk] corrupt central directory")
        nl, el, cl = struct.unpack_from("<HHH", data, off + 28)
        lho = struct.unpack_from("<I", data, off + 42)[0]
        name = data[off + 46 : off + 46 + nl].decode("utf-8")
        ln, le = struct.unpack_from("<HH", data, lho + 26)
        method = struct.unpack_from("<H", data, lho + 8)[0]
        size = struct.unpack_from("<I", data, lho + 18)[0]
        result[name] = (method, lho + 30 + ln + le, size)
        off += 46 + nl + el + cl
    return result


def so_layout(path: Path) -> tuple[int, int, int]:
    info = zip_entry_info(path).get("lib/arm64-v8a/libamarkdown.so")
    if not info:
        raise SystemExit(f"[apk] {path} has no lib/arm64-v8a/libamarkdown.so")
    return info


def device_path(local: Path) -> str:
    resolved = str(local.resolve())
    if resolved.startswith("/mnt/sdcard/"):
        return "/sdcard/" + resolved[len("/mnt/sdcard/") :]
    if resolved.startswith("/sdcard/"):
        return resolved
    raise SystemExit(f"[apk] NP signing needs a path under /sdcard (got {local})")


def np_mcp(payload: dict, session: str | None = None) -> tuple[str | None, dict]:
    headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
    if session:
        headers["Mcp-Session-Id"] = session
    req = urllib.request.Request(NP_URL, data=json.dumps(payload).encode(), headers=headers)
    try:
        with urllib.request.urlopen(req, timeout=600) as resp:
            fresh_session = resp.headers.get("Mcp-Session-Id", session)
            body = resp.read().decode("utf-8", "replace")
    except (urllib.error.URLError, TimeoutError) as exc:
        raise SystemExit(
            f"[apk] NP Manager MCP unavailable at {NP_URL}: {exc}. Start NP Manager or use --no-sign."
        ) from exc
    try:
        return fresh_session, json.loads(body)
    except json.JSONDecodeError as exc:
        raise SystemExit(f"[apk] NP MCP returned non-JSON response: {body[:300]}") from exc


def sign_with_np(unsigned: Path, output: Path) -> None:
    session, _ = np_mcp(
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "amarkdown-apk-build", "version": "0.1"},
            },
        }
    )
    if not session:
        raise SystemExit("[apk] NP MCP initialize returned no Mcp-Session-Id")
    _, response = np_mcp(
        {
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "np_sign_apk",
                "arguments": {
                    "apk_path": device_path(unsigned),
                    "outputPath": device_path(output),
                    "overwrite": True,
                },
            },
        },
        session,
    )
    if "error" in response:
        raise SystemExit(f"[apk] NP sign RPC error: {response['error']}")
    result = response.get("result", {})
    if result.get("isError"):
        raise SystemExit(f"[apk] NP sign failed: {json.dumps(result, ensure_ascii=False)[:800]}")
    log("NP signature complete")


def verify_final_apk(apk: Path, expected_lib_sha: str, apksigner: Path | None, version_name: str, version_code: int, signed: bool) -> None:
    data = apk.read_bytes()
    with zipfile.ZipFile(apk) as zf:
        bad = zf.testzip()
        if bad is not None:
            raise SystemExit(f"[apk] zip integrity failure at {bad}")
        so = zf.read("lib/arm64-v8a/libamarkdown.so")
    if hashlib.sha256(so).hexdigest() != expected_lib_sha:
        raise SystemExit("[apk] packaged libamarkdown.so differs from built library")
    with tempfile.TemporaryDirectory(prefix="amarkdown-so-check-") as tmp:
        so_path = Path(tmp) / "libamarkdown.so"
        so_path.write_bytes(so)
        verify_elf_alignment(so_path)
    info = zip_entry_info(apk)
    arsc = info.get("resources.arsc")
    if not arsc or arsc[0] != 0 or arsc[1] % 4 != 0:
        raise SystemExit(f"[apk] resources.arsc must be stored and 4-byte aligned: {arsc}")
    so_info = info.get("lib/arm64-v8a/libamarkdown.so")
    if not so_info or so_info[0] != 0 or so_info[1] % P16K != 0:
        raise SystemExit(f"[apk] libamarkdown.so must be stored and 16 KiB aligned: {so_info}")
    for name, (method, offset, _size) in info.items():
        if method == 0 and offset % 4 != 0:
            raise SystemExit(f"[apk] stored entry {name} is not 4-byte aligned (offset {offset})")
    if signed and apksigner and apksigner.is_file():
        result = run_checked([str(apksigner), "verify", "--verbose", "--print-certs", str(apk)], what="apksigner verify")
        if "Verifies" not in result.stdout:
            raise SystemExit(f"[apk] apksigner did not verify APK:\n{result.stdout[-1000:]}")
        cert_lines = [line for line in result.stdout.splitlines() if "SHA-256 digest" in line]
        log("signature verified: " + ("; ".join(cert_lines[:1]) if cert_lines else "apksigner verifies"))
    log(
        f"final APK: {apk} | size={len(data)} bytes | version={version_name} ({version_code}) | "
        f"so_offset={so_info[1]} (16 KiB aligned) | resources.arsc offset={arsc[1]} | zip integrity OK"
    )
    log(f"SHA-256: {hashlib.sha256(data).hexdigest()}")


def crate_version() -> str:
    try:
        text = (REPO / "Cargo.toml").read_text(encoding="utf-8")
        match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
        if match:
            return match.group(1)
    except Exception:
        pass
    return "0.1.1"


def main() -> None:
    parser = argparse.ArgumentParser(description="Build and NP-sign the AMarkdown debug APK on this host")
    parser.add_argument("--output", default="/sdcard/Download/amarkdown-debug.apk", help="signed APK output path (must be /sdcard visible when signing)")
    parser.add_argument("--profile", choices=("release", "dev"), default="release", help="Rust profile for the Android cdylib (default release: optimized + LTO + stripped)")
    parser.add_argument("--target-dir", default=os.environ.get("APK_CARGO_TARGET_DIR", "/tmp/opencode/amarkdown-target-apk"), help="cargo target dir for the Android library build")
    parser.add_argument("--build-dir", default="/tmp/opencode/apkbuild-debug", help="scratch build directory")
    parser.add_argument("--jobs", type=int, default=int(os.environ.get("CARGO_BUILD_JOBS", "4")), help="cargo jobs")
    parser.add_argument("--version-code", type=int, default=2)
    parser.add_argument("--version-name", default=None, help="default <Cargo version>+<short git sha>")
    parser.add_argument("--no-sign", action="store_true", help="skip NP Manager signing (verify unsigned APK only)")
    parser.add_argument("--keep-build", action="store_true", help="keep the scratch build directory")
    target_group = parser.add_mutually_exclusive_group()
    target_group.add_argument("--clean-target", action="store_true", help="remove the cargo target dir after the build")
    target_group.add_argument("--keep-target", action="store_true", help="keep the cargo target dir after the build (default)")
    args = parser.parse_args()
    started = time.monotonic()

    if args.version_name is None:
        try:
            sha = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=REPO, text=True).strip()
        except Exception:
            sha = "unknown"
        args.version_name = f"{crate_version()}+{sha}"

    output = Path(args.output)
    if not args.no_sign:
        device_path(output)  # fail early when output is not visible to NP
    build_dir = Path(args.build_dir)
    target_dir = Path(args.target_dir)
    shutil.rmtree(build_dir, ignore_errors=True)
    build_dir.mkdir(parents=True, exist_ok=True)
    staging = Path("/sdcard/Download/amarkdown-debug-unsigned.apk")

    try:
        sdk = android_sdk()
        jar = android_jar(sdk)
        cc, ar, linker = ndk_compiler_wrappers(build_dir)
        target_note = (
            "existing target: unchanged crates may be reused"
            if target_dir.exists()
            else "fresh target: release + LTO build can take several minutes"
        )
        log(f"Rust target dir: {target_dir} ({target_note}; profile={args.profile})")
        lib = build_rust_lib(target_dir, cc, ar, linker, args.jobs, args.profile)
        lib_sha = hashlib.sha256(lib.read_bytes()).hexdigest()
        classes_dir = compile_kotlin(build_dir, jar)
        _, _, stdlib = find_kotlin_toolchain()
        dex = build_dex(build_dir, classes_dir, stdlib, sdk, jar)
        base_apk = link_resources(build_dir, sdk, jar, args.version_code, args.version_name)
        apksigner = None
        apksigner_candidates = [Path("/usr/local/bin/apksigner")]
        apksigner_candidates.extend(sorted((sdk / "build-tools").glob("*/apksigner")))
        for candidate in apksigner_candidates:
            if candidate.is_file():
                apksigner = candidate
                break

        if args.no_sign:
            out = output
            chosen_pad = None
            for pad in (16384, 12288, 20480, 8192, 24576, 4096, 28672, 0, 32768, 40960):
                build_unsigned_zip(base_apk, out, dex, lib, pad)
                method, off, _size = so_layout(out)
                if off % P16K == 0 and method == 0:
                    chosen_pad = pad
                    break
            if chosen_pad is None:
                raise SystemExit("[apk] no pad aligned libamarkdown.so (unsigned)")
            log(f"unsigned pad={chosen_pad} aligned .so at {so_layout(out)[1]}")
            verify_final_apk(out, lib_sha, None, args.version_name, args.version_code, False)
            log(f"APK build finished in {time.monotonic() - started:.1f}s")
            return

        chosen = None
        for pad in (16384, 12288, 20480, 8192, 24576, 4096, 28672, 0, 32768, 40960, 49152, 57344):
            build_unsigned_zip(base_apk, staging, dex, lib, pad)
            sign_with_np(staging, output)
            method, off, _size = so_layout(output)
            log(f"pad {pad}: signed size={output.stat().st_size} so_offset={off} mod16k={off % P16K}")
            if off % P16K == 0 and method == 0:
                chosen = pad
                break
        if chosen is None:
            raise SystemExit("[apk] no pad kept libamarkdown.so 16 KiB aligned after NP signing")
        verify_final_apk(output, lib_sha, apksigner, args.version_name, args.version_code, True)
        log(f"APK build finished in {time.monotonic() - started:.1f}s")
    finally:
        try:
            staging.unlink()
        except FileNotFoundError:
            pass
        if not args.keep_build:
            shutil.rmtree(build_dir, ignore_errors=True)
        finish_target_dir(target_dir, args.clean_target)


if __name__ == "__main__":
    main()
