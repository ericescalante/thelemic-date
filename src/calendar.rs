//! Thelemic calendar logic: the docosade-based year numbering and the Latin
//! planetary names for the days of the week.

use chrono::{Datelike, NaiveDate};

/// The Gregorian year in which the New Aeon of Horus began: 1904 e.v.
/// The first Thelemic year (year "0" of the first docosade) runs from the
/// Vernal Equinox of 1904 to that of 1905.
const EPOCH_YEAR: i32 = 1904;

/// A day of the week, expressed with its Latin planetary name and glyph.
#[derive(Clone, Copy)]
pub struct Weekday {
    /// Latin name in the classical "dies <planetary>" form, e.g. "dies Solis".
    pub latin: &'static str,
    /// Astrological glyph for the day's ruling planet.
    pub glyph: &'static str,
}

/// The seven days of the week, ordered Sunday..Saturday (chrono's convention),
/// each paired with its ruling classical planet.
pub const WEEKDAYS: [Weekday; 7] = [
    Weekday { latin: "dies Solis", glyph: "☉" },
    Weekday { latin: "dies Lunae", glyph: "☽" },
    Weekday { latin: "dies Martis", glyph: "♂" },
    Weekday { latin: "dies Mercurii", glyph: "☿" },
    Weekday { latin: "dies Iovis", glyph: "♃" },
    Weekday { latin: "dies Veneris", glyph: "♀" },
    Weekday { latin: "dies Saturni", glyph: "♄" },
];

/// The docosade (22-year cycle) and the year within it, together with the
/// total count of years since the epoch.
#[derive(Clone, Copy)]
pub struct ThelemicYear {
    /// The completed 22-year cycles (docosades) since the epoch.
    pub docosade: u32,
    /// The year within the current docosade (0-21).
    pub year_in_docosade: u32,
}

