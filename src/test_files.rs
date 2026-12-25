//! Recognises files that belong to a test module declared elsewhere: `#[cfg(test)] mod checks;`,
//! also with `#[path = "..."]`.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

use syn::{Attribute, Expr, ExprLit, Item, ItemMod, Lit, Meta};

use crate::reader::Reader;
use crate::source;
use crate::test_code::is_cfg_test;

/// Files that can declare the modules next to them.
const DIRECTORY_MODULES: [&str; 3] = ["mod.rs", "lib.rs", "main.rs"];

/// Where a declaration with `#[path]` is looked for, counted from the file upwards.
const SEARCHED_DIRECTORIES: usize = 2;

#[derive(Clone, Copy, PartialEq)]
enum ModuleKind {
    Test,
    Normal,
}

/// The `mod name;` lines of one file.
#[derive(Default)]
struct Declarations {
    by_name: HashMap<String, ModuleKind>,
    /// Modules with `#[path = "..."]`, by the file they name.
    by_path: HashMap<PathBuf, ModuleKind>,
}

pub struct TestFiles<'reader> {
    reader: &'reader Reader,
    /// Many files share a parent, so each parent is read once. Unreadable ones declare nothing.
    parents: HashMap<PathBuf, Declarations>,
    /// The Rust files in a directory.
    directories: HashMap<PathBuf, Vec<PathBuf>>,
}

impl<'reader> TestFiles<'reader> {
    pub fn new(reader: &'reader Reader) -> Self {
        Self { reader, parents: HashMap::new(), directories: HashMap::new() }
    }

    /// Follows the declarations upwards: a file below a test module is test code too.
    pub fn contain(&mut self, file: &Path) -> bool {
        // With `#[path]` two files can declare each other.
        let mut visited = HashSet::new();
        let mut current = file.to_owned();
        while visited.insert(current.clone()) {
            let declaration =
                self.declaration_by_name(&current).or_else(|| self.declaration_by_path(&current));
            match declaration {
                Some((_, ModuleKind::Test)) => return true,
                Some((parent, ModuleKind::Normal)) => current = parent,
                None => return false,
            }
        }
        false
    }

    fn declaration_by_name(&mut self, file: &Path) -> Option<(PathBuf, ModuleKind)> {
        let (module, directory) = module_location(file)?;
        possible_parents(directory).into_iter().find_map(|parent| {
            let kind = *self.declarations(&parent).by_name.get(module)?;
            Some((parent, kind))
        })
    }

    /// Any file could name this one. Looking next to it and one directory further up finds the
    /// usual cases, `#[path = "parser_tests.rs"]` and `#[path = "tests/parser.rs"]`.
    fn declaration_by_path(&mut self, file: &Path) -> Option<(PathBuf, ModuleKind)> {
        let directories = file.ancestors().skip(1).take(SEARCHED_DIRECTORIES);
        for directory in directories {
            for candidate in self.rust_files(directory) {
                if let Some(kind) = self.declarations(&candidate).by_path.get(file).copied() {
                    return Some((candidate, kind));
                }
            }
        }
        None
    }

    fn rust_files(&mut self, directory: &Path) -> Vec<PathBuf> {
        let files = self.directories.entry(directory.to_owned()).or_insert_with(|| {
            let entries = fs::read_dir(directory).into_iter().flatten().flatten();
            let mut files: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
            files.retain(|path| path.extension().is_some_and(|extension| extension == "rs"));
            files.sort();
            files
        });
        files.clone()
    }

    fn declarations(&mut self, parent: &Path) -> &Declarations {
        let reader = self.reader;
        self.parents.entry(parent.to_owned()).or_insert_with(|| {
            let text = reader.read(parent).unwrap_or_default();
            source::parse(&text).map(|parsed| Declarations::find(&parsed.ast, parent)).unwrap_or_default()
        })
    }
}

impl Declarations {
    fn find(file: &syn::File, path: &Path) -> Self {
        let mut declarations = Self::default();
        for item in &file.items {
            if let Item::Mod(module @ ItemMod { content: None, .. }) = item {
                let is_test = module.attrs.iter().any(is_cfg_test);
                let kind = if is_test { ModuleKind::Test } else { ModuleKind::Normal };
                declarations.add(module, kind, path);
            }
        }
        declarations
    }

    /// A module that is declared twice is a test only if both declarations say so.
    fn add(&mut self, module: &ItemMod, kind: ModuleKind, declared_in: &Path) {
        let known = match module.attrs.iter().find_map(path_attribute) {
            Some(path) => self.by_path.entry(resolve(declared_in, Path::new(&path))).or_insert(kind),
            None => {
                let name = module.ident.to_string();
                self.by_name.entry(name.trim_start_matches("r#").to_owned()).or_insert(kind)
            }
        };
        if kind == ModuleKind::Normal {
            *known = kind;
        }
    }
}

/// The value of `#[path = "..."]`.
fn path_attribute(attribute: &Attribute) -> Option<String> {
    let Meta::NameValue(pair) = &attribute.meta else {
        return None;
    };
    match &pair.value {
        Expr::Lit(ExprLit { lit: Lit::Str(path), .. }) if pair.path.is_ident("path") => Some(path.value()),
        _ => None,
    }
}

/// Follows `path` from the directory of `declared_in`, without asking the file system.
fn resolve(declared_in: &Path, path: &Path) -> PathBuf {
    let mut resolved = declared_in.parent().unwrap_or(declared_in).to_owned();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            other => resolved.push(other),
        }
    }
    resolved
}

/// The module name of a file and the directory where its parent looks for it.
/// Crate roots have no parent.
fn module_location(file: &Path) -> Option<(&str, &Path)> {
    let directory = file.parent()?;
    match file.file_name().and_then(OsStr::to_str)? {
        "lib.rs" | "main.rs" => None,
        "mod.rs" => Some((directory.file_name()?.to_str()?, directory.parent()?)),
        name => Some((name.strip_suffix(".rs")?, directory)),
    }
}

/// `src/parser/token.rs` is declared in `src/parser/mod.rs` or `src/parser.rs`.
fn possible_parents(directory: &Path) -> Vec<PathBuf> {
    let mut parents = DIRECTORY_MODULES.map(|name| directory.join(name)).to_vec();
    if let Some(name) = directory.file_name() {
        let mut file_name = name.to_owned();
        file_name.push(".rs");
        parents.push(directory.with_file_name(file_name));
    }
    parents
}
