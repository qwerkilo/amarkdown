#!/usr/bin/env python3
"""Unit tests for scripts/apk-build.py pure host helpers."""

import importlib.util
import io
import os
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parent / "apk-build.py"
SPEC = importlib.util.spec_from_file_location("apk_build", SCRIPT)
assert SPEC and SPEC.loader
apk_build = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(apk_build)


class ApkBuildTests(unittest.TestCase):
    def test_so_layout_returns_method_offset_size_in_order(self) -> None:
        payload = b"unique-so-payload-" + bytes(range(256)) * 4
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "app.apk"
            with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_STORED) as zf:
                zf.writestr("lib/arm64-v8a/libamarkdown.so", payload)
            raw = path.read_bytes()
            offset = raw.find(payload)
            self.assertGreater(offset, 0)
            self.assertEqual(apk_build.so_layout(path), (zipfile.ZIP_STORED, offset, len(payload)))
            self.assertEqual(apk_build.zip_entry_info(path)["lib/arm64-v8a/libamarkdown.so"][0], 0)

    def test_so_layout_rejects_apk_without_native_library(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "empty.apk"
            with zipfile.ZipFile(path, "w") as zf:
                zf.writestr("AndroidManifest.xml", io.BytesIO(b"manifest").read())
            with self.assertRaises(SystemExit):
                apk_build.so_layout(path)

    def test_ndk_compiler_wrappers_uses_box64_wrapper_as_linker_on_aarch64(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            bin_dir = root / "ndk" / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
            bin_dir.mkdir(parents=True)
            clang = bin_dir / "clang"
            llvm_ar = bin_dir / "llvm-ar"
            clang.write_text("#!/bin/sh\n")
            llvm_ar.write_text("#!/bin/sh\n")
            build_dir = root / "build"
            with mock.patch.dict(os.environ, {"ANDROID_NDK_HOME": str(root / "ndk")}):
                with mock.patch.object(apk_build.platform, "machine", return_value="aarch64"):
                    with mock.patch.object(apk_build.shutil, "which", return_value="/usr/bin/box64"):
                        cc, ar, linker = apk_build.ndk_compiler_wrappers(build_dir)
            self.assertNotEqual(cc, clang)
            self.assertEqual(linker, cc, "cargo linker must be the box64 clang wrapper")
            self.assertNotEqual(ar, llvm_ar)
            self.assertTrue(os.access(cc, os.X_OK))
            self.assertIn('exec box64 "', cc.read_text())
            self.assertIn("--target=aarch64-linux-android26", cc.read_text())
            self.assertIn('exec box64 "', ar.read_text())

    def test_ndk_compiler_wrappers_uses_native_tools_when_no_box64(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            bin_dir = root / "ndk" / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
            bin_dir.mkdir(parents=True)
            clang = bin_dir / "clang"
            llvm_ar = bin_dir / "llvm-ar"
            clang.write_text("#!/bin/sh\n")
            llvm_ar.write_text("#!/bin/sh\n")
            with mock.patch.dict(os.environ, {"ANDROID_NDK_HOME": str(root / "ndk")}):
                with mock.patch.object(apk_build.platform, "machine", return_value="x86_64"):
                    with mock.patch.object(apk_build.shutil, "which", return_value=None):
                        self.assertEqual(
                            apk_build.ndk_compiler_wrappers(root / "build"),
                            (clang, llvm_ar, clang),
                        )

    def test_profile_dir_maps_dev_and_release_directories(self) -> None:
        self.assertEqual(apk_build.profile_dir("dev"), "debug")
        self.assertEqual(apk_build.profile_dir("release"), "release")

    def test_device_path_maps_sdcard_and_rejects_other_locations(self) -> None:
        self.assertEqual(
            apk_build.device_path(Path("/mnt/sdcard/Download/amarkdown-debug.apk")),
            "/sdcard/Download/amarkdown-debug.apk",
        )
        with self.assertRaises(SystemExit):
            apk_build.device_path(Path("/tmp/elsewhere.apk"))

    def test_crate_version_matches_cargo_toml(self) -> None:
        import re
        text = (apk_build.REPO / "Cargo.toml").read_text(encoding="utf-8")
        match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', text)
        self.assertIsNotNone(match)
        self.assertEqual(apk_build.crate_version(), match.group(1))

    def test_finish_target_dir_keeps_or_cleans(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "target"
            target.mkdir()
            (target / "marker").write_text("x")
            apk_build.finish_target_dir(target, False)
            self.assertTrue(target.is_dir())
            apk_build.finish_target_dir(target, True)
            self.assertFalse(target.exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
