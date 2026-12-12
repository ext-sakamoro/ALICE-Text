//! CJK 互換漢字を標準化された異体字の並びに置き換える (Unicode 16.0.0 §23.4、`StandardizedVariants.txt`)
//!
//! CJK 互換漢字 (例: 神 U+FA19) は正規分解が 1 字の統合漢字 (神 U+795E) なので、NFC を通すと互換漢字の字形が
//! 黙って失われる Unicode はその字形を「統合漢字 + 異体字セレクタ」の並び (神 U+795E U+FE00) として定めている
//! [`compat_to_svs`] は NFC の前に互換漢字をこの並びに置き換え、NFC はそれを変えない (基底は分解されず、
//! セレクタの結合クラスは 0) 表は `data/ucd/16.0.0/variants/StandardizedVariants.txt` から
//! `scripts/gen_unicode_tables.py` が生成し ([`COMPAT_SVS_SEMANTICS_ID`] に版と data の hash)、OS の表には依らない
//! 試験は UCD の 2 つの file を試験自身が読んで突き合わせる (`tests/standardized_variants.rs`)
//!
//! 表示のための変換で、送る・保存する文字列そのものは変えない (呼び出し側が描く前に通す)
//!
//! Author: Moroya Sakamoto

use crate::unicode_tables::COMPAT_SVS;
pub use crate::unicode_tables::COMPAT_SVS_SEMANTICS_ID;

/// `c` が CJK 互換漢字なら、その標準化された異体字の並び (基底, 異体字セレクタ)
#[must_use]
pub fn compat_svs_of(c: char) -> Option<(char, char)> {
    let cp = c as u32;
    let i = COMPAT_SVS
        .binary_search_by_key(&cp, |&(compat, _, _)| compat)
        .ok()?;
    let (_, base, selector) = COMPAT_SVS[i];
    // the table holds scalar values only (the generator reads them from the UCD)
    Some((char::from_u32(base)?, char::from_u32(selector)?))
}

/// 文の CJK 互換漢字を、それぞれの標準化された異体字の並びに置き換える (それ以外の字はそのまま)
#[must_use]
pub fn compat_to_svs(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match compat_svs_of(c) {
            Some((base, selector)) => {
                out.push(base);
                out.push(selector);
            }
            None => out.push(c),
        }
    }
    out
}

/// 表の行数 (CJK 互換漢字の数)
#[must_use]
pub fn compat_svs_len() -> usize {
    COMPAT_SVS.len()
}