/// Convert a non-negative integer to Roman numerals (used for the docosade,
/// which is always >= 0). Returns an empty string for 0 per the convention
/// that zero is written as nothing.
fn to_roman_upper(n: u32) -> String {
    const VALUES: &[(i32, &str)] = &[
        (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"),
        (100, "C"), (90, "XC"), (50, "L"), (40, "XL"),
        (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I"),
    ];
    let mut n = n as i32;
    if n == 0 {
        return String::new();
    }
    let mut out = String::new();
    for &(value, symbol) in VALUES {
        while n >= value {
            out.push_str(symbol);
            n -= value;
        }
    }
    out
}

/// Convert a non-negative integer to lowercase Roman numerals (used for the
/// year within the docosade, which may be 0 and is written in lowercase).
fn to_roman_lower(n: u32) -> String {
    to_roman_upper(n).to_lowercase()
}

/// Approximate date of the Vernal Equinox (the Thelemic New Year) for a given
/// Gregorian year. The exact instant varies by a few hours and depends on the
/// time zone, but March 20 is the conventional fixed marker used by the various
/// calendar references. We treat the Thelemic year as turning on March 20.
fn thelemic_new_year(year: i32) -> NaiveDate {
    // The equinox falls on March 20 (occasionally the 21st) in the Gregorian
    // calendar. We use March 20 as the nominal boundary, matching the common
    // convention stated in the calendar references.
    NaiveDate::from_ymd_opt(year, 3, 20).unwrap()
}

/// Compute the Thelemic year information for a given UTC timestamp.
pub fn thelemic_year(unix_seconds: i64) -> ThelemicYear {
    let ts = unix_seconds;
    // Determine the "Thelemic year" in progress at this instant. The year runs
    // from one March equinox to the next.
    let approx = chrono::DateTime::from_timestamp(ts, 0)
        .map(|dt| dt.year())
        .unwrap_or(EPOCH_YEAR);

    // Check whether this instant is before or after the March 20 boundary.
    let before_equinox = {
        let equinox = thelemic_new_year(approx);
        let equinox_ts = equinox
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp();
        ts < equinox_ts
    };

    // The "astronomical" year counter itself (the count of whole years since the
    // epoch) is one less when we are before the equinox.
    let year = if before_equinox { approx - 1 } else { approx };
    let years_since_epoch = (year - EPOCH_YEAR) as u32;

    let docosade = years_since_epoch / 22;
    let year_in_docosade = years_since_epoch % 22;

    ThelemicYear {
        docosade,
        year_in_docosade,
    }
}

/// Look up the [`Weekday`] for a UTC timestamp (based on the local calendar day
/// of the instant, which for display purposes we take from the UTC date).
pub fn weekday_for(unix_seconds: i64) -> Weekday {
    let dt = match chrono::DateTime::from_timestamp(unix_seconds, 0) {
        Some(d) => d,
        None => return Weekday { latin: "dies Solis", glyph: "☉" },
    };
    let wd = dt.weekday(); // chrono's Weekday
    // chrono's Weekday::num_days_from_monday(): Monday=0 .. Sunday=6.
    // Our WEEKDAYS array is ordered Sunday=0, Monday=1, ..., Saturday=6.
    // To convert from "Monday=0" to "Sunday=0", shift by one:
    //   Monday(0)->1, Tuesday(1)->2, ..., Sunday(6)->0.
    let monday_zero = wd.num_days_from_monday() as u8; // 0=Mon..6=Sun
    let sunday_index = (monday_zero + 1) % 7; // 0=Sun..6=Sat
    WEEKDAYS[sunday_index as usize]
}

/// Format a docosade/year pair using the canonical notation, e.g. "V:xii" or
/// "Ⅰⅴ" style is avoided in favor of the widely used "Anno <UPPER>:<lower>"
/// form. Returns the string after "Anno ".
pub fn format_docosade(year: &ThelemicYear) -> String {
    let d = to_roman_upper(year.docosade);
    let y = to_roman_lower(year.year_in_docosade);
    if d.is_empty() {
        // Docosade 0 -> just the lowercase year within the first docosade.
        format!("{}", y)
    } else {
        format!("{}:{}", d, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roman_numerals() {
        assert_eq!(to_roman_upper(0), "");
        assert_eq!(to_roman_upper(1), "I");
        assert_eq!(to_roman_upper(2), "II");
        assert_eq!(to_roman_upper(4), "IV");
        assert_eq!(to_roman_upper(5), "V");
        assert_eq!(to_roman_upper(9), "IX");
        assert_eq!(to_roman_upper(14), "XIV");
        assert_eq!(to_roman_upper(22), "XXII");
        assert_eq!(to_roman_lower(4), "iv");
    }

    #[test]
    fn known_year_2026() {
        // 2026 is 122 years after 1904. 122 / 22 = 5 docosades remainder 12.
        let y = ThelemicYear { docosade: 5, year_in_docosade: 12 };
        assert_eq!(format_docosade(&y), "V:xii");
    }

    #[test]
    fn thelemic_year_2026() {
        // 2026-12-21 is after the March equinox, so the current Thelemic year
        // counter is 2026 - 1904 = 122.
        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z").unwrap();
        let y = thelemic_year(dt.timestamp());
        assert_eq!(y.docosade, 5);
        assert_eq!(y.year_in_docosade, 12);
    }

    #[test]
    fn thelemic_year_before_equinox() {
        // 2026-01-01 is before the March equinox, so it belongs to the
        // previous Thelemic year (2025), i.e. 121 years since epoch.
        let dt = chrono::DateTime::parse_from_rfc3339("2026-01-01T12:00:00Z").unwrap();
        let y = thelemic_year(dt.timestamp());
        assert_eq!(y.year_in_docosade, 11);
    }

    #[test]
    fn weekday_known() {
        // 2026-12-21 is a Monday.
        // Monday -> dies Lunae (Moon), glyph ☽.
        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z").unwrap();
        let w = weekday_for(dt.timestamp());
        assert_eq!(w.latin, "dies Lunae");
        assert_eq!(w.glyph, "☽");
    }

    #[test]
    fn all_weekdays_have_glyphs() {
        for w in WEEKDAYS.iter() {
            assert!(!w.glyph.is_empty());
            assert!(!w.latin.is_empty());
        }
    }
}