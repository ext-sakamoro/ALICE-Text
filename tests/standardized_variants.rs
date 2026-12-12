//! CJK compatibility ideographs to standardized variation sequences (Unicode 16.0.0 §23.4), against the UCD files
//! checked in under data/ucd/16.0.0/: the test reads StandardizedVariants.txt and UnicodeData.txt itself (not the
//! generated table), checks every compatibility line, checks that the two files agree with each other, and checks
//! that every other scalar value is left as it is.

use std::collections::BTreeMap;

use alice_text::grapheme_break::clusters;
use alice_text::standardized_variants::{
    compat_svs_len, compat_svs_of, compat_to_svs, is_variation_selector, COMPAT_SVS_SEMANTICS_ID,
};
use alice_text::to_nfc;

const VARIANTS: &str = include_str!("../data/ucd/16.0.0/variants/StandardizedVariants.txt");
const UNICODE_DATA: &str = include_str!("../data/ucd/16.0.0/UnicodeData.txt");
const PREFIX: &str = "CJK COMPATIBILITY IDEOGRAPH-";
/// the number of compatibility lines in the 16.0.0 file
const LINES: usize = 1002;

/// compat → (base, selector), read from StandardizedVariants.txt by this test
fn variants() -> BTreeMap<char, (char, char)> {
    let mut out = BTreeMap::new();
    for line in VARIANTS.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let Some(compat) = fields[1].strip_prefix(PREFIX) else {
            continue;
        };
        let cp = |h: &str| char::from_u32(u32::from_str_radix(h, 16).unwrap()).unwrap();
        let seq: Vec<char> = fields[0].split_whitespace().map(cp).collect();
        assert_eq!(seq.len(), 2, "{line}");
        assert!(
            out.insert(cp(compat), (seq[0], seq[1])).is_none(),
            "{line} twice"
        );
    }
    out
}

/// the code points in the two CJK compatibility ideograph blocks whose decomposition is a canonical singleton
fn singletons() -> BTreeMap<char, char> {
    let mut out = BTreeMap::new();
    for line in UNICODE_DATA.lines() {
        let f: Vec<&str> = line.split(';').collect();
        let cp = u32::from_str_radix(f[0], 16).unwrap();
        let in_blocks = (0xF900..=0xFAFF).contains(&cp) || (0x2F800..=0x2FA1F).contains(&cp);
        let d: Vec<&str> = f[5].split_whitespace().collect();
        if in_blocks && d.len() == 1 && !d[0].starts_with('<') {
            let c = |v: u32| char::from_u32(v).unwrap();
            out.insert(c(cp), c(u32::from_str_radix(d[0], 16).unwrap()));
        }
    }
    out
}

#[test]
fn the_data_is_unicode_16_0_0() {
    assert!(VARIANTS.starts_with("# StandardizedVariants-16.0.0.txt"));
}

#[test]
fn every_compatibility_line_maps_to_its_sequence() {
    let v = variants();
    // zero (or a truncated file) read is a failure
    assert_eq!(v.len(), LINES, "compatibility lines read");
    assert_eq!(compat_svs_len(), LINES, "table rows");
    let mut failures = Vec::new();
    for (&compat, &(base, selector)) in &v {
        let want: String = [base, selector].iter().collect();
        if compat_svs_of(compat) != Some((base, selector))
            || compat_to_svs(&compat.to_string()) != want
        {
            failures.push(format!("{:04X}", compat as u32));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {LINES}: {failures:?}",
        failures.len()
    );
}

#[test]
fn the_two_ucd_files_agree() {
    // every compatibility line is a canonical singleton of the blocks and its base is that singleton, and no
    // singleton of the blocks is missing from the file (two files the code under test does not read here)
    let v = variants();
    let s = singletons();
    assert_eq!(s.len(), LINES, "singletons read");
    let bases: BTreeMap<char, char> = v.iter().map(|(&c, &(b, _))| (c, b)).collect();
    assert_eq!(bases, s);
}

#[test]
fn every_other_scalar_value_is_left_as_it_is() {
    let v = variants();
    let (mut unchanged, mut wrong) = (0usize, Vec::new());
    for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
        if v.contains_key(&c) {
            continue;
        }
        let s = c.to_string();
        if compat_svs_of(c).is_none() && compat_to_svs(&s) == s {
            unchanged += 1;
        } else {
            wrong.push(format!("{:04X}", c as u32));
        }
    }
    assert!(wrong.is_empty(), "mapped but not listed: {wrong:?}");
    // 1,112,064 scalar values minus the listed ones
    assert_eq!(unchanged, 1_112_064 - LINES);
}

