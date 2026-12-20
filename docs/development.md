# Development

Everything needed to build, test, and change `datever`.

## Prerequisites

- Rust, recent stable (the crate uses edition 2024).
- [just](https://github.com/casey/just) for the recipes below.
- [jj](https://github.com/jj-vcs/jj) — the repository is a colocated jj/git
  working copy, so both `jj` and `git` commands work.

## Commands

Cargo directly:

```sh
cargo run -- 2026.12.20.0   # run the CLI
cargo test                  # unit tests (src/lib.rs)
cargo clippy                # lint
cargo fmt                   # format
```

Just recipes:

| Recipe                 | What it does                                       |
| ---------------------- | -------------------------------------------------- |
| `just test`            | `cargo test`                                       |
| `just lint`            | `cargo clippy`                                     |
| `just fmt`             | `cargo fmt`                                        |
| `just tidy`            | lint + fmt + test — run before finishing a change   |
| `just install`         | build in release mode and install to `$CARGO_HOME/bin` |
| `just show-version`    | print the app's own DateVer                         |
| `just dev [version]`   | run the CLI against a version                       |

## Conventions

- **Commits** follow the conventional-commit style seen in the history:
  `feat:`, `fix:`, `chore:`, `refactor:`.
- **Tests** are unit tests next to the code in `src/lib.rs`. They must not
  depend on the current date — pass explicit dates instead (see
  [architecture.md](architecture.md#testing)).
- **Lint/format** use vanilla `rustfmt`/`clippy` defaults; `just tidy` must be
  clean before a change is considered done.
- **Version bumps** touch `[package.metadata].datever` in `Cargo.toml`, never
  the semver `version` field — see [versioning.md](versioning.md).
