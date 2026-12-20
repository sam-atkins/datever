use std::error::Error;

use chrono::{Local, NaiveDate};
use clap::Parser;

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

/// Compute the next DateVer version (YYYY.MM.DD.N).
#[derive(Parser, Debug)]
// `--version` reports the app's own DateVer from `[package.metadata].datever`
// (wired up by build.rs), not cargo's semver-only package version.
#[command(version = env!("DATEVER_VERSION"), about, long_about = None)]
struct Cli {
    /// Current version or date, e.g. "2026.12.20.0", "20261220", or "2026-12-20" [default: today's .0]
    #[arg(value_name = "VERSION")]
    current: Option<String>,

    /// Print the result as a JSON object
    #[arg(long)]
    json: bool,
}

#[derive(Debug)]
pub struct Config {
    pub version: Option<String>,
    pub json: bool,
}

pub fn get_args() -> CliResult<Config> {
    let args = Cli::parse();
    Ok(Config {
        version: args.current,
        json: args.json,
    })
}

/// A version or date provided by the user.
#[derive(Debug, PartialEq, Eq)]
struct DateVerInput {
    date: NaiveDate,
    /// The day's build number, if the input format carried one.
    build: Option<u32>,
}

/// A full DateVer version: a date plus that day's build number.
#[derive(Debug, PartialEq, Eq)]
struct DateVer {
    date: NaiveDate,
    build: u32,
}

impl DateVer {
    /// The preferred rendering: `YYYY.MM.DD.N`.
    fn render(&self) -> String {
        format!("{}.{}", self.date.format("%Y.%m.%d"), self.build)
    }

    /// The version's date in ISO 8601, e.g. `2026-12-20`.
    fn iso(&self) -> String {
        self.date.format("%Y-%m-%d").to_string()
    }
}

/// Parse a user-supplied version or date.
///
/// Accepted formats:
/// - `YYYY.MM.DD.N` (dotted, with build number)
/// - `YYYY.MM.DD`   (dotted, bare date)
/// - `YYYYMMDD`     (compact)
/// - `YYYY-MM-DD`   (dashed)
fn parse_input(raw: &str) -> CliResult<DateVerInput> {
    let fail = |reason: &str| -> CliResult<DateVerInput> {
        Err(format!("invalid version `{raw}`: {reason}").into())
    };

    if raw.contains('.') {
        let parts: Vec<&str> = raw.split('.').collect();
        if !matches!(parts.len(), 3 | 4) {
            return fail("expected YYYY.MM.DD or YYYY.MM.DD.N");
        }
        let Some(date) = date_from_parts(parts[0], parts[1], parts[2]) else {
            return fail("not a valid date");
        };
        let build = match parts.get(3) {
            Some(n) => match n.parse::<u32>() {
                Ok(n) => Some(n),
                Err(_) => return fail("build number must be a non-negative integer"),
            },
            None => None,
        };
        Ok(DateVerInput { date, build })
    } else if raw.contains('-') {
        let parts: Vec<&str> = raw.split('-').collect();
        if parts.len() != 3 {
            return fail("expected YYYY-MM-DD (dashed dates carry no build number)");
        }
        let Some(date) = date_from_parts(parts[0], parts[1], parts[2]) else {
            return fail("not a valid date");
        };
        Ok(DateVerInput { date, build: None })
    } else {
        let compact = raw.len() == 8 && raw.bytes().all(|b| b.is_ascii_digit());
        if !compact {
            return fail("expected YYYYMMDD, YYYY-MM-DD, or YYYY.MM.DD[.N]");
        }
        let Some(date) = date_from_parts(&raw[0..4], &raw[4..6], &raw[6..8]) else {
            return fail("not a valid date");
        };
        Ok(DateVerInput { date, build: None })
    }
}

/// Build a date from year/month/day strings, requiring a 4-digit year.
fn date_from_parts(year: &str, month: &str, day: &str) -> Option<NaiveDate> {
    if year.len() != 4 || !year.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: i32 = year.parse().ok()?;
    if year < 1 {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month.parse().ok()?, day.parse().ok()?)
}

