#!/usr/bin/env python3
"""Python-side tests for the `python` feature (src/lib.rs, mod python_bindings).

Builds the crate as a Python extension for the interpreter running this script
(`cargo rustc --lib --crate-type cdylib --features pyo3`, PYO3_PYTHON = this
interpreter), imports it as `alice_text`, checks that the class is exported, that both
encoding modes round-trip texts written below (ASCII logs, multi-line, CJK,
emoji, empty), that repetitive logs compress, and that an unknown mode and
corrupt input are refused.

The extension is built in the debug profile on purpose: debug assertions make
pyo3 abort on a misaligned pyclass (contents aligned above CPython's 16 bytes),
which a release build would run as silent undefined behaviour (src/python.rs
also asserts the alignment of every pyclass at compile time).

Usage: python3 scripts/test_python_bindings.py
Exit 1 when the build fails, when a test fails or when no test ran.
"""

from __future__ import annotations

import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULE = None  # set by load_module()


def build_extension() -> pathlib.Path:
    env = dict(os.environ)
    env["PYO3_PYTHON"] = sys.executable
    target_dir = pathlib.Path(env.get("CARGO_TARGET_DIR", ROOT / "target"))
    cmd = ["cargo", "rustc", "--lib", "--crate-type", "cdylib", "--features", "python"]
    profile = "debug"
    if sys.platform == "darwin":
        # the interpreter provides the Python symbols at import time; maturin passes the same
        # two arguments (a dependency's build script cannot add link arguments to this cdylib)
        cmd += ["--", "-C", "link-arg=-undefined", "-C", "link-arg=dynamic_lookup"]
    print("+", " ".join(cmd), f"(PYO3_PYTHON={sys.executable})", flush=True)
    subprocess.run(cmd, cwd=ROOT, env=env, check=True)
    out = target_dir / profile
    for name in ("libalice_text.so", "libalice_text.dylib", "alice_text.dll"):
        if (out / name).is_file():
            return out / name
    raise SystemExit(f"no extension library found in {out}")


def load_module(lib: pathlib.Path, workdir: pathlib.Path):
    suffix = ".pyd" if sys.platform == "win32" else ".so"
    dest = workdir / f"alice_text{suffix}"
    shutil.copyfile(lib, dest)
    spec = importlib.util.spec_from_file_location("alice_text", dest)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {dest}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


TEXTS = [
    "",
    "hello",
    "2026-11-28 12:00:01 INFO request id=42 path=/api/v1/items status=200\n" * 20,
    "line one\nline two\r\nline three\n",
    "日本語のテキスト、句読点と漢字かなカナ。" * 5,
    "emoji 🐍🦀 and combining e\u0301 marks",
]


class ExportTests(unittest.TestCase):
    def test_the_class_is_exported(self):
        self.assertTrue(hasattr(MODULE, "PyALICEText"))


class RoundTripTests(unittest.TestCase):
    def test_both_modes_round_trip(self):
        for mode in ("pattern", "ngram"):
            for text in TEXTS:
                with self.subTest(mode=mode, text=text[:20]):
                    codec = MODULE.PyALICEText(mode)
                    data = bytes(codec.compress(text))
                    self.assertEqual(MODULE.PyALICEText(mode).decompress(data), text)

    def test_default_mode_is_pattern(self):
        text = TEXTS[2]
        self.assertEqual(bytes(MODULE.PyALICEText().compress(text)), bytes(MODULE.PyALICEText("pattern").compress(text)))

    def test_ngram_is_a_different_encoding(self):
        # the two modes must not collapse into one: n-gram writes the v1 container with mode byte 1,
        # pattern the v2 container (bytes 0..8 are the magic, 8 the container version, 10 the v1 mode byte)
        text = TEXTS[2]
        ngram = bytes(MODULE.PyALICEText("ngram").compress(text))
        pattern = bytes(MODULE.PyALICEText("pattern").compress(text))
        self.assertNotEqual(ngram, pattern)
        self.assertEqual(ngram[:8], b"ALICETXT")
        self.assertEqual((ngram[8], ngram[10]), (1, 1))
        self.assertEqual(pattern[:8], b"ALICETXT")
        self.assertGreaterEqual(pattern[8], 2)

    def test_repetitive_log_compresses(self):
        text = TEXTS[2]
        self.assertLess(len(bytes(MODULE.PyALICEText().compress(text))), len(text.encode()) // 2)


class RefusalTests(unittest.TestCase):
    def test_unknown_mode_raises(self):
        with self.assertRaises(ValueError):
            MODULE.PyALICEText("zstd")

    def test_corrupt_input_raises(self):
        codec = MODULE.PyALICEText()
        with self.assertRaises(RuntimeError):
            codec.decompress(b"not alice text")
        data = bytearray(codec.compress(TEXTS[2]))
        with self.assertRaises(RuntimeError):
            codec.decompress(bytes(data[: len(data) // 2]))


def main() -> int:
    global MODULE
    print(f"python {sys.version.split()[0]} ({sys.executable})", flush=True)
    lib = build_extension()
    with tempfile.TemporaryDirectory() as tmp:
        MODULE = load_module(lib, pathlib.Path(tmp))
        suite = unittest.defaultTestLoader.loadTestsFromModule(sys.modules[__name__])
        result = unittest.TextTestRunner(verbosity=2).run(suite)
    if result.testsRun == 0:
        print("no test ran", file=sys.stderr)
        return 1
    print(f"python bindings: {result.testsRun} tests, {len(result.failures)} failures, {len(result.errors)} errors")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
