# Changelog

All notable changes to ALICE-Text will be documented in this file.

## [Unreleased]

### Added
- feature `codec` (既定で有効): 圧縮器・query engine・対話表・law の型と、それらの依存 (zstd / lzma-rs / alice-zip / regex / serde / alice-serial / alice-ephemeris / memmap2 / rayon / clap 他) をこの feature の下に置く `default-features = false` の build は Unicode 層 (`unicode_norm` / `standardized_variants` / `grapheme_break` / `word_break` / `word_list`) だけになり、依存 0・C の build script 0 で wasm32 にも build できる
- feature `mimalloc` (既定で無効、opt-in): CLI (`alice-text`) の global allocator を mimalloc にする (msvc 以外) allocator の行は CLI の source にあり、library は feature に関わらず allocator を置かない 試験 `the_cli_allocates_from_mimalloc` が CLI の確保した block が mimalloc の heap にあることを確かめる (CI の Test job が `--features mimalloc` で走らせる)
- CI: `scripts/no_mimalloc_by_default.sh` が既定 feature の依存 graph (全 target) に libmimalloc-sys が入ると落ち、`--features mimalloc` の graph に無くても落ちる (graph が 0 package でも落ちる)
- 試験 `tests/no_global_allocator.rs`: 試験 binary が自分の数える allocator を置き、library の allocation がそこを通ることを確かめる library が global allocator を置くと 2 つ目の `#[global_allocator]` で build できない
- CI: `unicode-only` job `scripts/unicode_only_graph.sh` (`--no-default-features` の wasm32 の依存 graph が alice-text 自身だけ、0 package は失敗)、wasm32 の build、`--no-default-features` の clippy と test
- 試験 `scripts/test_python_bindings.py`: `python` 拡張を実行中の python 用に debug で build して import し、両 mode の往復 (ASCII の log、複数行、日本語、絵文字、空)、mode ごとの container の bytes、繰り返しの log の圧縮、未知の mode と壊れた入力の拒否を確かめる 7 本 (試験 0 本は失敗) pyclass に `align_of <= 16` の compile 時 assert
- CI: `python` job (runner の python3 で上の試験) これまで Python の拡張は CI で import されていなかった
- `tests/fixtures/bincode1/`: 全ての v3 列を埋める log について、v2 の payload・v3 の各列・対話表・map を key の順にした多言語表の byte と、保存した v2 / v3 / 対話 / 多言語の file を bincode 1.3.3 で書いたもの (`SHA256SUMS` 付き) 今書く byte がこれと同じこと、これらの file が読めること、同じ入力を同じ process で 8 回・別の process で書いても同じ byte になることを試験で固定する
- CI: `scripts/no_bincode_in_graph.sh` が依存 graph (全 feature・全 target) に bincode が入ると落ちる (graph が 0 package でも落ちる)
- CI: 共有の `scripts/alice_dup_check.py` を持ち、同じ `alice-*` crate が 1 つの build に 2 つ link されないことを確かめる
- `unicode_norm`: Unicode 16.0.0 normalization for the whole code space — `to_nfd` / `to_nfc` (existing) and the new `to_nfkd` / `to_nfkc` (full-width / half-width forms and other compatibility characters), with Hangul composed and decomposed arithmetically; `case_fold` (full default case folding, status C + F) and `case_fold_simple` (C + S); `UNICODE_VERSION` and `NORMALIZATION_SEMANTICS_ID` (SHA-256 of the version and the data files' hashes, so another Unicode version is another id)
- `data/ucd/16.0.0/`: UnicodeData, CompositionExclusions, CaseFolding and NormalizationTest at 16.0.0 with `SHA256SUMS`, and the Unicode licence; `scripts/gen_unicode_tables.py` writes `src/unicode_tables.rs` from them after checking the hashes (`--check` compares); nothing is read from the platform's or the standard library's Unicode tables
- `tests/unicode_conformance.rs`: every line of all six parts of NormalizationTest, every code point outside part 1 unchanged by the four forms, and full and simple folding of every scalar value against CaseFolding
- `word_break::boundaries`: Unicode 16.0.0 word boundaries (UAX #29, rules WB1–WB999) as byte offsets, from tables generated from `data/ucd/16.0.0/word-break/` (WordBreakProperty, emoji-data's Extended_Pictographic; its own SHA256SUMS and `WORD_BREAK_SEMANTICS_ID`); `tests/word_break.rs` checks every line of the Consortium's WordBreakTest (1826)
- `grapheme_break::boundaries` / `grapheme_break::clusters`: Unicode 16.0.0 extended grapheme clusters (UAX #29, rules GB1–GB999 including GB9c Indic_Conjunct_Break and GB11 emoji ZWJ sequences) as byte offsets and as the substrings between them, from tables generated from `data/ucd/16.0.0/grapheme-break/` (GraphemeBreakProperty, DerivedCoreProperties' InCB, and word-break's emoji-data for Extended_Pictographic; its own SHA256SUMS, and `GRAPHEME_BREAK_SEMANTICS_ID` over those and word-break's emoji-data hash); `tests/grapheme_break.rs` checks every line of the Consortium's GraphemeBreakTest (1093, a different count fails)
- `standardized_variants::compat_to_svs` / `compat_svs_of` / `is_variation_selector`: CJK compatibility ideographs (e.g. U+FA19) are replaced by their standardized variation sequences (U+795E U+FE00, Unicode 16.0.0 §23.4) so a renderer that wants the variant glyph still has it after NFC (NFC folds a compatibility ideograph into its unified base); a variation selector typed right after a compatibility ideograph replaces the standardized one (U+FA19 U+E0100 → U+795E U+E0100); every other character is copied unchanged; table generated from `data/ucd/16.0.0/variants/StandardizedVariants.txt` (its own SHA256SUMS and `COMPAT_SVS_SEMANTICS_ID`), the generator refuses a line whose base differs from UnicodeData's canonical decomposition; `tests/standardized_variants.rs` reads both UCD files itself: all 1002 lines, the compatibility set equals the canonical singletons of the two compatibility blocks, every other scalar value unchanged, each sequence one grapheme cluster after NFC
- `word_list::WordList`: which words of a list occur in a text, compared by Unicode's compatibility caseless match (D146, built on the forms and folding above) so full-width, half-width, ligature and case variants of a word are found; by default (`WordList::new`) a word must start and end at word boundaries of the text ("ass" is not found in "class"; a katakana run is one word), `WordList::substring` finds it anywhere; an Aho-Corasick automaton over the keys with transitions in code point order (the same list gives the same automaton everywhere); an empty word is refused by its index; `tests/word_list.rs` compares both modes with a brute force over 3000 pseudo-random lists and texts
- `examples/unicode_dump.rs` + `scripts/unicode_crosscheck.py` (+ tests): every scalar value's four forms and folding compared with Python's `unicodedata` at the same Unicode version (another version fails); CI job `unicode` on Linux, macOS and Windows with the generator check
- `law` module: `TextLaw` keeps the skeletons of a corpus (lines with values replaced by placeholders) as a law and measures its exception rate (lines with an unseen skeleton / lines) on actual text; `ingest` returns a `TextVerdict` in the rule order of `alice_zip::law::Verdict` (NoEvidence / Supports / ParameterUpdate / ResidualGrew / Breaks; there is no OutOfRange for text) and does not change the law; `ExceptionCount` holds the counts; 18 tests with closed-form expectations
- `examples/text_law.rs`: learns a 300-line log and judges four inputs
- dependency `alice-zip` (`git = "https://github.com/ext-sakamoro/ALICE-Zip"`, `rev = "fec22a06eab879153a140b057f53f081876a2ff7"`, `version = "0.11"`, `default-features = false`) for `Provenance` / `IngestPolicy` / `LawError`; the git source and the full commit name the dependency (the same source string in every ALICE repository resolves to a single `alice-zip`), so CI and `scripts/preflight.sh` need no checkout of `ALICE-Zip` next to this one; `deny.toml` allows that git source
- fuzz targets `fuzz_decompress`, `fuzz_decompress_v3`, `fuzz_roundtrip` and `.github/workflows/fuzz.yml` (60 s per target on changes to `src/` or `fuzz/`)
- `.github/workflows/security-audit.yml` (cargo audit, cargo deny, cargo machete, stub guard), `deny.toml`, `scripts/stub_guard.sh`
- `scripts/docs_lint.py` + `scripts/test_docs_lint.py`: public-document vocabulary, CHANGELOG structure, README example = crate doctest
- `README_JP.md` (renamed from `README_ja.md`)

### Changed
- Breaking (4.0.0): mimalloc は既定の feature でなくなった 既定の feature で取り込む crate は mimalloc の C library を build しない CLI を mimalloc で動かすには `--features mimalloc` を付ける
- Breaking (4.0.0): library が mimalloc を global allocator として常に置くのをやめた link した program の allocator は program が決める (これまでは alice-text を link した全ての program が mimalloc で動いていた) CLI は opt-in の `mimalloc` feature で mimalloc を使う mimalloc が要る他の binary は自分の source に `#[global_allocator]` を置く
- Breaking (4.0.0): 圧縮の API を `codec` の下に移した `default-features = false` で取り込んでいる crate は `features = ["codec"]` を足す
- 圧縮の試験 5 本・例 2 本・CLI (`alice-text`)・bench は `codec` を要求する
- CI: Test job の `cargo test` 2 step を `scripts/tests_ran_evidence.py` で包み、走った試験を step ごとの JSON (artifact `tests-ran-*`) に残す wrapper は cargo の exit code をそのまま返し、native の test binary は `--list` の件数と ran + ignored + filtered out を突き合わせる (ALICE-Law から写した共有 file 3 つ)
- `format_date_from_days` は `Option<String>` を返す (暦の届かない日数で `expect` しない、payload から読み戻す値なので仮定しない) 日付の列の読み出しはその日数で `None`
- 依存: chrono を外し、日時の読み書き (`TimestampColumn` の timestamp、日付の列の epoch 日、時刻の列の日の ms、query の timestamp) を crate 内の `time_text` (受ける形の pattern を読む) と alice-ephemeris の暦 (日付の検査と epoch 日の変換) にした (chrono は保守が終わり安全な版が無い、RUSTSEC-2026-0543) 保存する payload は変わらない: chrono の実装から取った 6610 行の golden (`tests/fixtures/time_text/golden.tsv`、受ける形とその端) と 1 行ずつ同じ
- Breaking (3.0.0): `DeltaTable::entries` は `BTreeMap<u32, DialogueEntry>`、`LocalizationTable::locale_deltas` は `BTreeMap<LocaleId, DeltaTable>` (以前は `HashMap`) 多言語表は実行や process によらず同じ byte に書かれる (以前は hash の順で書くたびに変わった) 以前に書いた file はそのまま読める `LocaleId` は `PartialOrd` / `Ord`、`DeltaTable::new` は `const`
- 依存: bincode 1.3 を外し、保存する payload (v2 の payload、v3 の列、対話表、多言語表) は `alice-serial` (git、branch main、feature `serde`) の `bincode1` で読み書きする 書く byte は bincode 1.3.3 と同じ 読む時は payload の後ろに残る byte を拒む (bincode 1 は無視していた、各 stream は payload 1 つだけを持つ)
- `deny.toml`: RUSTSEC-2025-0141 (bincode unmaintained) の除外を外し、git source に ALICE-Serial を足した
- CI: `scripts/feature_check.py` が optional feature ごとの clippy に加えて `cargo test --lib --features <名前>` を走らせ、最後に全 feature を同時に有効にした clippy (`--all-targets`) と test を走らせる 一緒に有効にできない feature は `.github/feature-check-apart.txt` に理由付きで書く (self-test 16 通り)
- 依存: `alice-zip` と `alice-ml` を固定 rev (`fec22a06…` / `d2ce77f1…`) でなく各 repository の main branch と版で引く 生成される lock は alice-det-math を 1 つ (git main) だけ持ち、crates.io の alice-* は 0
- Licence: `MIT OR Apache-2.0` → `LicenseRef-Proprietary`
- dependency: `alice-ml` (feature `ml`) comes by git at ALICE-ML commit `d2ce77f` (0.4.0) instead of the `../ALICE-ML` path sibling; `deny.toml` allows that git source
- CI: `scripts/feature_check.py` builds each optional feature on its own with `cargo clippy --lib --features <name> -- -D warnings` (the features read from `Cargo.toml`, nothing built is a failure, a self-test of 11 cases), in the clippy job and the preflight
- `ml_bridge`: `TextPredictor::new` / `predict_top` / `context_size` / `vocab_size` are `#[must_use]`, the two sizes are `const fn`, and `predict_top` documents that it panics on an empty vocabulary (the `ml` feature had not been linted)
- `unicode_norm::to_nfd` / `to_nfc` / `strip_accents` / `is_combining` cover every Unicode 16.0.0 character instead of Latin-1 Supplement and Latin Extended-A (`is_combining` stays a `const fn`: a const binary search over the generated table)
- license files match the `license` field of `Cargo.toml` (`MIT OR Apache-2.0`): `LICENSE` (Business Source License 1.1 text) is replaced by `LICENSE-MIT`; `LICENSE-APACHE` is unchanged; `pyproject.toml` declares `MIT OR Apache-2.0` (and the author address of `Cargo.toml`); README / README_JP / TRADEMARK_NOTICE point to both files, and the module headers of `dialogue` / `font_bridge` no longer say BSL 1.1
- crate documentation: the principle section describes the implementation (skeleton + typed value columns + Zstd) instead of a next-token prediction model
- CI: tests on Linux x86_64 / arm64, macOS and Windows with default features and `ffi`, the example and benches compile; clippy pedantic + nursery for default and `ffi,python`; MSRV job; rustdoc `-D warnings`; docs lint on three OS; `scripts/preflight.sh` runs the same commands (`--quick` runs `cargo test --lib`)
- clippy `pedantic` and `nursery` enabled in `[lints.clippy]`; `ffi` uses `let … else` for the UTF-8 checks and `alice_text_version` is a `const fn`
- `rust-version = "1.87"` (measured: 1.86 is rejected by `alice-zip`)
- `pyo3` 0.22 → 0.29 (`allow_threads` → `detach`); the Python module API is unchanged
- `PatternType` is now `#[repr(u8)]` with explicit discriminants; `PatternType::to_tag` / `from_tag` / `ALL` are the single source for the wire tag
- `tuned_pattern_learner::PatternType` is a re-export of `pattern_learner::PatternType` (the duplicated enum and its `as_u8` / `from_u8` are removed; `TunedPatternType` alias unchanged)
- `LICENSE-MIT`: copyright year range is `2025-2026`

### Removed
- **Breaking:** the `voice` and `search` features and the `voice_bridge` / `search_bridge` modules. The speech encoding hints (`SpeechHints`, `VoiceMode`, `analyze_for_speech`, `compress_transcript`, `codec_config_from_hints`) are in ALICE-Voice's `text` feature, and the search with context windows (`CompressedSearchIndex::search` / `search_count`) in ALICE-Search's `text` feature; both depend on this crate. `search` had not compiled (ALICE-Search without default features builds no `std`, and `search_bridge` called `ALICEText::new` without its mode)
- `.github/stub-siblings.sh` and the CI steps that ran it: no dependency is a path sibling any more
- **Breaking (2.0.0):** the `font` feature and `font_bridge` module (character sets and text shaping with ALICE-Font). The bridge now lives on the ALICE-Font side, which depends on this crate, so `alice-text` no longer has a path dependency on it. The other feature flags and the compression API are unchanged.
- unused dependencies `log` and `bytemuck`

### Fixed
- 試験 `scripts/test_tests_ran_evidence.py` が Windows で走らなかった: 偽の試験 command と binary を shell script でなく実行中の Python で動かし、Windows では binary を `.cmd` から起動する (assert は不変、ALICE-Law の写しと同じ bytes)
- `ALICEText::new(mode)` は mode を読み捨てていた (`compress(text, EncodingMode::NGram)` も Python の `PyALICEText("ngram")` も pattern と同じ bytes を出していた) `NGram` は n-gram の `ExceptionEncoder` で v1 の container (mode byte 1) を書く `Pattern` の出力は変わらない 修正前に書いた stream (どちらの mode を指定したものも v2) は今までどおり復元できる (`tests/mode_routing.rs` に修正前の出力を golden として置く) `NGram` を指定していた利用側は出力の bytes が変わる (復元は `decompress` が自動で判別する)
- Python の `PyALICEText(mode)` は未知の mode を黙って pattern にしていた `ValueError` を返す
- Zstd streams were decoded without a size limit, so a frame of a few kilobytes could expand to gigabytes (format v2, v3 and dialogue / localization tables). The v3 writer now records each column's decompressed size in `uncompressed_size` (it wrote 0 before) and the reader decodes no further than that size and rejects a column that expands to any other size; streams without a recorded size (v2, dialogue tables, v3 columns with `uncompressed_size == 0` from earlier versions) are limited to 256 MiB. The format version is unchanged and earlier files remain readable. **Behavior change:** `compress` / `compress_table` / `compress_localization` return `EncodingError` when the serialized payload of one call exceeds 256 MiB, instead of writing a stream that the reader would refuse
- compression was not lossless for values whose spelling is not the canonical form of the parsed value (found by `fuzz_roundtrip`: `":03"` came back as `":3"`); the typed columns stored only the value, so `007`, `00`, `1.050`, `1.0`, `000.25`, integers beyond `f64` precision, `WARNING`, upper-case UUIDs, non-canonical IPv6 forms, times such as `03:04:05.1` / `03:04:05.000`, timestamps with fractional seconds, and timestamps whose form or offset differs from the first one (a later offset also shifted earlier timestamps) were rewritten, and an IPv4 address with leading zeros became `0.0.0.0`. A value now goes into a typed column only when it formats back to exactly the matched text; otherwise it is stored as a string (the existing `others` / raw timestamp / raw date / raw time columns, so files stay readable by earlier versions). **Behavior change:** v3 queries on `numbers` / `log_levels` / `ipv4` no longer see the non-canonical spellings (for example `log_levels=WARN` does not match `WARNING`), because those are now stored as strings
- `decompress_v3` / `FormatV3Writer::read_columns` allocated the compressed size declared in a column entry before reading it, so an input of 89 bytes could request about 1.75 GB (found by `fuzz_decompress_v3`); a column whose offset + size lies past the end of the input now returns `DecompressionError` before any allocation. Files written by `FormatV3Writer` are unaffected (their last column ends exactly at the end of the file)
- dialogue / localization table decoders: the length check is written without `16 + len`, which could overflow on 32-bit targets
- `cargo bench` did not compile: the bench profile inherited `panic = "abort"` from the release profile while the bench target is built with unwinding; `[profile.bench] panic = "unwind"` builds the dependencies of benches with unwinding (cargo prints that the setting is ignored for the bench target itself)
- `.cargo/config.toml` から `target-cpu=native` を外した (`[build]` と `[target.*]` 3 つの計 4 箇所) CI runner の CPU 世代に依存して rustc 自身が SIGILL で落ちるため (2026-09-28 に ALICE-LLM の rustdoc job で実測、run 36431060432) commit と無関係に red / green が揺れる native が要るのは bench だけなので、local の opt-in を `RUSTFLAGS="-C target-cpu=native" cargo bench` と `cargo bench --config 'build.rustflags=["-C","target-cpu=native"]'` の 2 経路に集約 (README / README_JP に記載) `.cargo/config.local.toml` は cargo が自動では読まないので使えない (2026-09-29 実測) 同じ方針を ALICE-LLM / ALICE-View と揃えた
- Exception decoder rejected nothing: any pattern tag outside `0..=12` was silently decoded as `Custom`; it now returns `ALICETextError::InvalidPatternTag(u8)`
- Encoder / decoder / tuned learner each carried a hand-copied tag table (4 copies); replaced by the single mapping above, guarded by exhaustive round-trip tests (13 variants, tags 13..=255 rejected)

### Security
- serde / serde_core / serde_derive を 1.0.229 から 1.0.230 へ (1.0.229 が取り下げられた、Cargo.lock 2 個、他の依存は動かしていない)
- serde_json を 1.0.154 から 1.0.157 へ (RUSTSEC-2026-0649 / RUSTSEC-2026-0650、Cargo.lock 2 個、他の依存は動かしていない)
- format v3 の 1 つの file の列は合わせて 1 GiB (`V3_FILE_LIMIT`、1 回の展開の上限の 4 倍) までを受ける 記録された長さの和が上限を超える file は展開の前に拒み (列の範囲が入力に収まるかを先に確かめる)、長さを記録しない以前の版の列は残りの上限の内で展開する 呼び出し側の上限は `decompress_v3_with_limit` / `FormatV3Writer::decompress_with_limit` で渡す 書き手も合計がその上限を超える text を書かない 以前は列ごとの上限だけで、C 列の file は合わせて C × 256 MiB を要求できた
- format v3 の列が記録する展開後の長さ (入力から来る値、最大 4 GiB) は 256 MiB (1 回の展開の上限、記録の無い stream と同じ) までを受け、超える記録は展開の前に拒む 書き手もその上限を超える列を書かない (この版が書いた file は必ず読める) 以前は記録の長さだけが上限だった 試験 `tests/expansion_limits.rs` と `format_v3` の単体試験 (読み手 / 書き手の上限を外すと各 1 本が red)
- `deny.toml` の許可に BSD-2-Clause を足した (`zstd-sys` 2.1.3 = 同梱の zstd 1.5.7 が "BSD-3-Clause AND BSD-2-Clause" を宣言、lock を持たない CI の解決が新しい版を取って cargo-deny が拒んだ)
- v1 (LZMA) の読み手は header が示す長さまでしか展開しない: direct は `original_length` ちょうど (超える展開は途中で止め、足りない payload も拒む)、pattern は `8 + 2 * original_length + 24 * exception_count` まで header の値は入力から来るので、decoder 自身の上限 (既定 256 MiB = この crate の 1 回の展開の上限、`ExceptionDecoder::with_max_output` で変える) を超える宣言は展開の前に拒む 以前は上限なしに展開した (小さな file が任意の大きさに伸びた) 展開は ALICE-Zip 0.12 の上限付き `compression::lzma_decompress` (依存 alice-zip を 0.12、feature `lzma`) 試験 `tests/v1_expansion_limits.rs` (上限を外すと bomb の 2 本、ちょうどの検査を外すと短い payload の 1 本が red)
- 依存 `zstd` の要求を `0.13` から `0.14.3` に上げた (RUSTSEC-2026-0391: zstd 0.13.3 は reuse した context に中断した stream の data が残る、修正は 0.14.3 / RUSTSEC-2026-0398: zstd 0.13 系が引く zstd-safe 7.3.0 は `Seekable::decompress` が容量を超えた長さを設定する、修正は 8.2.0) この crate が使う `encode_all` / `stream::read::Decoder` の API は変わらず、試験は全件そのまま通る
- `pyo3` 0.29 includes the fixes for RUSTSEC-2025-0020 and RUSTSEC-2026-0177 (`python` feature); RUSTSEC-2025-0141 (bincode 1.x unmaintained) is listed in `deny.toml` because bincode 1.x encodes the stored v2 / v3 formats

## [1.0.1] - 2026-03-04

### Added
- `ffi` — 20 `extern "C"` FFI functions (compress, decompress, tuned, stats, entropy, dialogue)
- Unity C# bindings (`bindings/unity/AliceText.cs`) — 20 DllImport + Compressor/DialogueTable classes
- UE5 C++ header (`bindings/ue5/AliceText.h`) — 20 extern C + RAII FCompressor/FDialogueTable wrappers

### Fixed
- `cargo fmt` trailing whitespace in multiple source files

## [1.0.0] - 2026-02-23

### Added
- `exception_encoder` — Predictive coding exception-based encoder
- `exception_decoder` — Exception stream decoder
- `arithmetic_coder` — Arithmetic encoder/decoder for entropy coding
- `entropy_estimator` — Shannon entropy and compression estimator
- `pattern_learner` — Regex-based structured pattern extraction (IP, UUID, timestamp, etc.)
- `columnar_encoder` — Columnar encoding with delta-encoded timestamps and binary IP/UUID
- `tuned_compressor` — Zstd + columnar pipeline (v2 format)
- `tuned_pattern_learner` — Optimized pattern learner with SmallVec
- `format_v3` — Column-oriented compressed format with partial decompression
- `query_engine` — SQL-like query engine over compressed v3 files (mmap + Rayon)
- `dialogue` — Game dialogue compression, delta tables, ruby annotations, localization
- Feature flags: `python`, `ml`, `voice`, `search`, `font`
- PyO3 Python bindings (feature-gated: `python`)
- mimalloc global allocator
- 168 unit tests + 1 doc-test
