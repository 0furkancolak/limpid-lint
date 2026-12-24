//! Recognises files that belong to a test module declared elsewhere: `#[cfg(test)] mod checks;`.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use syn::{Item, ItemMod};

use crate::reader::Reader;
use crate::source;
use crate::test_code::is_cfg_test;

/// Files that can declare the modules next to them.
const DIRECTORY_MODULES: [&str; 3] = ["mod.rs", "lib.rs", "main.rs"];

#[derive(Clone, Copy, PartialEq)]
enum ModuleKind {
    Test,
    Normal,
}

/// The `mod name;` lines of one file.
type Declarations = HashMap<String, ModuleKind>;

pub struct TestFiles<'reader> {
    reader: &'reader Reader,
    /// Many files share a parent, so each parent is read once. Unreadable ones declare nothing.
    parents: HashMap<PathBuf, Declarations>,
}

impl<'reader> TestFiles<'reader> {
    pub fn new(reader: &'reader Reader) -> Self {
        Self { reader, parents: HashMap::new() }
    }

    /// Follows the declarations upwards: a file below a test module is test code too.
    /// Every step leads to a parent directory or a crate root, so this ends.
    pub fn contain(&mut self, file: &Path) -> bool {
        let mut current = file.to_owned();
        while let Some((parent, kind)) = self.declaration_of(&current) {
            if kind == ModuleKind::Test {
                return true;
            }
            current = parent;
        }
        false
    }

    fn declaration_of(&mut self, file: &Path) -> Option<(PathBuf, ModuleKind)> {
        let (module, directory) = module_location(file)?;
        possible_parents(directory).into_iter().find_map(|parent| {
            let kind = *self.declarations(&parent).get(module)?;
            Some((parent, kind))
        })
    }

    fn declarations(&mut self, parent: &Path) -> &Declarations {
        let reader = self.reader;
        self.parents.entry(parent.to_owned()).or_insert_with(|| {
            let text = reader.read(parent).unwrap_or_default();
            source::parse(&text).map(|parsed| find_declarations(&parsed.ast)).unwrap_or_default()
        })
    }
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

fn find_declarations(file: &syn::File) -> Declarations {
    let mut declarations = Declarations::new();
    for item in &file.items {
        if let Item::Mod(module @ ItemMod { content: None, .. }) = item {
            let name = module.ident.to_string();
            let kind =
                declarations.entry(name.trim_start_matches("r#").to_owned()).or_insert(ModuleKind::Test);
            // A module that is declared twice is a test only if both declarations say so.
            if !module.attrs.iter().any(is_cfg_test) {
                *kind = ModuleKind::Normal;
            }
        }
    }
    declarations
}
