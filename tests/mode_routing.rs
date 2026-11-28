//! `ALICEText` honours its `EncodingMode`: `Pattern` writes the tuned v2 container, `NGram` the n-gram
//! encoder's v1 container (mode byte 1), and streams written before the mode was honoured still decode.
//!
//! The pre-fix goldens below were produced by the release before this change, where `ALICEText::new`
//! discarded the mode: both requested modes wrote the same v2 bytes.

use alice_text::{ALICEText, EncodingMode, ExceptionEncoder, TunedCompressor};

fn log_text() -> String {
    TEXT_LOG.repeat(4)
}

const TEXT_LOG: &str = "2026-11-28 12:00:01 INFO request id=42 path=/api/v1/items status=200\n";
const TEXT_PROSE: &str = "The quick brown fox jumps over the lazy dog. The dog sleeps.";
const TEXT_JA: &str = "日本語のテキスト、句読点と漢字かなカナ。";

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn cases() -> Vec<(String, &'static str, &'static str)> {
    vec![
        (log_text(), "414c494345545854020014010000000000000100000014000000280000000000000028b52ffd60e70245070054072800010020010c726571756573742069643d0206706174680308737461747573040a05060708090a0b0c0d0e0f10111213140002000701020307030203070502030701323032362d31312d32382031323a30303a303101e8cd0622a201010202020208454069402f6170692f76312f6974656d73003da0b1c819243586edd082a91ae7b08820b2d48210bf3b58b3b0e920d6eb247b626802c1b75872cc16c1120907f8515e0b026ac083c25478b36791368a368f90216d27d27c23bc64608c08b1dca44517bed440431fba74739030eba2e7d7f0ecde1e6184d826f3b5b14450c3436e7f507c", "414c494345545854020014010000000000000100000014000000280000000000000028b52ffd60e70245070054072800010020010c726571756573742069643d0206706174680308737461747573040a05060708090a0b0c0d0e0f10111213140002000701020307030203070502030701323032362d31312d32382031323a30303a303101e8cd0622a201010202020208454069402f6170692f76312f6974656d73003da0b1c819243586edd082a91ae7b08820b2d48210bf3b58b3b0e920d6eb247b626802c1b75872cc16c1120907f8515e0b026ac083c25478b36791368a368f90216d27d27c23bc64608c08b1dca44517bed440431fba74739030eba2e7d7f0ecde1e6184d826f3b5b14450c3436e7f507c"),
        (TEXT_PROSE.to_string(), "414c49434554585402003c000000000000000100000000000000010000000000000028b52ffd20e45d0200c40301003c54686520717569636b2062726f776e20666f78206a756d7073206f76657220746865206c617a7920646f672e20646f6720736c656570732e000400101ca54265cb4a161bc002", "414c49434554585402003c000000000000000100000000000000010000000000000028b52ffd20e45d0200c40301003c54686520717569636b2062726f776e20666f78206a756d7073206f76657220746865206c617a7920646f672e20646f6720736c656570732e000400101ca54265cb4a161bc002"),
        (TEXT_JA.to_string(), "414c49434554585402003c000000000000000100000000000000010000000000000028b52ffd20e4650200040401003ce697a5e69cace8aa9ee381aee38386e382ade382b9e38388e38081e58fa5e8aaade782b9e381a8e6bca2e5ad97e3818be381aae382abe3838ae380820003000dc15158c96c036d", "414c49434554585402003c000000000000000100000000000000010000000000000028b52ffd20e4650200040401003ce697a5e69cace8aa9ee381aee38386e382ade382b9e38388e38081e58fa5e8aaade782b9e381a8e6bca2e5ad97e3818be381aae382abe3838ae380820003000dc15158c96c036d"),
    ]
}

#[test]
fn streams_written_before_the_fix_still_decode() {
    let alice = ALICEText::default();
    for (text, pattern_hex, ngram_hex) in cases() {
        assert_eq!(alice.decompress(&hex(pattern_hex)).unwrap(), text);
        assert_eq!(alice.decompress(&hex(ngram_hex)).unwrap(), text);
    }
}

#[test]
fn pattern_output_is_unchanged_and_is_the_tuned_compressor() {
    for (text, pattern_hex, _) in cases() {
        let out = ALICEText::new(EncodingMode::Pattern)
            .compress(&text)
            .unwrap();
        assert_eq!(out, hex(pattern_hex), "pattern bytes moved");
        assert_eq!(
            out,
            TunedCompressor::default_balanced().compress(&text).unwrap()
        );
    }
}

#[test]
fn ngram_output_is_the_ngram_encoder_in_the_v1_container() {
    for (text, pattern_hex, _) in cases() {
        let out = ALICEText::new(EncodingMode::NGram).compress(&text).unwrap();
        assert_eq!(
            out,
            ExceptionEncoder::new(EncodingMode::NGram)
                .encode_to_bytes(&text)
                .unwrap()
        );
        assert_eq!(&out[0..8], b"ALICETXT");
        assert_eq!(out[8], 1, "v1 container");
        assert_eq!(out[10], 1, "mode byte: n-gram");
        assert_ne!(
            out,
            hex(pattern_hex),
            "n-gram must not write the pattern bytes"
        );
        assert_eq!(ALICEText::default().decompress(&out).unwrap(), text);
    }
}

#[test]
fn the_convenience_functions_follow_the_mode() {
    let text = log_text();
    let p = alice_text::compress(&text, EncodingMode::Pattern).unwrap();
    let n = alice_text::compress(&text, EncodingMode::NGram).unwrap();
    assert_ne!(p, n);
    assert_eq!(alice_text::decompress(&p).unwrap(), text);
    assert_eq!(alice_text::decompress(&n).unwrap(), text);
}
