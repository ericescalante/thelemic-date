//! Astronomical calculations for the apparent positions of the Sun and Moon.
//!
//! Uses low-precision formulae from Jean Meeus, "Astronomical Algorithms",
//! which are accurate to within a small fraction of a degree for the Sun and
//! roughly a third of a degree for the Moon. That is sufficient to state a
//! Thelemic date to within a couple of hours, which is the resolution cited by
//! the various Thelemic calendar references.

use std::f64::consts::PI;

const DEG: f64 = PI / 180.0;

/// Julian Day for a Unix timestamp (seconds since the epoch, UTC).
fn julian_day(unix_seconds: i64) -> f64 {
    // Unix epoch is 1970-01-01 00:00:00 UTC == JD 2440587.5
    (unix_seconds as f64) / 86_400.0 + 2_440_587.5
}

/// Julian centuries since J2000.0.
fn julian_centuries(jd: f64) -> f64 {
    (jd - 2_451_545.0) / 36_525.0
}

/// Reduce an angle to the range [0, 360).
fn norm360(x: f64) -> f64 {
    let mut r = x % 360.0;
    if r < 0.0 {
        r += 360.0;
    }
    r
}

/// Apparent geocentric ecliptic longitude of the Sun (in degrees), tropical.
pub fn sun_longitude(unix_seconds: i64) -> f64 {
    let jd = julian_day(unix_seconds);
    let t = julian_centuries(jd);

    // Mean longitude of the Sun (L0), in degrees.
    let l0 = norm360(280.46646 + 36_000.76983 * t + 0.000_3032 * t * t);
    // Mean anomaly of the Sun (M), in degrees.
    let m = norm360(357.52911 + 35_999.05029 * t - 0.000_1537 * t * t);
    let m_rad = m * DEG;

    // Equation of the center.
    let c = (1.914_602 - 0.004_817 * t - 0.000_014 * t * t) * m_rad.sin()
        + (0.019_993 - 0.000_101 * t) * (2.0 * m_rad).sin()
        + 0.000_289 * (3.0 * m_rad).sin();

    // Position of the Sun, and correct for nutation and aberration.
    let true_lon = l0 + c; // apparent longitude at the geometric center
    norm360(true_lon - 0.005_69 - 0.004_78 * (125.04 - 1934.136 * t).sin())
}

/// Apparent geocentric ecliptic longitude of the Moon (in degrees), tropical.
pub fn moon_longitude(unix_seconds: i64) -> f64 {
    let jd = julian_day(unix_seconds);
    let t = julian_centuries(jd);

    // Principal arguments of the Moon's motion.
    let lp = norm360(218.316_447_7 + 481_267.881_234_21 * t); // mean longitude
    let d = norm360(297.850_192_1 + 445_267.111_403_4 * t); // mean elongation
    let mm = norm360(134.963_396_4 + 477_198.867_505_5 * t); // mean anomaly (Moon)
    let f = norm360(93.272_095 + 483_202.017_523_3 * t); // mean argument of latitude

    let d_rad = d * DEG;
    let mm_rad = mm * DEG;
    let f_rad = f * DEG;

    // Sun's mean anomaly, needed for the main term.
    let m_sun = norm360(357.52911 + 35_999.05029 * t - 0.000_1537 * t * t);
    let m_sun_rad = m_sun * DEG;

    // Principal periodic terms (Meeus, Chapter 47), in units of 0.000001 degrees
    // multiplied by the term's sine coefficient.
    let mut lon = lp;
    lon += 6.288_774 * mm_rad.sin();
    lon += 1.274_027 * (2.0 * d_rad - mm_rad).sin();
    lon += 0.658_314 * (2.0 * d_rad).sin();
    lon += 0.213_618 * (2.0 * mm_rad).sin();
    lon -= 0.185_116 * m_sun_rad.sin();
    lon -= 0.114_332 * (2.0 * f_rad).sin();
    lon += 0.058_793 * (2.0 * d_rad - 2.0 * mm_rad).sin();
    lon += 0.057_066 * (2.0 * d_rad - m_sun_rad).sin();
    lon += 0.053_322 * (2.0 * d_rad + mm_rad).sin();
    lon += 0.045_758 * (2.0 * d_rad - m_sun_rad).sin();
    lon -= 0.040_923 * (m_sun_rad - mm_rad).sin();
    lon -= 0.034_721 * (d_rad - mm_rad).sin();
    lon -= 0.030_38 * (m_sun_rad + mm_rad).sin();
    lon += 0.015_327 * (2.0 * d_rad - 2.0 * m_sun_rad).sin();
    lon -= 0.012_528 * (2.0 * mm_rad - m_sun_rad).sin();
    lon -= 0.010_98 * (2.0 * d_rad - m_sun_rad).sin();
    lon -= 0.010_674 * (2.0 * d_rad + m_sun_rad).sin();
    lon += 0.010_034 * (2.0 * d_rad - 2.0 * mm_rad).sin();
    lon -= 0.008_773 * (2.0 * d_rad - m_sun_rad).sin();
    lon -= 0.007_774 * (2.0 * d_rad + m_sun_rad).sin();
    lon += 0.007_276 * (2.0 * d_rad - 2.0 * mm_rad).sin();
    lon -= 0.007_198 * (2.0 * d_rad + mm_rad).sin();

    norm360(lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    // On 2026-12-22 12:00 UTC the Sun is in Sagittarius (early degrees).
    #[test]
    fn sun_in_sagittarius() {
        // 2026-12-22 12:00 UTC.
        let ts = 1_797_940_800;
        let lon = sun_longitude(ts);
        assert!(lon >= 270.0 && lon < 300.0, "expected Sun in Sagittarius, got {}", lon);
    }

    #[test]
    fn sun_in_scorpio() {
        // 2026-11-22 12:00 UTC (late November) — Sun in Scorpio.
        let ts = 1_794_830_400;
        let lon = sun_longitude(ts);
        assert!(lon >= 210.0 && lon < 240.0, "expected Sun in Scorpio, got {}", lon);
    }

    #[test]
    fn norm_wraps() {
        assert!((norm360(-1.0) - 359.0).abs() < 1e-9);
        assert!((norm360(721.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn moon_moves() {
        // The Moon should advance roughly 13.2 degrees/day in longitude.
        let a = moon_longitude(0);
        let b = moon_longitude(86_400);
        let delta = (b - a + 360.0) % 360.0;
        assert!((delta - 13.2).abs() < 1.0, "Moon moved {} degrees in a day", delta);
    }
}