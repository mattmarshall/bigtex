//! Writes the translated programs as a Cargo workspace that people can read.
//!
//! ```text
//! export OUT VERSION [--file FROM TO]... [--program NAME PIECE...]...
//! ```
//!
//! `//web:rust.bzl` joins the pieces of a program to one file, which is too long for
//! GitHub to show. Here each piece is a file of the crate, each part of the WEB program,
//! which is a module, is one too, and so is what follows a line `// File: NAME` in a
//! piece. The text itself does not change, except for the indentation of the modules.

use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let mut next = |what: &str| args.next_if(|arg| !arg.starts_with("--")).ok_or(format!("{what} is missing"));
    let out = PathBuf::from(next("OUT")?);
    let version = next("VERSION")?;
    let mut members = vec!["pascal_rt".to_string()];
    while let Some(option) = args.next() {
        let mut values = vec![];
        while let Some(value) = args.next_if(|arg| !arg.starts_with("--")) {
            values.push(value);
        }
        match (option.as_str(), values.as_slice()) {
            ("--file", [from, to]) => write(&out.join(to), &fs::read_to_string(from)?)?,
            ("--program", [name, pieces @ ..]) if pieces.len() > 2 => {
                program(&out.join(name), pieces)?;
                write(&out.join(name).join("Cargo.toml"), &manifest(name, &version))?;
                members.push(name.clone());
            }
            _ => return Err(format!("{option} {values:?} is not understood").into()),
        }
    }
    write(&out.join(".gitignore"), "/target\n/Cargo.lock\n")?;
    write(&out.join("Cargo.toml"), &workspace(&members))
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or("a file needs a directory")?)?;
    Ok(fs::write(path, text)?)
}

/// The crate of one program. Its pieces are in the order in which Rust must read them,
/// because some define macros that later ones use; the last has `main`.
fn program(crate_dir: &Path, pieces: &[String]) -> Result<()> {
    let src = crate_dir.join("src");
    let mut root = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        let text = fs::read_to_string(piece)?;
        let path = Path::new(piece);
        // The prelude, the translated program and `main` make the root of the crate.
        if i < 2 || i + 1 == pieces.len() {
            let (rest, modules) = take_modules(&text)?;
            for (name, body) in modules {
                write(&src.join(name + ".rs"), &body)?;
            }
            root += &rest;
            continue;
        }
        let (head, files) = divide(&text);
        if files.is_empty() {
            let name = path.file_name().and_then(|name| name.to_str()).ok_or("a piece needs a name")?;
            write(&src.join(name), &text)?;
            root += &format!("include!(\"{name}\");\n");
        } else {
            let dir = path.file_stem().and_then(|name| name.to_str()).ok_or("a piece needs a name")?;
            root += &format!("\n{}\n", head.trim());
            for (name, body) in files {
                write(&src.join(dir).join(name), &body)?;
                root += &format!("include!(\"{dir}/{name}\");\n");
            }
        }
    }
    write(&src.join("main.rs"), &root)
}

/// Takes the bodies of the modules out of a file that prettyplease printed, which ends
/// each at the first line that is only `}`.
fn take_modules(text: &str) -> Result<(String, Vec<(String, String)>)> {
    let (mut rest, mut modules) = (String::new(), vec![]);
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let name = line.strip_prefix("pub mod ").and_then(|line| line.strip_suffix(" {"));
        let Some(name) = name else {
            rest += line;
            rest.push('\n');
            continue;
        };
        rest += &format!("pub mod {name};\n");
        let mut body = String::new();
        loop {
            match lines.next() {
                Some("}") => break,
                Some(line) => {
                    body += line.strip_prefix("    ").unwrap_or(line);
                    body.push('\n');
                }
                None => return Err(format!("module {name} has no end").into()),
            }
        }
        modules.push((name.to_string(), body));
    }
    Ok((rest, modules))
}

/// What stands before the first line `// File: NAME`, and what follows each.
fn divide(text: &str) -> (&str, Vec<(&str, String)>) {
    let mut parts = text.split("\n// File: ");
    let head = parts.next().unwrap_or("");
    let files = parts.filter_map(|part| part.split_once('\n'));
    (head, files.map(|(name, body)| (name, body.trim().to_string() + "\n")).collect())
}

fn manifest(name: &str, version: &str) -> String {
    // xpdf, which is in pdfTeX, is under these two versions of the GPL and no other.
    let license = if name == "pdftex" { "GPL-2.0-only OR GPL-3.0-only" } else { "GPL-2.0-or-later" };
    format!(
        "[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\nlicense = \"{license}\"\npublish = false\n\n\
         [dependencies]\npascal_rt = {{ path = \"../pascal_rt\" }}\n"
    )
}

fn workspace(members: &[String]) -> String {
    let members: String = members.iter().map(|name| format!("    \"{name}\",\n")).collect();
    format!(
        "[workspace]\nresolver = \"2\"\nmembers = [\n{members}]\n\n\
         # Arithmetic wraps around on overflow, as it does in TeX Live's C, and a document can\n\
         # depend on it. Without optimization TeX takes seconds to clear its tables.\n\
         [profile.dev]\nopt-level = 1\noverflow-checks = false\n\n\
         [profile.release]\nopt-level = 3\noverflow-checks = false\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_becomes_a_file() {
        let text = "use a::*;\npub mod part_01 {\n    //! Part 1\n    use super::*;\n    impl T {\n        fn f() {\n        }\n    }\n}\nconst B: u8 = 1;\n";
        let (rest, modules) = take_modules(text).unwrap();
        assert_eq!(rest, "use a::*;\npub mod part_01;\nconst B: u8 = 1;\n");
        let body = "//! Part 1\nuse super::*;\nimpl T {\n    fn f() {\n    }\n}\n";
        assert_eq!(modules, [("part_01".to_string(), body.to_string())]);
        assert!(take_modules("pub mod part_01 {\n    fn f() {}\n").is_err());
    }

    #[test]
    fn a_piece_is_divided_at_its_file_lines() {
        let (head, files) = divide("// C\n\n// File: a.rs\n\nfn a() {}\n\n// File: b.rs\n\nfn b() {}\n");
        assert_eq!(head, "// C\n");
        assert_eq!(files, [("a.rs", "fn a() {}\n".to_string()), ("b.rs", "fn b() {}\n".to_string())]);
        assert!(divide("fn a() {}\n").1.is_empty());
    }
}
