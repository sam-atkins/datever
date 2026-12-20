# AGENTS.md

Notes for AI coding agents working in this repository.

`datever` is a small Rust CLI (edition 2024) that computes the next DateVer
(`YYYY.MM.DD.N`) version. All logic and tests live in `src/lib.rs`; the
binary in `src/main.rs` is a thin wrapper.

This file is a table of contents — details live in the docs below.

| Doc | Covers |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | Crate layout, data flow from args to output, parsing and next-version rules, testing approach |
| [docs/development.md](docs/development.md) | Toolchain prerequisites, cargo and just commands, code and commit conventions |
| [docs/versioning.md](docs/versioning.md) | The DateVer scheme, the crate's dual version fields in `Cargo.toml`, the bump procedure |

User-facing documentation is [README.md](README.md).

## Ground rules

One-liners here; details at the links.

- `just tidy` (clippy + fmt + tests) passes before a change is done — [development.md](docs/development.md#commands).
- Tests are date-independent unit tests in `src/lib.rs`, never clock-dependent — [development.md](docs/development.md#conventions).
- Commits use conventional style (`feat:`, `fix:`, `chore:`, `refactor:`) — [development.md](docs/development.md#conventions).
- The app's real version is `[package.metadata].datever` in `Cargo.toml`; never encode it in the semver `version` field — [versioning.md](docs/versioning.md#how-datever-versions-itself).
