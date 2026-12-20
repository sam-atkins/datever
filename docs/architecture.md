# Architecture

How the `datever` crate is put together.

## Layout

| Path         | Role                                                                                          |
| ------------ | --------------------------------------------------------------------------------------------- |
| `src/main.rs` | Thin binary: parse args, run, print errors on stderr, set exit code 1 on failure.              |
| `src/lib.rs`  | All real logic — CLI definition, input parsing, version computation, output — plus unit tests. |
| `build.rs`    | Extracts the crate's own DateVer from `Cargo.toml` at compile time (see [versioning.md](versioning.md)). |
| `Cargo.toml`  | Manifest; also carries the crate's own DateVer under `[package.metadata]`.                    |
| `justfile`    | Task recipes for build/test/lint chores (see [development.md](development.md)).               |

## Data flow

An invocation flows through four stages, all in `src/lib.rs`:

1. **Args** — `get_args()` uses clap's derive API (`struct Cli`) to produce a
   `Config { version: Option<String>, json: bool }`. `--version` reports the
   compile-time `DATEVER_VERSION` wired up by `build.rs`.
2. **Parse** — `parse_input()` turns the raw string into a `DateVerInput`: a
   `NaiveDate` plus the day's build number as `Option<u32>` (present only when
   the input format carried one).
3. **Compute** — `next_version(input, today)` applies the scheme's rules and
   returns a full `DateVer { date, build }`. It takes `today` as a parameter;
   only `run()` consults the clock (`Local::now()`), which keeps the function
   pure and unit-testable.
4. **Render** — `DateVer::render()` (`YYYY.MM.DD.N`) and `iso()`
   (`YYYY-MM-DD`) feed either the plain or the `--json` output.

Errors are `Box<dyn Error>` strings; `main` prints them on stderr and exits 1.

## Input parsing rules

`parse_input` dispatches on shape:

- Contains `.` → dotted: 3 parts (`YYYY.MM.DD`) or 4 (`YYYY.MM.DD.N`).
- Contains `-` → dashed: exactly `YYYY-MM-DD`; dashed dates carry no build
  number.
- Otherwise → compact: exactly 8 ASCII digits (`YYYYMMDD`).

All branches funnel through `date_from_parts()`, which requires a 4-digit
year ≥ 1 and a real calendar date (`NaiveDate::from_ymd_opt`), so
`2026.13.20` and `2026.12.32` are rejected.

## Next-version rules

| Input                                            | Result                                        |
| ------------------------------------------------ | --------------------------------------------- |
| Dated today, with build number                   | Same date, build + 1 (errors on `u32` overflow) |
| Anything else (older date, bare date, no input)  | Today, build 0                                |

## Testing

Tests live in `src/lib.rs` under `#[cfg(test)] mod tests`. They call
`parse_input`/`next_version` directly with explicit dates — nothing depends
on the wall clock. Keep it that way: new behavior gets a pure function or an
explicit parameter, never a call to `Local::now()` inside test-reachable
logic.
