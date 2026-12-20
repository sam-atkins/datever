# Versioning

## The DateVer scheme

A version is `YYYY.MM.DD.N`:

- `YYYY.MM.DD` — the release date.
- `N` — a zero-indexed build number for that day: `.0` is the day's first
  build, `.1` the second, and so on.

It is a flavor of calendar versioning: versions are chronological by
construction, and multiple releases on the same day are distinguished by `N`.

Given the current version and today's date, the next version is:

| Current                      | Next              |
| ---------------------------- | ----------------- |
| `2026.12.20.3` (dated today)  | `2026.12.20.4`    |
| `2026.12.19.7` (dated earlier)| today's `.0`      |
| Bare date, or no input        | today's `.0`      |

That is the whole job of the CLI — the rules are specified in
[architecture.md](architecture.md#next-version-rules).

## How `datever` versions itself

Cargo's `package.version` field only accepts semver, which cannot express
`2026.12.20.3`. So the crate keeps two version fields in `Cargo.toml`:

- `version = "0.1.0"` — the semver placeholder cargo requires; not
  user-visible.
- `[package.metadata].datever = "2026.12.20.0"` — the real, user-facing
  version.

`build.rs` reads the metadata field at compile time and exports it as the
`DATEVER_VERSION` env var, which clap reports via `--version`. Cargo ignores
unknown keys under `[package.metadata]` (no "unused manifest key" warnings),
and `cargo:rerun-if-changed=Cargo.toml` keeps the value fresh after edits.

## Bumping

When cutting a release, set `[package.metadata].datever` to the next version.
The tool computes it for you:

```console
$ just show-version
datever 2026.12.20.0
$ cargo run --quiet -- 2026.12.20.0
2026.12.20.1
```

Then edit `Cargo.toml`: bump the trailing `N` for same-day releases, or move
to the new date's `.0` when releasing on a later day. Leave the semver
`version` field untouched.
