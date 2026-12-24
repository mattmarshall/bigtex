//! `json_to_rust` — read syn-serde JSON, deserialize to `syn::File`, format
//! via `prettyplease::unparse`, write to stdout.
//!
//! Usage: `json_to_rust <input.json>` (or `-` for stdin).
//!
//! Companion to `rust_to_json`. Together they close the Rust↔JSON loop the
//! Lean substrate (`Polyglot.Rust.RustAst`) operates over: source → JSON →
//! Lean transforms → JSON → formatted source.

use std::io::{Read, Write};

fn main() {
    if let Err(e) = run() {
        eprintln!("json_to_rust: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = match args.first().map(String::as_str) {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            s
        }
        Some(path) => std::fs::read_to_string(path)?,
    };

    // Bypass `syn_serde::json::from_str` so we can disable serde_json's
    // default 128-deep recursion limit — real Pascal subroutines emitted
    // by `Pascal.ToRustAst` nest deeper than that (TeX's typesetting
    // routines reach ~150). Requires the `unbounded_depth` feature on
    // serde_json (set in the workspace MODULE.bazel).
    use syn_serde::Syn;
    let mut deser = serde_json::Deserializer::from_str(&json);
    deser.disable_recursion_limit();
    let adapter: <syn::File as Syn>::Adapter = serde::Deserialize::deserialize(
        serde_stacker::Deserializer::new(&mut deser),
    )
    .map_err(|e| format!("syn_serde adapter: {e}"))?;
    let file: syn::File = Syn::from_adapter(&adapter);
    let formatted = prettyplease::unparse(&file);
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(formatted.as_bytes())?;
    Ok(())
}
