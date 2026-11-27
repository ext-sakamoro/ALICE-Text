//! The golden of every date and time reading and rendering this crate does
//! (`TimestampColumn`, the date and time columns, the query timestamps), over a
//! corpus that covers each accepted form and its edges: one-digit fields, the
//! last valid and first invalid day of a month, leap years, hour 24, minute and
//! second 60, fractions of 0 to 10 digits, `Z` / `z` and offsets from −23:59 to
//! +23:59 with and without the colon, and dates before 1970 and after 9999.
//!
//! The fixture `tests/fixtures/time_text/golden.tsv` was written by the chrono
//! implementation (main 28de466) with `ALICE_TEXT_WRITE_TIME_GOLDEN=1`; any
//! later implementation must give every line byte for byte, so the stored
//! payloads (deltas, base offset, cached form, raw strings, epoch days,
//! milliseconds of the day) cannot move.

use crate::columnar_encoder::{
    format_date_from_days, format_time_from_ms, parse_date_to_days, parse_time_to_ms,
    TimestampColumn,
};
use crate::query_engine::parse_query_timestamp_ms;

const FIXTURE: &str = "tests/fixtures/time_text/golden.tsv";

fn corpus() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let dates = [
        "2024-01-15",
        "2024-1-5",
        "2024-02-29",
        "2023-02-29",
        "2024-02-30",
        "2024-04-31",
        "2024-12-31",
        "2024-13-01",
        "2024-00-10",
        "2024-01-00",
        "1970-01-01",
        "1969-12-31",
        "1900-03-01",
        "0001-01-01",
        "9999-12-31",
        "10000-01-01",
        "+12024-01-01",
        "-0001-01-01",
        "2024/01/15",
        "15-01-2024",
        "15/01/2024",
        "2024-01-15 ",
        " 2024-01-15",
        "2024-01",
        "24-01-15",
        "2024-001-15",
        "2024- 01-15",
        "2024-01- 15",
        "2024 -01-15",
        "2024-01-1 5",
        "+262143-12-31",
        "+262144-01-01",
        "-262144-01-01",
        "-262145-12-31",
        "+999999-01-01",
        "-999999-01-01",
        "+0-01-01",
        "0-01-01",
        "+2024-01-15",
    ];
    let times = [
        "10:30:45",
        "00:00:00",
        "23:59:59",
        "23:59:60",
        "24:00:00",
        "1:2:3",
        "10:30",
        "10:60:00",
        "10:30:45.1",
        "10:30:45.123",
        "10:30:45.123456",
        "10:30:45.123456789",
        "10:30:45.1234567891",
        "10:30:45.",
        "10:30:45.000",
        "10:30:45.5",
        "10:30:045",
    ];
    let zones = [
        "", "Z", "z", "+09:00", "-05:30", "+0900", "-0530", "+00:00", "-00:00", "+23:59", "-23:59",
        "+24:00", "+09", "+9:00", "UTC", " +09:00",
    ];
    for d in dates {
        out.push(d.to_string());
    }
    for t in times {
        out.push(t.to_string());
    }
    for d in [
        "2024-01-15",
        "1969-12-31",
        "2024-02-29",
        "2023-02-29",
        "9999-12-31",
        "2024-1-5",
    ] {
        for sep in [" ", "T", "t", "  "] {
            for t in times {
                for z in zones {
                    out.push(format!("{d}{sep}{t}{z}"));
                }
            }
        }
    }
    for s in [
        "",
        "garbage",
        "2024-01-15T10:30:45+09:00:00",
        "2024-01-15T10:30:45 Z",
        "2024-01-15T10:30:45.123+09:00extra",
        "2024-01-15 10:30:45 extra",
        "2024-01-15T 10:30:45",
        "2024-01-15T10: 30:45",
        "2024-01-15T10:30: 45",
        "2024-01-15 10:30:45 . 5",
        "2024-01-15T10:30:45+ 09:00",
        "2024-01-15T10:30:45+09 :00",
        "2024-01-15T10:30:45+09: 00",
        "+262143-12-31T23:59:59Z",
        "+262143-12-31T23:59:59+00:00",
        "-262144-01-01T00:00:00+00:00",
        "+262143-12-31 23:59:59",
        "-262144-01-01 00:00:00",
        "+262144-01-01T00:00:00+00:00",
        " 10:30:45",
        "10: 30:45",
        "10:30: 45",
    ] {
        out.push(s.to_string());
    }
    out
}

fn opt<T: std::fmt::Debug>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_string(), |x| format!("{x:?}"))
}

fn golden() -> String {
    let mut lines = Vec::new();
    let mut shared = TimestampColumn::default();
    let mut shared_out = Vec::new();
    for s in corpus() {
        let mut fresh = TimestampColumn::default();
        let parsed = fresh.parse_timestamp(&s);
        let mut col = TimestampColumn::default();
        let (is_delta, idx) = col.add(&s);
        let back = col.get(if is_delta {
            idx
        } else {
            col.deltas.len() + idx
        });
        let (sd, si) = shared.add(&s);
        shared_out.push(format!("{sd}:{si}"));
        let days = parse_date_to_days(&s);
        let time = parse_time_to_ms(&s);
        lines.push(format!(
            "{s:?}\tts={}\tadd={is_delta}:{}\tcol={:?}\tdate={}/{}\ttime={}/{}\tquery={}",
            opt(parsed),
            opt(back),
            (
                col.base,
                col.base_ms,
                col.base_offset_secs,
                col.cached_format_idx
            ),
            opt(days),
            opt(days.and_then(format_date_from_days)),
            opt(time),
            opt(time.map(format_time_from_ms)),
            opt(parse_query_timestamp_ms(&s)),
        ));
    }
    let prefix = shared.prepare_for_read();
    let rendered: Vec<String> = (0..shared.deltas.len())
        .map(|i| opt(shared.get_delta(i, &prefix)))
        .collect();
    lines.push(format!("shared.add\t{}", shared_out.join(" ")));
    lines.push(format!(
        "shared.state\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
        shared.base,
        shared.base_ms,
        shared.base_offset_secs,
        shared.cached_format_idx,
        shared.deltas
    ));
    lines.push(format!("shared.raw\t{:?}", shared.raw));
    lines.push(format!("shared.rendered\t{}", rendered.join(" ")));
    lines.join("\n") + "\n"
}

#[test]
fn every_time_reading_and_rendering_matches_the_golden_line_for_line() {
    let got = golden();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    if std::env::var_os("ALICE_TEXT_WRITE_TIME_GOLDEN").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap();
    let (g, w): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    assert!(w.len() > 4000, "the golden holds {} lines", w.len());
    assert_eq!(g.len(), w.len(), "line count");
    let diff: Vec<String> = g
        .iter()
        .zip(&w)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .take(5)
        .map(|(i, (a, b))| format!("line {}:\n  got  {a}\n  want {b}", i + 1))
        .collect();
    assert!(
        diff.is_empty(),
        "{} differing lines, first:\n{}",
        g.iter().zip(&w).filter(|(a, b)| a != b).count(),
        diff.join("\n")
    );
}
