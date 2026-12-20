# datever

Compute the next DateVer (`YYYY.MM.DD.N`) version.

DateVer is a calendar-based versioning scheme: a version encodes the release
date plus a zero-indexed build number for that day, so `2026.12.20.3` means
"the fourth build on December 20, 2026". Given your current version — or just
a date, or nothing at all — `datever` prints the next one.

## Installation

From a checkout of this repository — a release build, installed to
`$CARGO_HOME/bin`:

```sh
cargo install --locked --path .   # or: just install
```

Or run it in place via [just](https://github.com/casey/just):

```sh
just dev 2026.12.20.0
```

## Usage

No argument — today's first build:

```console
$ datever
2026.12.20.0
```

A version dated today — increment the build number:

```console
$ datever 2026.12.20.0
2026.12.20.1
```

A version from an earlier day — restart at today's first build:

```console
$ datever 2026.12.19.7
2026.12.20.0
```

As JSON:

```console
$ datever --json 2026.12.20.3
{"build":4,"date":"2026-12-20","input":"2026.12.20.3","version":"2026.12.20.4"}
```

`--version` reports `datever`'s own DateVer (see
[docs/versioning.md](docs/versioning.md)):

```console
$ datever --version
datever 2026.12.20.0
```

### Accepted input formats

| Format         | Example       | Carries a build number? |
| -------------- | ------------- | ----------------------- |
| `YYYY.MM.DD.N` | `2026.12.20.3` | yes                     |
| `YYYY.MM.DD`   | `2026.12.20`   | no                      |
| `YYYY-MM-DD`   | `2026-12-20`   | no                      |
| `YYYYMMDD`     | `20261220`     | no                      |
| *(omitted)*    | —             | defaults to today's `.0` |

### How the next version is chosen

- Input version is dated **today** and carries a build number → **increment**
  the build number.
- Anything else — an older date, a bare date, or no input → **today's first
  build** (`.0`).

Invalid input (impossible dates, wrong shapes, two-digit years) fails with a
message on stderr and a non-zero exit code.

## Development

```sh
just tidy   # clippy + fmt + tests
```

Repository docs: [AGENTS.md](AGENTS.md) is the table of contents, with
details in [architecture](docs/architecture.md),
[development](docs/development.md), and [versioning](docs/versioning.md).
