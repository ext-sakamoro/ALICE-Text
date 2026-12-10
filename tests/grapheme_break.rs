//! Unicode 16.0.0 extended grapheme clusters (UAX #29) against the Consortium's GraphemeBreakTest.txt (checked in
//! under data/ucd/16.0.0/grapheme-break/, hashes in its SHA256SUMS): every line's boundaries, and a semantics id
//! that names the Unicode version and the grapheme-break data.

use alice_text::grapheme_break::{boundaries, clusters, GRAPHEME_BREAK_SEMANTICS_ID};

const GRAPHEME_BREAK_TEST: &str =
    include_str!("../data/ucd/16.0.0/grapheme-break/GraphemeBreakTest.txt");

#[test]
fn the_data_is_unicode_16_0_0() {
    assert!(GRAPHEME_BREAK_TEST.starts_with("# GraphemeBreakTest-16.0.0.txt"));
}

#[test]
fn every_line_of_grapheme_break_test_holds() {
    let mut lines = 0usize;
    let mut failures = Vec::new();
    for line in GRAPHEME_BREAK_TEST.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        // ÷ = a boundary, × = none, between the code points (and at both ends)
        let mut text = String::new();
        let mut want = Vec::new();
        for tok in line.split_whitespace() {
            match tok {
                "÷" => want.push(text.len()),
                "×" => {}
                hex => text.push(char::from_u32(u32::from_str_radix(hex, 16).unwrap()).unwrap()),
            }
        }
        lines += 1;
        let got = boundaries(&text);
        if got != want {
            let cps: Vec<String> = text.chars().map(|c| format!("{:04X}", c as u32)).collect();
            failures.push(format!("{}: got {got:?}, want {want:?}", cps.join(" ")));
        }
    }
    // the 16.0.0 file has 1093 test lines; zero (or a truncated file) compared is a failure
    assert_eq!(lines, 1093, "test lines read");
    assert!(
        failures.is_empty(),
        "{} of {lines} failing:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn clusters_are_the_text_between_boundaries() {
    assert!(boundaries("").is_empty());
    assert_eq!(clusters("").count(), 0);
    // halfwidth katakana KA + halfwidth voiced mark (Grapheme_Extend by Other_Grapheme_Extend): one cluster
    assert_eq!(
        clusters("\u{FF76}\u{FF9E}").collect::<Vec<_>>(),
        ["\u{FF76}\u{FF9E}"]
    );
    // KA + combining voiced mark: one cluster; an ideograph + a variation selector: one cluster
    assert_eq!(
        clusters("\u{304B}\u{3099}\u{845B}\u{E0100}a").collect::<Vec<_>>(),
        ["\u{304B}\u{3099}", "\u{845B}\u{E0100}", "a"]
    );
    // a ZWJ family sequence (GB11) is one cluster, a pair of regional indicators (GB12) is one flag
    assert_eq!(
        clusters("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{1F1EF}\u{1F1F5}\u{1F1FA}").count(),
        3
    );
    // CR LF stays together (GB3); a control stands alone (GB4 / GB5)
    assert_eq!(
        clusters("a\r\nb\u{0001}").collect::<Vec<_>>(),
        ["a", "\r\n", "b", "\u{0001}"]
    );
}

#[test]
fn the_semantics_id_names_the_unicode_version_and_the_grapheme_break_data() {
    // hashlib.sha256 of "alice-text grapheme break v1\nunicode 16.0.0\n" + data/ucd/16.0.0/grapheme-break/SHA256SUMS
    //   + the emoji-data.txt line of data/ucd/16.0.0/word-break/SHA256SUMS (GB11 reads that file)
    const ID_HEX: &str = "21022f9d19be7c2368817bdfe58a296df402df96225572ccc07950ee203cebaa";
    let sums = include_str!("../data/ucd/16.0.0/grapheme-break/SHA256SUMS");
    assert_eq!(sums.lines().count(), 3, "{sums}");
    let want: Vec<u8> = (0..64)
        .step_by(2)
        .map(|i| u8::from_str_radix(&ID_HEX[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(GRAPHEME_BREAK_SEMANTICS_ID.to_vec(), want);
}
