//! The README's install commands, read against the crate version.
//!
//! The `.deb` instructions name a release by version. A release bumps
//! `Cargo.toml` and nothing else updates the README, so the commands
//! would keep downloading the previous release. This test fails when
//! the two versions differ.

use std::fs;

const README: &str = "README.md";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Every version the README pins, with the text that introduced it.
///
/// A pin is a release tag in a download URL (`releases/download/v<X>/`)
/// or a package file name (`lmnc_<X>-`).
fn pins(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for marker in ["releases/download/v", "lmnc_"] {
        let mut rest = text;
        while let Some(at) = rest.find(marker) {
            let after = &rest[at + marker.len()..];
            let end = after
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(after.len());
            let version = after[..end].trim_end_matches('.');
            if !version.is_empty() {
                found.push((marker.to_string(), version.to_string()));
            }
            rest = after;
        }
    }
    found
}

#[test]
fn the_readme_pins_the_crate_version() {
    let readme = fs::read_to_string(README).expect("README.md");
    let pins = pins(&readme);
    assert!(
        pins.iter().any(|(m, _)| m == "lmnc_"),
        "{README} names no .deb file; update this test if the install section moved"
    );
    let stale: Vec<_> = pins.iter().filter(|(_, v)| v != VERSION).collect();
    assert!(
        stale.is_empty(),
        "{README} pins a version other than {VERSION} from Cargo.toml: {stale:?}. \
         Update the install commands in {README} to match."
    );
}

#[test]
fn every_pin_is_read() {
    let text = "wget https://example.test/releases/download/v0.0.1/lmnc_0.0.1-1_amd64.deb\n\
                sudo dpkg -i lmnc_0.0.2-1_amd64.deb\n\
                Any lmnc_*.deb file installs the same way.\n\
                The last release is lmnc_0.0.3.\n\
                lmnc_0.0.4";
    assert_eq!(
        pins(text),
        vec![
            ("releases/download/v".to_string(), "0.0.1".to_string()),
            ("lmnc_".to_string(), "0.0.1".to_string()),
            ("lmnc_".to_string(), "0.0.2".to_string()),
            ("lmnc_".to_string(), "0.0.3".to_string()),
            ("lmnc_".to_string(), "0.0.4".to_string()),
        ]
    );
}
