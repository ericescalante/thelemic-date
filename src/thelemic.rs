//! Formatting of a Thelemic date into the various accepted textual styles.

use crate::astronomy;
use crate::calendar::{self, Weekday};
use crate::zodiac::{self, ZodiacPosition};

/// The full computed state of a Thelemic date at an instant.
#[derive(Clone, Copy)]
pub struct ThelemicDate {
    /// The absolute UTC timestamp (seconds since the Unix epoch).
    pub unix_seconds: i64,
    /// The Sun's tropical position.
    pub sun: ZodiacPosition,
    /// The Moon's tropical position.
    pub moon: ZodiacPosition,
    /// The day of the week with its Latin planetary name.
    pub weekday: Weekday,
    /// The Thelemic year information (docosade and year within it).
    pub year: crate::calendar::ThelemicYear,
}

impl ThelemicDate {
    /// Compute the Thelemic date for a given UTC timestamp.
    pub fn for_timestamp(unix_seconds: i64) -> ThelemicDate {
        ThelemicDate {
            unix_seconds,
            sun: zodiac::position_from_longitude(astronomy::sun_longitude(unix_seconds)),
            moon: zodiac::position_from_longitude(astronomy::moon_longitude(unix_seconds)),
            weekday: calendar::weekday_for(unix_seconds),
            year: calendar::thelemic_year(unix_seconds),
        }
    }

    /// Compute the Thelemic date for the current instant.
    pub fn now() -> ThelemicDate {
        let unix_seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        ThelemicDate::for_timestamp(unix_seconds)
    }
}

/// Render a degree, minute, second position as a string, e.g. "29°51'" or
/// "29°". The sign name is supplied separately by the caller.
fn format_position(pos: &ZodiacPosition, precision: Precision) -> String {
    let deg = pos.degree;
    let min = pos.minute;
    let sec = pos.second;

    match precision {
        Precision::Whole => format!("{}°", deg),
        Precision::Minutes => format!("{}°{}'", deg, min),
        Precision::Seconds => format!("{}°{}'{}\"", deg, min, sec),
    }
}

/// The level of astronomical precision to display.
#[derive(Clone, Copy, PartialEq)]
pub enum Precision {
    /// Whole degrees only, e.g. "22° Taurus".
    Whole,
    /// Degrees and minutes, e.g. "22°13' Taurus".
    Minutes,
    /// Degrees, minutes, and seconds, e.g. "22°13'5\" Taurus".
    Seconds,
}

/// The various output styles for a Thelemic date.
#[derive(Clone, Copy)]
pub enum Style {
    /// Long form using English sign names, e.g.
    /// "Anno V:xii, dies Mercurii, ☉ ~1°30' Capricorn, ☽ ~21°21' Gemini".
    Long,
    /// Traditional form using Latin genitive sign names, e.g.
    /// "Sol in Capricorni 1°30', Luna in Geminorum 21°21', dies Mercurii, Anno V:xii".
    Traditional,
    /// Concise form using astrological glyphs, e.g.
    /// "☉ ♑ 1°30', ☽ ♊ 21°21', dies Mercurii, Anno V:xii".
    Concise,
    /// Symbol-only form (glyphs only), e.g. "♑ 1°30', ♊ 21°21', ☿, Anno V:xii".
    Symbolic,
    /// Short form using English sign names, e.g.
    /// "Sol Capricorn 1°30', Luna Gemini 21°21', dies Mercurii, Anno V:xii".
    Short,
}

/// Format the year as an "Anno" string, e.g. "Anno V:xii".
fn format_year(year: &crate::calendar::ThelemicYear) -> String {
    let d = calendar::format_docosade(year);
    format!("Anno {}", d)
}

/// Render the date in the requested style and precision.
pub fn render(date: &ThelemicDate, style: Style, precision: Precision) -> String {
    match style {
        Style::Long => render_long(date, precision),
        Style::Traditional => render_traditional(date, precision),
        Style::Concise => render_concise(date, precision),
        Style::Symbolic => render_symbolic(date, precision),
        Style::Short => render_short(date, precision),
    }
}

fn render_long(date: &ThelemicDate, precision: Precision) -> String {
    // Format as: "Anno V:xii, dies Mercurii, ☉ ~1°30' Capricorn, ☽ ~21°21' Gemini"
    // The tilde indicates that the position is approximate.
    format!(
        "{}, {}, ☉ ~{} {}, ☽ ~{} {}",
        format_year(&date.year),
        date.weekday.latin,
        format_position(&date.sun, precision),
        date.sun.sign.english,
        format_position(&date.moon, precision),
        date.moon.sign.english
    )
}

fn render_traditional(date: &ThelemicDate, precision: Precision) -> String {
    format!(
        "Sol in {} {}, Luna in {} {}, {}, {}",
        date.sun.sign.latin_genitive, format_position(&date.sun, precision),
        date.moon.sign.latin_genitive, format_position(&date.moon, precision),
        date.weekday.latin, format_year(&date.year)
    )
}

fn render_concise(date: &ThelemicDate, precision: Precision) -> String {
    format!(
        "☉ {} {}, ☽ {} {}, {}, {}",
        date.sun.sign.glyph, format_position(&date.sun, precision),
        date.moon.sign.glyph, format_position(&date.moon, precision),
        date.weekday.latin, format_year(&date.year)
    )
}

fn render_symbolic(date: &ThelemicDate, precision: Precision) -> String {
    format!(
        "{} {}, {} {}, {}, {}",
        date.sun.sign.glyph, format_position(&date.sun, precision),
        date.moon.sign.glyph, format_position(&date.moon, precision),
        date.weekday.glyph, format_year(&date.year)
    )
}

