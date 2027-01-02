//! The search for files along `TEXINPUTS`, `TEXFONTS` and `TEXFORMATS`.
//!
//! How TeX looks for its files, after TeX Live's kpathsea. engine/tex/names.ch
//! declares the routines and calls them.
//!
//! A file is looked for in the current directory and then in the directories
//! of an environment variable: `TEXINPUTS`, `TEXFONTS` or `TEXFORMATS`. A
//! directory that ends in two slashes stands for the whole tree below it, as
//! in `TEXINPUTS=/usr/share/texlive/texmf-dist/tex//`. The configuration files
//! of TeX Live are not read, so there are no other places.

use crate::Tex;
use crate::config::FILE_NAME_SIZE;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The endings that kpathsea knows for a TeX input file. A name that has one
/// is tried as it is first; any other name is tried with `.tex` first.
const INPUT_ENDINGS: [&str; 10] = [".tex", ".sty", ".cls", ".fd", ".aux", ".bbl", ".def", ".clo", ".ldf", ".box"];

/// One place of a search path.
pub enum Place {
    Directory(PathBuf),
    /// The files of a tree by their names, each with the paths to it.
    Tree(HashMap<String, Vec<PathBuf>>),
}

/// The search paths that have been used, by their environment variables. A
/// tree is read once, when it is first needed.
#[derive(Default)]
pub struct SearchPaths(HashMap<&'static str, Vec<Place>>);

impl SearchPaths {
    pub(crate) fn places(&mut self, variable: &'static str) -> &[Place] {
        self.0.entry(variable).or_insert_with(|| {
            let path = std::env::var_os(variable).unwrap_or_default();
            let directories = std::env::split_paths(&path).filter(|d| !d.as_os_str().is_empty());
            directories
                .map(|d| match d.to_string_lossy().strip_suffix("//") {
                    Some(root) => Place::Tree(tree(Path::new(root))),
                    None => Place::Directory(d),
                })
                .collect()
        })
    }

    /// The first file of the path that has one of the names. The path to a
    /// file in the current directory is its name.
    pub(crate) fn find(&mut self, variable: &'static str, names: &[String]) -> Option<PathBuf> {
        let is_file = |p: &PathBuf| p.is_file();
        if let Some(here) = names.iter().map(PathBuf::from).find(is_file) {
            return Some(here);
        }
        if names.iter().any(|n| is_explicit(n)) {
            return None;
        }
        self.places(variable).iter().find_map(|place| match place {
            Place::Directory(d) => names.iter().map(|n| d.join(n)).find(is_file),
            Place::Tree(files) => names.iter().find_map(|n| {
                let last = Path::new(n).file_name()?.to_str()?;
                files.get(last)?.iter().find(|p| p.ends_with(n)).cloned()
            }),
        })
    }
}

/// Whether a name says itself where the file is, so that it is looked for
/// nowhere else.
pub(crate) fn is_explicit(name: &str) -> bool {
    ["/", "./", "../"].iter().any(|start| name.starts_with(start))
}

/// The files below a directory. Directories are read in the order of their
/// names, and the files of one before those below it.
pub(crate) fn tree(root: &Path) -> HashMap<String, Vec<PathBuf>> {
    let mut files: HashMap<String, Vec<PathBuf>> = HashMap::new();
    let mut directories = vec![root.to_owned()];
    while let Some(directory) = directories.pop() {
        let Ok(entries) = directory.read_dir() else { continue };
        let mut below = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let is_directory = match entry.file_type() {
                Ok(kind) if !kind.is_symlink() => kind.is_dir(),
                _ => path.is_dir(),
            };
            if is_directory {
                below.push(path);
            } else if let Ok(name) = entry.file_name().into_string() {
                files.entry(name).or_default().push(path);
            }
        }
        below.sort_by(|a, b| b.cmp(a));
        directories.extend(below);
    }
    files
}

/// The names to try for a TeX input file.
pub(crate) fn input_names(name: String) -> Vec<String> {
    let with_tex = format!("{name}.tex");
    if INPUT_ENDINGS.iter().any(|e| name.ends_with(e)) {
        vec![name, with_tex]
    } else {
        vec![with_tex, name]
    }
}

impl Tex {
    /// Look for the file that `name_of_file` stands for and put the path to
    /// it there. When there is none, `name_of_file` stays as it is.
    pub(crate) fn find(&mut self, variable: &'static str, names: impl Fn(String) -> Vec<String>) -> bool {
        let given = &self.files.name_of_file[..self.files.name_length as usize];
        let names = names(String::from_utf8_lossy(given).into_owned());
        let Some(path) = self.external.paths.find(variable, &names) else { return false };
        let path = path.to_string_lossy();
        if path.len() > FILE_NAME_SIZE as usize {
            return false;
        }
        self.files.name_is_local = names.iter().any(|n| *n == path) && !is_explicit(&path);
        self.files.name_of_file.fill(b' ');
        self.files.name_of_file[..path.len()].copy_from_slice(path.as_bytes());
        self.files.name_length = path.len() as _;
        true
    }
}
