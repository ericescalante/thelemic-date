//! Zodiac sign data: English names, Latin genitive forms, and astrological glyphs.

/// A single sign of the tropical zodiac.
#[derive(Clone, Copy)]
pub struct Sign {
    /// English name, e.g. "Taurus".
    pub english: &'static str,
    /// Latin genitive name, e.g. "Tauri" (as used in "Sol in Tauri").
    pub latin_genitive: &'static str,
    /// Astrological glyph for the sign.
    pub glyph: &'static str,
}

/// The twelve tropical signs, ordered from 0 degrees Aries.
pub const SIGNS: [Sign; 12] = [
    Sign { english: "Aries", latin_genitive: "Arietis", glyph: "♈" },
    Sign { english: "Taurus", latin_genitive: "Tauri", glyph: "♉" },
    Sign { english: "Gemini", latin_genitive: "Geminorum", glyph: "♊" },
    Sign { english: "Cancer", latin_genitive: "Cancri", glyph: "♋" },
    Sign { english: "Leo", latin_genitive: "Leonis", glyph: "♌" },
    Sign { english: "Virgo", latin_genitive: "Virginis", glyph: "♍" },
    Sign { english: "Libra", latin_genitive: "Librae", glyph: "♎" },
    Sign { english: "Scorpio", latin_genitive: "Scorpii", glyph: "♏" },
    Sign { english: "Sagittarius", latin_genitive: "Sagittarii", glyph: "♐" },
    Sign { english: "Capricorn", latin_genitive: "Capricorni", glyph: "♑" },
    Sign { english: "Aquarius", latin_genitive: "Aquarii", glyph: "♒" },
    Sign { english: "Pisces", latin_genitive: "Piscium", glyph: "♓" },
];

/// A position within the zodiac, expressed as a whole degree and minutes.
#[derive(Clone, Copy)]
pub struct ZodiacPosition {
    /// The sign the body is currently in.
    pub sign: Sign,
    /// Whole degrees within the sign (0-29).
    pub degree: u32,
    /// Minutes of arc within the degree (0-59).
    pub minute: u32,
    /// Seconds of arc within the degree (0-59).
    pub second: u32,
}

/// Convert an absolute tropical ecliptic longitude (degrees) into a [`ZodiacPosition`].
pub fn position_from_longitude(longitude: f64) -> ZodiacPosition {
    let lon = ((longitude % 360.0) + 360.0) % 360.0;
    let sign_index = (lon / 30.0).floor() as usize % 12;
    let within = lon - (sign_index as f64) * 30.0;
    let mut deg = within.floor() as u32;
    let mut minute = ((within - deg as f64) * 60.0).floor() as u32;
    let mut second = (((within - deg as f64) * 60.0 - minute as f64) * 60.0).round() as u32;

    // Carry any rounding of seconds into a whole minute, then a minute into
    // a whole degree, so the reported position is always canonical.
    if second >= 60 {
        second = 0;
        minute += 1;
    }
    if minute >= 60 {
        minute = 0;
        deg += 1;
    }

    ZodiacPosition {
        sign: SIGNS[sign_index],
        degree: deg,
        minute,
        second,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_longitude_is_aries_start() {
        let p = position_from_longitude(0.0);
        assert_eq!(p.sign.english, "Aries");
        assert_eq!(p.degree, 0);
    }

    #[test]
    fn thirty_degrees_is_taurus_start() {
        let p = position_from_longitude(30.0);
        assert_eq!(p.sign.english, "Taurus");
        assert_eq!(p.degree, 0);
    }

    #[test]
    fn mid_taurus() {
        let p = position_from_longitude(45.0);
        assert_eq!(p.sign.english, "Taurus");
        assert_eq!(p.degree, 15);
        assert_eq!(p.minute, 0);
    }

    #[test]
    fn negative_longitude_wraps() {
        let p = position_from_longitude(-10.0);
        // -10 degrees == 350 degrees == Pisces (330-360).
        assert_eq!(p.sign.english, "Pisces");
    }

    #[test]
    fn negative_longitude_wraps2() {
        let p = position_from_longitude(-90.0);
        // -90 degrees == 270 degrees == start of Capricorn (270-300).
        assert_eq!(p.sign.english, "Capricorn");
    }

    #[test]
    fn large_longitude_wraps() {
        let p = position_from_longitude(400.0);
        // 400 degrees == 40 degrees == Taurus (30-60).
        assert_eq!(p.sign.english, "Taurus");
    }

    #[test]
    fn all_signs_have_glyphs() {
        for s in SIGNS.iter() {
            assert!(!s.glyph.is_empty());
            assert!(!s.english.is_empty());
            assert!(!s.latin_genitive.is_empty());
        }
    }
}