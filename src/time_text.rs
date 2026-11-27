//! Reading and writing the date and time forms the columnar encoder and the
//! query engine accept, with the calendar from `alice-ephemeris`.
//!
//! The forms are a fixed list of patterns (`Y` year, `m` month, `d` day, `H`
//! hour, `M` minute, `S` second, `f` an optional `.` fraction, `z` an offset
//! with an optional colon, other bytes literal, a space matching any run of
//! whitespace). The field rules are the ones the stored payloads were written
//! with: a year of 1 to 4 digits, or any number of digits after a sign; the
//! other fields 1 or 2 digits; a second of 60 read as a leap second (the next
//! second); a fraction of any length, its first 9 digits kept. The golden in
//! `tests/fixtures/time_text/golden.tsv` pins every reading and rendering.

use alice_ephemeris::{civil_from_mjd, mjd_from_civil};

/// Modified Julian Date of 1970-01-01
const MJD_OF_1970: i64 = 40_587;
const SECS_PER_DAY: i64 = 86_400;

/// The fields a pattern read
#[derive(Debug, Clone, Copy, Default)]
pub struct Fields {
    pub year: i64,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub nanos: u32,
    /// Seconds east of UTC, when the pattern has `z`
    pub offset: Option<i32>,
}

struct Scan<'a>(&'a [u8]);

impl Scan<'_> {
    fn digits(&mut self, min: usize, max: usize) -> Option<i64> {
        let n = self
            .0
            .iter()
            .take(max)
            .take_while(|b| b.is_ascii_digit())
            .count();
        if n < min {
            return None;
        }
        let mut v: i64 = 0;
        for &b in &self.0[..n] {
            v = v.checked_mul(10)?.checked_add(i64::from(b - b'0'))?;
        }
        self.0 = &self.0[n..];
        Some(v)
    }

    fn eat(&mut self, b: u8) -> bool {
        if self.0.first() == Some(&b) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }

    fn skip_space(&mut self) {
        while self.0.first().is_some_and(u8::is_ascii_whitespace) {
            self.0 = &self.0[1..];
        }
    }

    fn two(&mut self) -> Option<u8> {
        self.skip_space();
        u8::try_from(self.digits(1, 2)?).ok()
    }

    fn year(&mut self) -> Option<i64> {
        self.skip_space();
        if self.eat(b'-') {
            Some(-self.digits(1, usize::MAX)?)
        } else if self.eat(b'+') {
            self.digits(1, usize::MAX)
        } else {
            self.digits(1, 4)
        }
    }

    fn fraction(&mut self) -> Option<u32> {
        if !self.eat(b'.') {
            return Some(0);
        }
        let n = self.0.iter().take_while(|b| b.is_ascii_digit()).count();
        if n == 0 {
            return None;
        }
        let mut v: u32 = 0;
        for i in 0..9 {
            v = v * 10
                + self
                    .0
                    .get(i)
                    .filter(|_| i < n)
                    .map_or(0, |b| u32::from(b - b'0'));
        }
        self.0 = &self.0[n..];
        Some(v)
    }

    fn offset(&mut self) -> Option<i32> {
        self.skip_space();
        let sign = if self.eat(b'+') {
            1
        } else if self.eat(b'-') {
            -1
        } else {
            return None;
        };
        let hours = self.digits(2, 2)?;
        self.skip_space();
        self.eat(b':');
        self.skip_space();
        let minutes = self.digits(2, 2)?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        i32::try_from(sign * (hours * 3600 + minutes * 60)).ok()
    }
}

/// Read `s` with `pattern`, the whole of `s`
pub fn read(s: &str, pattern: &str) -> Option<Fields> {
    let mut sc = Scan(s.as_bytes());
    let mut f = Fields::default();
    for p in pattern.bytes() {
        match p {
            b'Y' => f.year = sc.year()?,
            b'm' => f.month = sc.two()?,
            b'd' => f.day = sc.two()?,
            b'H' => f.hour = sc.two()?,
            b'M' => f.minute = sc.two()?,
            b'S' => f.second = sc.two()?,
            b'f' => f.nanos = sc.fraction()?,
            b'z' => f.offset = Some(sc.offset()?),
            b' ' => sc.skip_space(),
            lit => {
                if !sc.eat(lit) {
                    return None;
                }
            }
        }
    }
    sc.0.is_empty().then_some(f)
}

/// The years the stored forms were written for (proleptic Gregorian, astronomical
/// numbering); a date outside them is not read
const YEARS: std::ops::RangeInclusive<i64> = -262_143..=262_142;

/// Days since 1970-01-01 of a checked calendar date
pub fn epoch_days(year: i64, month: u8, day: u8) -> Option<i64> {
    if !YEARS.contains(&year) {
        return None;
    }
    Some(mjd_from_civil(year, month, day).ok()? - MJD_OF_1970)
}

/// Milliseconds of the day of a time of day, `None` outside 00:00:00..=23:59:60
/// (a second of 60 is a leap second and reads as the next second)
pub fn day_millis(f: &Fields) -> Option<i64> {
    if f.hour > 23 || f.minute > 59 || f.second > 60 {
        return None;
    }
    Some(
        (i64::from(f.hour) * 3600 + i64::from(f.minute) * 60 + i64::from(f.second)) * 1000
            + i64::from(f.nanos / 1_000_000),
    )
}

/// Unix milliseconds of the fields as UTC wall time minus the offset
pub fn unix_millis(f: &Fields) -> Option<i64> {
    let days = epoch_days(f.year, f.month, f.day)?;
    let ms = days
        .checked_mul(SECS_PER_DAY * 1000)?
        .checked_add(day_millis(f)?)?;
    ms.checked_sub(i64::from(f.offset.unwrap_or(0)) * 1000)
}

/// `YYYY-MM-DD` of epoch days (a year outside 0..=9999 with its sign)
pub fn date_text(days: i64) -> Option<String> {
    let (year, month, day) = civil_from_mjd(days.checked_add(MJD_OF_1970)?).ok()?;
    Some(
        alice_ephemeris::time::CivilDate::from_ymd(year, month, day)
            .ok()?
            .to_string(),
    )
}

/// The wall clock of Unix milliseconds `ms` at `offset` seconds east:
/// (`YYYY-MM-DD`, `HH:MM:SS`), whole seconds
pub fn wall_clock(ms: i64, offset: i32) -> Option<(String, String)> {
    let local = ms.div_euclid(1000).checked_add(i64::from(offset))?;
    let date = date_text(local.div_euclid(SECS_PER_DAY))?;
    let rem = local.rem_euclid(SECS_PER_DAY);
    Some((
        date,
        format!("{:02}:{:02}:{:02}", rem / 3600, rem / 60 % 60, rem % 60),
    ))
}

/// `+HH:MM` / `-HH:MM` of an offset in seconds east
pub fn offset_text(offset: i32) -> String {
    let sign = if offset < 0 { '-' } else { '+' };
    let a = offset.unsigned_abs();
    format!("{sign}{:02}:{:02}", a / 3600, a / 60 % 60)
}
