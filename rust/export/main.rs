//! Writes the translated programs as a Cargo workspace that people can read.
//!
//! ```text
//! export OUT VERSION [--file FROM TO]... [--crate NAME DIR]...
//! ```
//!
//! DIR is what //rust/regroup makes of a program: its files, without a manifest.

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
            ("--crate", [name, dir]) => {
                copy(Path::new(dir), &out.join(name))?;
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

/// Copies the files of a directory, and those of the directories in it.
fn copy(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        // `metadata` follows the links that Bazel may put in place of files.
        if fs::metadata(entry.path())?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            write(&to, &fs::read_to_string(entry.path())?)?;
        }
    }
    Ok(())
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
    fn a_crate_is_copied_with_its_modules() {
        let scratch = std::env::temp_dir().join(format!("export-test-{}", std::process::id()));
        write(&scratch.join("a/src/lib.rs"), "pub mod b;\n").unwrap();
        write(&scratch.join("a/src/b/c.rs"), "fn c() {}\n").unwrap();
        copy(&scratch.join("a"), &scratch.join("out/tex")).unwrap();
        assert_eq!(fs::read_to_string(scratch.join("out/tex/src/lib.rs")).unwrap(), "pub mod b;\n");
        assert_eq!(fs::read_to_string(scratch.join("out/tex/src/b/c.rs")).unwrap(), "fn c() {}\n");
        fs::remove_dir_all(scratch).unwrap();
    }

    #[test]
    fn pdftex_has_the_terms_of_xpdf() {
        assert!(manifest("pdftex", "1.2.3").contains("version = \"1.2.3\""));
        assert!(manifest("pdftex", "1.2.3").contains("license = \"GPL-2.0-only OR GPL-3.0-only\""));
        assert!(manifest("tex", "1.2.3").contains("license = \"GPL-2.0-or-later\""));
    }
}