#[test]
fn nfc_keeps_the_sequence() {
    let v = variants();
    let mut kept = 0usize;
    for (&compat, &(base, selector)) in &v {
        let want: String = [base, selector].iter().collect();
        // plain NFC folds the compatibility ideograph into its base and the variant is lost
        assert_eq!(to_nfc(&compat.to_string()), base.to_string());
        assert_eq!(to_nfc(&compat_to_svs(&compat.to_string())), want);
        kept += 1;
    }
    assert_eq!(kept, LINES);
    // in running text, around other characters (神 U+FA19 between kana)
    assert_eq!(
        to_nfc(&compat_to_svs("か\u{FA19}さま")),
        "か\u{795E}\u{FE00}さま"
    );
}

#[test]
fn semantics_id_pins_the_version_and_data() {
    // SHA-256 of "alice-text compat svs v1\nunicode 16.0.0\n" + variants/SHA256SUMS
    const ID_HEX: &str = "f9c78063be7264326aba4df8cea4b05e4d75c16ce6837b2c6b164c0534bf4dd8";
    let sums = include_str!("../data/ucd/16.0.0/variants/SHA256SUMS");
    assert_eq!(sums.lines().count(), 1, "{sums}");
    let want: Vec<u8> = (0..64)
        .step_by(2)
        .map(|i| u8::from_str_radix(&ID_HEX[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(COMPAT_SVS_SEMANTICS_ID.to_vec(), want);
}

#[test]
fn every_sequence_is_one_grapheme_cluster_after_nfc() {
    let v = variants();
    let mut one = 0usize;
    for (&compat, &(base, selector)) in &v {
        let want: String = [base, selector].iter().collect();
        let drawn = to_nfc(&compat_to_svs(&compat.to_string()));
        let got: Vec<&str> = clusters(&drawn).collect();
        assert_eq!(got, vec![want.as_str()], "{:04X}", compat as u32);
        one += 1;
    }
    assert_eq!(one, LINES);
}

#[test]
fn a_typed_selector_replaces_the_standardized_one() {
    // expected output written by hand from the 16.0.0 line `795E FE00; CJK COMPATIBILITY IDEOGRAPH-FA19;`
    assert_eq!(compat_to_svs("\u{FA19}"), "\u{795E}\u{FE00}");
    assert_eq!(compat_to_svs("\u{FA19}\u{FE00}"), "\u{795E}\u{FE00}");
    assert_eq!(compat_to_svs("\u{FA19}\u{E0100}"), "\u{795E}\u{E0100}");
    assert_eq!(compat_to_svs("\u{FA19}\u{FE01}"), "\u{795E}\u{FE01}");
    // a selector after a character that is not a compatibility ideograph is left as typed
    assert_eq!(compat_to_svs("\u{845B}\u{E0100}"), "\u{845B}\u{E0100}");
    // a compatibility ideograph followed by another compatibility ideograph: each gets its own sequence
    assert_eq!(
        compat_to_svs("\u{FA19}\u{FA19}"),
        "\u{795E}\u{FE00}\u{795E}\u{FE00}"
    );
    // and the typed sequence stays one cluster through NFC
    let drawn = to_nfc(&compat_to_svs("\u{FA19}\u{E0100}"));
    assert_eq!(
        clusters(&drawn).collect::<Vec<_>>(),
        vec!["\u{795E}\u{E0100}"]
    );
}

#[test]
fn variation_selectors_are_the_two_ranges() {
    let n = (0..=0x10_FFFF)
        .filter_map(char::from_u32)
        .filter(|&c| is_variation_selector(c))
        .count();
    // VS1-VS16 and VS17-VS256
    assert_eq!(n, 16 + 240);
    assert!(is_variation_selector('\u{FE00}') && is_variation_selector('\u{E01EF}'));
    assert!(!is_variation_selector('\u{FDFF}') && !is_variation_selector('\u{FE10}'));
    assert!(!is_variation_selector('\u{E00FF}') && !is_variation_selector('\u{E01F0}'));
}
