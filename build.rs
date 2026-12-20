//! Expose the DateVer version from `[package.metadata].datever` in Cargo.toml
//! as the `DATEVER_VERSION` compile-time env var, so the CLI's `--version`
//! can report the full `YYYY.MM.DD.N` version (cargo only makes the semver
//! `version` field available via `CARGO_PKG_VERSION`).

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");

    let manifest =
        fs::read_to_string(Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("Cargo.toml"))
            .expect("failed to read Cargo.toml");

    let datever = find_datever(&manifest).unwrap_or_else(|| {
        panic!("no `datever` version found under [package.metadata] in Cargo.toml")
    });

    println!("cargo:rustc-env=DATEVER_VERSION={datever}");
}

/// Find `datever = "..."` in the `[package.metadata]` table.
fn find_datever(manifest: &str) -> Option<String> {
    let mut in_metadata = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_metadata = line == "[package.metadata]";
        } else if in_metadata {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "datever" {
                    // Strip any trailing comment, then the quotes.
                    let value = value.split('#').next().unwrap_or(value).trim();
                    return Some(value.trim_matches('"').to_string());
                }
            }
        }
    }
    None
}
