//! 書記素クラスタの境界 (Unicode 16.0.0、UAX #29 Extended Grapheme Clusters の既定規則 GB1-GB999)
//!
//! [`boundaries`] は文の書記素クラスタの境界を byte offset で返し (両端を含む、空文なら空)、[`clusters`] は
//! 境界の間の部分文字列を順に返す 表は `data/ucd/16.0.0/grapheme-break/` の `GraphemeBreakProperty` と
//! `DerivedCoreProperties` (`Indic_Conjunct_Break`、`GB9c`)、`word-break/emoji-data` (`Extended_Pictographic`、`GB11`)
//! から `scripts/gen_unicode_tables.py` が生成し ([`GRAPHEME_BREAK_SEMANTICS_ID`] に版と data の hash)、OS の
//! 表には依らない 適合性は Consortium の `GraphemeBreakTest.txt` の全行で試験する (`tests/grapheme_break.rs`)
//!
//! Author: Moroya Sakamoto

pub use crate::unicode_tables::GRAPHEME_BREAK_SEMANTICS_ID;
use crate::unicode_tables::{
    Gcb, Incb, EXTENDED_PICTOGRAPHIC, GRAPHEME_BREAK, INDIC_CONJUNCT_BREAK,
};

fn lookup<T: Copy>(table: &[(u32, u32, T)], cp: u32) -> Option<T> {
    table
        .binary_search_by(|&(first, last, _)| {
            if last < cp {
                core::cmp::Ordering::Less
            } else if first > cp {
                core::cmp::Ordering::Greater
            } else {
                core::cmp::Ordering::Equal
            }
        })
        .ok()
        .map(|i| table[i].2)
}

fn gcb(c: char) -> Gcb {
    lookup(GRAPHEME_BREAK, c as u32).unwrap_or(Gcb::Other)
}

fn incb(c: char) -> Incb {
    lookup(INDIC_CONJUNCT_BREAK, c as u32).unwrap_or(Incb::None)
}

fn extended_pictographic(c: char) -> bool {
    let cp = c as u32;
    EXTENDED_PICTOGRAPHIC
        .binary_search_by(|&(first, last)| {
            if last < cp {
                core::cmp::Ordering::Less
            } else if first > cp {
                core::cmp::Ordering::Greater
            } else {
                core::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

const fn control(p: Gcb) -> bool {
    matches!(p, Gcb::Control | Gcb::Cr | Gcb::Lf)
}

/// The byte offsets of the grapheme cluster boundaries of `text`, ascending, both ends included (none for an
/// empty text)
#[must_use]
pub fn boundaries(text: &str) -> Vec<usize> {
    let mut chars = text.char_indices();
    let Some((_, first)) = chars.next() else {
        return Vec::new();
    };
    let mut out = vec![0];
    let mut a = gcb(first);
    // GB9c: inside `Consonant [Extend Linker]*`, and whether a Linker has been seen since the Consonant
    let mut conjunct = incb(first) == Incb::Consonant;
    let mut linker = false;
    // GB11: inside `ExtPict Extend*`, and whether the last char is the ZWJ that follows it
    let mut pict = extended_pictographic(first);
    let mut pict_zwj = false;
    // GB12 / GB13: the number of Regional_Indicators immediately before (in this run)
    let mut ri = usize::from(a == Gcb::RegionalIndicator);
    for (i, c) in chars {
        let b = gcb(c);
        let ib = incb(c);
        let no_break = if a == Gcb::Cr && b == Gcb::Lf {
            true // GB3
        } else if control(a) || control(b) {
            false // GB4, GB5
        } else {
            // GB6, GB7, GB8 (Hangul syllables)
            (a == Gcb::L && matches!(b, Gcb::L | Gcb::V | Gcb::Lv | Gcb::Lvt))
                || (matches!(a, Gcb::Lv | Gcb::V) && matches!(b, Gcb::V | Gcb::T))
                || (matches!(a, Gcb::Lvt | Gcb::T) && b == Gcb::T)
                // GB9, GB9a, GB9b
                || matches!(b, Gcb::Extend | Gcb::Zwj | Gcb::SpacingMark)
                || a == Gcb::Prepend
                // GB9c
                || (conjunct && linker && ib == Incb::Consonant)
                // GB11
                || (pict_zwj && extended_pictographic(c))
                // GB12, GB13
                || (a == Gcb::RegionalIndicator && b == Gcb::RegionalIndicator && ri % 2 == 1)
        };
        if !no_break {
            out.push(i);
        }
        // the states after `c`
        let pict_before = pict;
        match ib {
            Incb::Consonant => {
                conjunct = true;
                linker = false;
            }
            Incb::Linker if conjunct => linker = true,
            Incb::Extend if conjunct => {}
            _ => conjunct = false,
        }
        pict_zwj = pict_before && b == Gcb::Zwj;
        pict = extended_pictographic(c) || (pict_before && b == Gcb::Extend);
        ri = if b == Gcb::RegionalIndicator {
            ri + 1
        } else {
            0
        };
        a = b;
    }
    out.push(text.len());
    out
}

/// The grapheme clusters of `text`, in order (the text between consecutive [`boundaries`])
pub fn clusters(text: &str) -> impl Iterator<Item = &str> {
    let b = boundaries(text);
    let n = b.len().saturating_sub(1);
    (0..n).map(move |k| &text[b[k]..b[k + 1]])
}
