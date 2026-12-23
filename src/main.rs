//! thelemic-date — a CLI tool that displays the current Thelemic date.
//!
//! The Thelemic calendar expresses each day by the positions of the Sun and
//! Moon in the tropical zodiac, the Latin planetary name of the day of the
//! week, and the year counted in 22-year cycles ("docosades") from the start
//! of the Aeon of Horus in 1904 e.v.

mod astronomy;
mod calendar;
mod zodiac;
mod thelemic;

use std::process::ExitCode;

use thelemic::{render, Precision, Style, ThelemicDate};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "thelemic-date {} — display the current Thelemic date\n
USAGE:
    thelemic-date [OPTIONS]

All positions are computed in UTC.

OPTIONS:
    -f, --format <STYLE>   Output style: long, traditional, concise, symbolic, short
    -p, --precision <LVL>  Positional precision: whole, minutes, seconds
    -j, --julian            Also show the Julian Day number
    -v, --version           Print version
    -h, --help              Print help

The default style is 'traditional'.

STYLES:
    long          Anno V:xii, dies Mercurii, ☉ ~1°30' Capricorn, ☽ ~21°24' Gemini
    traditional   Sol in Capricorni 1°30', Luna in Geminorum 21°24', dies Mercurii, Anno V:xii
    concise       ☉ ♑ 1°30', ☽ ♊ 21°24', dies Mercurii, Anno V:xii
    symbolic      ♑ 1°30', ♊ 21°24', ☿, Anno V:xii
    short         Sol Capricorn 1°30', Luna Gemini 21°24', dies Mercurii, Anno V:xii

EXAMPLE:
    thelemic-date --format traditional --precision seconds",
        VERSION
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let mut style = Style::Traditional;
    let mut precision = Precision::Minutes;
    let mut show_julian = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "-v" | "--version" => {
                println!("thelemic-date {}", VERSION);
                return ExitCode::SUCCESS;
            }
            "-f" | "--format" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("long") => style = Style::Long,
                    Some("traditional") => style = Style::Traditional,
                    Some("concise") => style = Style::Concise,
                    Some("symbolic") => style = Style::Symbolic,
                    Some("short") => style = Style::Short,
                    Some(other) => {
                        eprintln!("error: unknown format '{}'", other);
                        return ExitCode::from(2);
                    }
                    None => {
                        eprintln!("error: --format requires a value");
                        return ExitCode::from(2);
                    }
                }
            }
            "-p" | "--precision" => {
                i += 1;
                match args.get(i).map(|s| s.as_str()) {
                    Some("whole") => precision = Precision::Whole,
                    Some("minutes") => precision = Precision::Minutes,
                    Some("seconds") => precision = Precision::Seconds,
                    Some(other) => {
                        eprintln!("error: unknown precision '{}'", other);
                        return ExitCode::from(2);
                    }
                    None => {
                        eprintln!("error: --precision requires a value");
                        return ExitCode::from(2);
                    }
                }
            }
            "-j" | "--julian" => show_julian = true,
            other => {
                eprintln!("error: unexpected argument '{}'", other);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let date = ThelemicDate::now();

    // Default style is the Traditional form, which is what Aleister Crowley
    // used to head his letters.
    let line = render(&date, style, precision);

    println!("{}", line);

    if show_julian {
        let jd = (date.unix_seconds as f64) / 86_400.0 + 2_440_587.5;
        println!("Julian Day: {:.5}", jd);
    }

    ExitCode::SUCCESS
}