/// Compute the next version relative to `today`.
///
/// - No input: today's first release (`.0`).
/// - Input dated today that carries a build number: increment it.
/// - Anything else (a past date, or a bare date): today's first release.
fn next_version(input: Option<&DateVerInput>, today: NaiveDate) -> CliResult<DateVer> {
    match input {
        Some(DateVerInput {
            date,
            build: Some(n),
        }) if *date == today => Ok(DateVer {
            date: today,
            build: n
                .checked_add(1)
                .ok_or_else(|| format!("build number `{n}` is too large to increment"))?,
        }),
        _ => Ok(DateVer {
            date: today,
            build: 0,
        }),
    }
}

pub fn run(config: Config) -> CliResult<()> {
    let today = Local::now().date_naive();
    let input = config.version.as_deref().map(parse_input).transpose()?;
    let next = next_version(input.as_ref(), today)?;

    if config.json {
        println!(
            "{}",
            serde_json::json!({
                "input": config.version,
                "version": next.render(),
                "date": next.iso(),
                "build": next.build,
            })
        );
    } else {
        println!("{}", next.render());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn parses_dotted_with_build() {
        let v = parse_input("2026.12.20.0").unwrap();
        assert_eq!(v.date, date(2026, 12, 20));
        assert_eq!(v.build, Some(0));

        let v = parse_input("2026.12.20.42").unwrap();
        assert_eq!(v.build, Some(42));
    }

    #[test]
    fn parses_dotted_bare() {
        let v = parse_input("2026.12.20").unwrap();
        assert_eq!(v.date, date(2026, 12, 20));
        assert_eq!(v.build, None);
    }

    #[test]
    fn parses_compact() {
        let v = parse_input("20261220").unwrap();
        assert_eq!(v.date, date(2026, 12, 20));
        assert_eq!(v.build, None);
    }

    #[test]
    fn parses_dashed() {
        let v = parse_input("2026-12-20").unwrap();
        assert_eq!(v.date, date(2026, 12, 20));
        assert_eq!(v.build, None);
    }

    #[test]
    fn rejects_bad_input() {
        for raw in [
            "abc",
            "2026122",
            "202612201",
            "2026-12-20-0",
            "2026.12.20.0.1",
            "2026.13.20.0",
            "2026.12.32",
            "2026-13-20",
            "20261232",
            "26.12.20.0",
        ] {
            assert!(parse_input(raw).is_err(), "expected `{raw}` to be rejected");
        }
    }

    #[test]
    fn same_day_version_increments_build() {
        let today = date(2026, 12, 20);
        let v = DateVerInput {
            date: today,
            build: Some(0),
        };
        assert_eq!(
            next_version(Some(&v), today).unwrap(),
            DateVer {
                date: today,
                build: 1
            }
        );

        let v = DateVerInput {
            date: today,
            build: Some(41),
        };
        assert_eq!(
            next_version(Some(&v), today).unwrap(),
            DateVer {
                date: today,
                build: 42
            }
        );
    }

    #[test]
    fn old_date_resets_to_todays_zero() {
        let today = date(2026, 12, 20);
        let v = DateVerInput {
            date: date(2026, 12, 19),
            build: Some(7),
        };
        assert_eq!(
            next_version(Some(&v), today).unwrap(),
            DateVer {
                date: today,
                build: 0
            }
        );
    }

    #[test]
    fn bare_dates_normalize_to_todays_zero() {
        let today = date(2026, 12, 20);
        let bare_today = DateVerInput {
            date: today,
            build: None,
        };
        let bare_past = DateVerInput {
            date: date(2026, 12, 19),
            build: None,
        };
        let expected = DateVer {
            date: today,
            build: 0,
        };
        assert_eq!(next_version(Some(&bare_today), today).unwrap(), expected);
        assert_eq!(next_version(Some(&bare_past), today).unwrap(), expected);
        assert_eq!(next_version(None, today).unwrap(), expected);
    }

    #[test]
    fn build_overflow_errors() {
        let today = date(2026, 12, 20);
        let v = DateVerInput {
            date: today,
            build: Some(u32::MAX),
        };
        assert!(next_version(Some(&v), today).is_err());
    }

    #[test]
    fn renders_preferred_format() {
        let v = DateVer {
            date: date(2026, 12, 20),
            build: 1,
        };
        assert_eq!(v.render(), "2026.12.20.1");
        assert_eq!(v.iso(), "2026-12-20");

        let v = DateVer {
            date: date(2027, 1, 5),
            build: 0,
        };
        assert_eq!(v.render(), "2027.01.05.0");
    }
}
