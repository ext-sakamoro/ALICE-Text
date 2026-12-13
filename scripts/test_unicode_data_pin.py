#!/usr/bin/env python3
"""The checked-in Unicode data cannot be changed quietly, not even with its SHA256SUMS edited to match.

The vocabulary lint trusts a file under data/ucd/ while its hash is in the SHA256SUMS next to it, so SHA256SUMS must
not be the weak point. Each SHA256SUMS is hashed into a semantics id that the Rust tests pin as a literal, and into
the header of the generated src/unicode_tables.rs that the generator's --check compares. This test shows both:
the files match their lists, the lists give the pinned ids, and a data file edited together with its list gives
another id and another generated file.

python3 scripts/test_unicode_data_pin.py
"""
from __future__ import annotations

import hashlib
import importlib.util
import re
import shutil
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("gen_unicode_tables", ROOT / "scripts" / "gen_unicode_tables.py")
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)

# (data directory, the id text's first line, the Rust test that pins the id)
PINS = [
    (gen.DATA, "alice-text unicode v1", ROOT / "tests" / "unicode_conformance.rs"),
    (gen.WB_DATA, "alice-text word break v1", ROOT / "tests" / "word_break.rs"),
    (gen.GB_DATA, "alice-text grapheme break v1", ROOT / "tests" / "grapheme_break.rs"),
    (gen.SV_DATA, "alice-text compat svs v1", ROOT / "tests" / "standardized_variants.rs"),
]


def pinned_id(test_file: Path) -> str:
    m = re.findall(r'const ID_HEX: &str = "([0-9a-f]{64})";', test_file.read_text(encoding="utf-8"))
    assert len(m) == 1, (test_file, m)
    return m[0]


def id_of(directory: Path, head: str) -> str:
    sums = (directory / "SHA256SUMS").read_text(encoding="utf-8")
    if directory.name == "grapheme-break":
        # GB11 reads word-break's emoji-data.txt: its line of word-break/SHA256SUMS is part of the grapheme id
        sums += gen.emoji_line((directory.parent / "word-break" / "SHA256SUMS").read_text(encoding="utf-8"))
    return hashlib.sha256(f"{head}\nunicode 16.0.0\n{sums}".encode()).hexdigest()


def rewrite_sums(directory: Path) -> None:
    lines = []
    for line in (directory / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        _, name = line.split(maxsplit=1)
        lines.append(f"{hashlib.sha256((directory / name).read_bytes()).hexdigest()}  {name}")
    (directory / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")


class Pins(unittest.TestCase):
    def test_every_file_matches_its_list_and_every_list_gives_the_pinned_id(self):
        compared = 0
        for directory, head, test_file in PINS:
            for line in (directory / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
                digest, name = line.split(maxsplit=1)
                self.assertEqual(hashlib.sha256((directory / name).read_bytes()).hexdigest(), digest, name)
                compared += 1
            self.assertEqual(id_of(directory, head), pinned_id(test_file), directory)
        self.assertEqual(compared, 11)

    def test_a_data_file_edited_with_its_list_gives_another_id_and_another_generated_file(self):
        current = (ROOT / "src" / "unicode_tables.rs").read_text(encoding="utf-8")
        for directory, head, test_file in PINS:
            with tempfile.TemporaryDirectory() as d:
                copy = Path(d) / "16.0.0"
                shutil.copytree(gen.DATA, copy)
                target = copy if directory == gen.DATA else copy / directory.name
                name = (target / "SHA256SUMS").read_text(encoding="utf-8").split()[1]
                with open(target / name, "a", encoding="utf-8") as f:
                    f.write("# an added comment line\n")
                rewrite_sums(target)
                # the list now matches the edited file, and the id moves off the literal the Rust test pins
                self.assertNotEqual(id_of(target, head), pinned_id(test_file), directory)
                # and the generator, reading the edited copy, writes another file than the checked-in one
                saved = (gen.DATA, gen.WB_DATA, gen.GB_DATA, gen.SV_DATA)
                gen.DATA, gen.WB_DATA, gen.GB_DATA, gen.SV_DATA = (
                    copy, copy / "word-break", copy / "grapheme-break", copy / "variants")
                try:
                    self.assertNotEqual(gen.generate(), current, directory)
                finally:
                    gen.DATA, gen.WB_DATA, gen.GB_DATA, gen.SV_DATA = saved


class CompatRows(unittest.TestCase):
    """The generator refuses a StandardizedVariants.txt with a compatibility ideograph line dropped or added."""

    @staticmethod
    def singletons_in_unicode_data() -> set[int]:
        # counted here from UnicodeData.txt, not with the generator's parser
        out = set()
        for line in (gen.DATA / "UnicodeData.txt").read_text(encoding="utf-8").splitlines():
            f = line.split(";")
            cp, decomposition = int(f[0], 16), f[5].split()
            if (0xF900 <= cp <= 0xFAFF or 0x2F800 <= cp <= 0x2FA1F) and len(decomposition) == 1:
                out.add(cp)
        return out

    def with_variants(self, edit) -> str:
        """run compat_svs() on a copy of variants/ changed by edit(text) -> text; return its exit message"""
        with tempfile.TemporaryDirectory() as d:
            copy = Path(d) / "variants"
            shutil.copytree(gen.SV_DATA, copy)
            path = copy / "StandardizedVariants.txt"
            path.write_text(edit(path.read_text(encoding="utf-8")), encoding="utf-8")
            rewrite_sums(copy)
            saved = gen.SV_DATA
            gen.SV_DATA = copy
            try:
                with self.assertRaises(SystemExit) as caught:
                    gen.compat_svs()
            finally:
                gen.SV_DATA = saved
            return str(caught.exception.code)

    @staticmethod
    def dropping(line: str):
        def edit(text: str) -> str:
            lines = text.splitlines(keepends=True)
            kept = [x for x in lines if not x.startswith(line)]
            assert len(kept) == len(lines) - 1, line
            return "".join(kept)
        return edit

    # one line of each block
    FA19 = "795E FE00; CJK COMPATIBILITY IDEOGRAPH-FA19;"
    L2F800 = "4E3D FE00; CJK COMPATIBILITY IDEOGRAPH-2F800;"

    def test_the_count_is_the_singletons_of_the_two_blocks(self):
        singletons = self.singletons_in_unicode_data()
        self.assertEqual(len(singletons), gen.SV_COMPAT_ROWS)
        rows = gen.compat_svs()
        self.assertEqual({c for c, _, _ in rows}, singletons)

    def test_a_dropped_line_is_refused(self):
        message = self.with_variants(self.dropping(self.FA19))
        self.assertIn(f"{gen.SV_COMPAT_ROWS - 1} CJK compatibility ideograph lines read", message)

    def test_an_added_line_is_refused(self):
        added = "4E00 FE00; CJK COMPATIBILITY IDEOGRAPH-FAFF; # added\n"
        message = self.with_variants(lambda text: text + added)
        self.assertIn(f"{gen.SV_COMPAT_ROWS + 1} CJK compatibility ideograph lines read", message)

    def test_a_dropped_line_is_refused_even_with_the_count_moved_to_match(self):
        for line, compat in ((self.FA19, "FA19"), (self.L2F800, "2F800")):
            saved = gen.SV_COMPAT_ROWS
            gen.SV_COMPAT_ROWS = saved - 1
            try:
                message = self.with_variants(self.dropping(line))
            finally:
                gen.SV_COMPAT_ROWS = saved
            self.assertIn(f"no line for 1 compatibility ideograph(s) with a canonical singleton, first {compat}",
                          message)


if __name__ == "__main__":
    unittest.main()