fn render_short(date: &ThelemicDate, precision: Precision) -> String {
    format!(
        "Sol {} {}, Luna {} {}, {}, {}",
        date.sun.sign.english, format_position(&date.sun, precision),
        date.moon.sign.english, format_position(&date.moon, precision),
        date.weekday.latin, format_year(&date.year)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_a_known_date() {
        // 2026-12-21 12:00 UTC. Sun ~ Sagittarius, Moon moves through the day.
        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z").unwrap();
        let date = ThelemicDate::for_timestamp(dt.timestamp());

        // Sun in Sagittarius (longitude ~270).
        assert_eq!(date.sun.sign.english, "Sagittarius");
        // Moon should be in some sign (not asserted to a specific one to avoid
        // fragility).
        assert!(!date.moon.sign.english.is_empty());
        // Year form: 2026 -> 122 years since 1904, docosade V, year xii.
        assert_eq!(format_year(&date.year), "Anno V:xii");
    }

    #[test]
    fn all_styles_contain_year_marker() {
        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z").unwrap();
        let date = ThelemicDate::for_timestamp(dt.timestamp());
        for style in [
            Style::Long,
            Style::Traditional,
            Style::Concise,
            Style::Symbolic,
            Style::Short,
        ] {
            let out = render(&date, style, Precision::Minutes);
            assert!(out.contains("V:xii"), "style missing year marker: {}", out);
        }
    }

    #[test]
    fn traditional_uses_genitive() {
        let dt = chrono::DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z").unwrap();
        let date = ThelemicDate::for_timestamp(dt.timestamp());
        let out = render(&date, Style::Traditional, Precision::Minutes);
        assert!(out.contains("Sol in"), "traditional output missing 'Sol in': {}", out);
        assert!(out.contains("Luna in"), "traditional output missing 'Luna in': {}", out);
    }

    // --- Position-format tests -------------------------------------------------
    //
    // These assert the exact rendered position string for each precision level,
    // which the structural-marker tests above do not cover.

    /// Build a [`ZodiacPosition`] directly so the format tests don't depend on
    /// the astronomical calculations.
    fn fixed_position(sign_index: usize, degree: u32, minute: u32, second: u32) -> ZodiacPosition {
        ZodiacPosition {
            sign: zodiac::SIGNS[sign_index],
            degree,
            minute,
            second,
        }
    }

    #[test]
    fn format_position_whole_drops_minutes_and_seconds() {
        let pos = fixed_position(0, 22, 13, 45);
        assert_eq!(format_position(&pos, Precision::Whole), "22°");
    }

    #[test]
    fn format_position_minutes_always_emits_minute_mark() {
        // Regression: the Minutes precision must always emit the ' mark and
        // truncate (not round) the seconds, even when the seconds are zero.
        let pos = fixed_position(0, 22, 13, 0);
        assert_eq!(format_position(&pos, Precision::Minutes), "22°13'");

        let pos = fixed_position(0, 22, 13, 45);
        assert_eq!(format_position(&pos, Precision::Minutes), "22°13'");
    }

    #[test]
    fn format_position_seconds_includes_all_marks() {
        let pos = fixed_position(0, 22, 13, 45);
        assert_eq!(format_position(&pos, Precision::Seconds), "22°13'45\"");
    }

    #[test]
    fn long_style_marks_positions_as_approximate() {
        let date = ThelemicDate {
            unix_seconds: 0,
            sun: fixed_position(8, 15, 30, 0),   // Sagittarius
            moon: fixed_position(11, 7, 42, 13), // Pisces
            weekday: calendar::WEEKDAYS[3],
            year: crate::calendar::ThelemicYear { docosade: 5, year_in_docosade: 12 },
        };
        let out = render(&date, Style::Long, Precision::Minutes);
        // The tilde marks each position as approximate.
        assert!(out.contains("☉ ~15°30'"), "long style missing sun position: {}", out);
        assert!(out.contains("☽ ~7°42'"), "long style missing moon position: {}", out);
    }

    #[test]
    fn minutes_precision_never_emits_a_seconds_mark() {
        // At Minutes precision no style should expose a seconds mark (").
        let date = ThelemicDate {
            unix_seconds: 0,
            sun: fixed_position(0, 22, 13, 45),
            moon: fixed_position(6, 7, 42, 31),
            weekday: calendar::WEEKDAYS[0],
            year: crate::calendar::ThelemicYear { docosade: 5, year_in_docosade: 12 },
        };
        for style in [
            Style::Long,
            Style::Traditional,
            Style::Concise,
            Style::Symbolic,
            Style::Short,
        ] {
            let out = render(&date, style, Precision::Minutes);
            assert!(
                !out.contains('"'),
                "style leaked a seconds mark at Minutes precision: {}",
                out
            );
            assert!(
                out.contains('\''),
                "style missing a minute mark at Minutes precision: {}",
                out
            );
        }
    }

    #[test]
    fn seconds_precision_emits_both_marks_for_every_style() {
        let date = ThelemicDate {
            unix_seconds: 0,
            sun: fixed_position(0, 22, 13, 45),
            moon: fixed_position(6, 7, 42, 31),
            weekday: calendar::WEEKDAYS[0],
            year: crate::calendar::ThelemicYear { docosade: 5, year_in_docosade: 12 },
        };
        for style in [
            Style::Long,
            Style::Traditional,
            Style::Concise,
            Style::Symbolic,
            Style::Short,
        ] {
            let out = render(&date, style, Precision::Seconds);
            assert!(
                out.contains("22°13'45\""),
                "style missing the sun's full position: {}",
                out
            );
            assert!(
                out.contains("7°42'31\""),
                "style missing the moon's full position: {}",
                out
            );
        }
    }
}