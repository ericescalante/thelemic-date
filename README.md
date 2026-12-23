# thelemic-date

Do what thou wilt shall be the whole of the Law.

A command-line tool that displays the current Thelemic date using astrological symbols and traditional formatting.

## Overview

This tool computes the current Sun and Moon positions in the tropical zodiac, determines the weekday by its ruling classical planet, and renders the date in Thelemic calendar format (years counted from 1904 CE in 22-year "docosades").

All calculations use UTC.

## Installation

```bash
cargo build --release
```

The binary will be at `target/release/thelemic-date`.

## Usage

```bash
thelemic-date [OPTIONS]
```

### Options

- `-f, --format <STYLE>` — Output style: `long`, `traditional`, `concise`, `symbolic`, `short` (default: `traditional`)
- `-p, --precision <LVL>` — Positional precision: `whole`, `minutes`, `seconds` (default: `minutes`)
- `-j, --julian` — Also show the Julian Day number
- `-v, --version` — Print version
- `-h, --help` — Print help

### Examples

```bash
# Traditional style (default):
#   Sol in Capricorni 1°31', Luna in Geminorum 21°26', dies Mercurii, Anno V:xii
thelemic-date

# Long form:
#   Anno V:xii, dies Mercurii, ☉ ~1°31' Capricorn, ☽ ~21°26' Gemini
thelemic-date --format long

# Concise with symbols:
#   ☉ ♑ 1°31', ☽ ♊ 21°26', dies Mercurii, Anno V:xii
thelemic-date --format concise

# Symbolic only (glyphs and degree positions):
#   ♑ 1°31', ♊ 21°26', ☿, Anno V:xii
thelemic-date --format symbolic

# Short form:
#   Sol Capricorn 1°31', Luna Gemini 21°26', dies Mercurii, Anno V:xii
thelemic-date --format short

# Round to whole degrees
thelemic-date --precision whole

# Show seconds and Julian Day
thelemic-date --precision seconds --julian
```

## Thelemic Calendar System

The Thelemic calendar, developed by Aleister Crowley and Thoth (Frater Perdurabo), counts years from the year 1904 CE (the founding of the A∴A∴ and the reception of Liber AL vel Legis). Each year begins at the Vernal Equinox, the "Equinox of the Gods".

Years are grouped in 22-year periods called "docosades", corresponding to the 22 paths of the Tree of Life and the 22 Trumps of the Tarot. Each docosade is represented by an uppercase Roman numeral, and each year within that period by a lowercase Roman numeral.

**Current era**: Anno V:xii (2026 CE, 122 years since the 1904 epoch: 5 × 22 + 12, i.e. the Vth docosade, year xii)

### Zodiac Signs

The tool uses the tropical zodiac as standard in astrological usage (which is what the Thelemic texts reference):

- ♈ Aries (March 21 - April 19)
- ♉ Taurus (April 20 - May 20)
- ♊ Gemini (May 21 - June 20)
- ♋ Cancer (June 21 - July 22)
- ♌ Leo (July 23 - August 22)
- ♍ Virgo (August 23 - September 22)
- ♎ Libra (September 23 - October 22)
- ♏ Scorpio (October 23 - November 21)
- ♐ Sagittarius (November 22 - December 21)
- ♑ Capricorn (December 22 - January 19)
- ♒ Aquarius (January 20 - February 18)
- ♓ Pisces (February 19 - March 20)

### Weekday Dates

In Thelema, the day is ruled by the classical planets and named accordingly:

- ☉ Day of Sol (Sunday) — dies Solis
- ☽ Day of Luna (Monday) — dies Lunae
- ♂ Day of Mars (Tuesday) — dies Martis
- ☿ Day of Mercury (Wednesday) — dies Mercurii
- ♃ Day of Jupiter (Thursday) — dies Iovis
- ♀ Day of Venus (Friday) — dies Veneris
- ♄ Day of Saturn (Saturday) — dies Saturni

## Astronomical Foundation

The Sun and Moon positions are calculated using:
- **Sun**: Low-precision formulae from Meeus' *Astronomical Algorithms* (1998), accurate to ~0.01°
- **Moon**: Same formulae as Sun with additional corrections, accurate to ~0.1°

These are low-precision algorithms. For high-precision applications (within 1 arcsecond), use specialized ephemeris libraries.

## Output Styles

Five output styles are provided in `src/thelemic.rs`:

1. **Long** — Full form: "Anno V:xii, dies Mercurii, ☉ ~1°31' Capricorn, ☽ ~21°26' Gemini" (the tilde ~ marks the positions as approximate)
2. **Traditional** — Latin form "Sol in..."/"Luna in..." with genitive sign names: "Sol in Capricorni 1°31', Luna in Geminorum 21°26', dies Mercurii, Anno V:xii"
3. **Concise** — Symbolic form with glyphs: "☉ ♑ 1°31', ☽ ♊ 21°26', dies Mercurii, Anno V:xii"
4. **Symbolic** — Only glyphs and degree positions (no sign names, no Latin weekday): "♑ 1°31', ♊ 21°26', ☿, Anno V:xii"
5. **Short** — Abbreviated form: "Sol Capricorn 1°31', Luna Gemini 21°26', dies Mercurii, Anno V:xii"

## References

- Meeus, Jean. *Astronomical Algorithms*, 2nd edition (1998), Willmann-Bell, ISBN 0-943396-61-1.
- "The Book of the Law" (Liber AL vel Legis), I:37, 41.
- Crowley, Aleister. *The Book of Thoth*, p. 597.


## Stack

Little Rust project generated via this AI stack:

- Engine: incoai/splash
- Model: mlx-community/Qwen4-35B-A3B-4bit
- Opencode 
- Opencode plugin for Visual Studio Code

Love is the law, love under will.
