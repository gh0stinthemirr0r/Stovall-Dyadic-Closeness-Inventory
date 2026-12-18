//! Turns the canonical item bank into a checked constant.
//!
//! The released instrument freezes twelve ordered domains with three
//! statements each. A bank of any other shape stops the build, so a change in
//! order or wording cannot slip in without a reviewed instrument version.

use std::{env, fmt::Write as _, fs, path::PathBuf};

use serde_json::Value;

const DOMAINS: usize = 12;
const STATEMENTS: usize = 3;

fn text<'a>(entry: &'a Value, key: &str, index: usize) -> &'a str {
    entry
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| panic!("item bank entry {} needs a non-empty \"{key}\"", index + 1))
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let bank_path = manifest.join("../../02_Forms/Item_Bank.json");
    println!("cargo:rerun-if-changed={}", bank_path.display());
    println!("cargo:rerun-if-changed=build.rs");

    let raw = fs::read_to_string(&bank_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", bank_path.display()));
    let bank: Value = serde_json::from_str(&raw).expect("item bank must be valid JSON");
    let entries = bank.as_array().expect("item bank must be an array");
    assert_eq!(
        entries.len(),
        DOMAINS,
        "SDCI 0.1 has exactly {DOMAINS} ordered domains"
    );

    let mut out = String::from("pub const DOMAINS: [Domain; 12] = [\n");
    for (index, entry) in entries.iter().enumerate() {
        let items = entry
            .get("items")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("item bank entry {} needs \"items\"", index + 1));
        assert_eq!(
            items.len(),
            STATEMENTS,
            "domain {} must have exactly {STATEMENTS} statements",
            index + 1
        );
        let statements: Vec<&str> = items
            .iter()
            .map(|item| {
                item.as_str()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| panic!("domain {} has an empty statement", index + 1))
            })
            .collect();
        writeln!(
            out,
            "    Domain {{ id: {}, name: {:?}, items: [{:?}, {:?}, {:?}], note: {:?}, prompt: {:?} }},",
            index + 1,
            text(entry, "name", index),
            statements[0],
            statements[1],
            statements[2],
            text(entry, "note", index),
            text(entry, "prompt", index),
        )
        .expect("write to string");
    }
    out.push_str("];\n");

    let target = PathBuf::from(env::var("OUT_DIR").expect("out dir")).join("item_bank.rs");
    fs::write(target, out).expect("write generated item bank");
}
