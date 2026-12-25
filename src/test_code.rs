//! Tells test code apart from the rest, so a rule can leave it alone.

use std::ffi::OsStr;
use std::ops::RangeInclusive;
use std::path::{Component, Path};

use proc_macro2::{LineColumn, Span};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, ImplItemFn, ItemFn, ItemImpl, ItemMod, Meta, Token};

#[cfg(test)]
mod tests;

const TEST_DIRECTORY: &str = "tests";

/// Known by their name, even when the parent file cannot be read.
const TEST_FILES: [&str; 2] = ["tests.rs", "test.rs"];

const TEST_ATTRIBUTES: [&str; 8] =
    ["test", "rstest", "fixture", "test_case", "test_matrix", "quickcheck", "wasm_bindgen_test", "bench"];

/// The parts of one file that only run as tests.
pub enum TestCode {
    WholeFile,
    Items(Vec<RangeInclusive<LineColumn>>),
}

impl TestCode {
    pub fn find(path: &Path, file: &syn::File) -> Self {
        if is_test_file(path) || file.attrs.iter().any(is_cfg_test) {
            return Self::WholeFile;
        }
        let mut finder = TestItemFinder { items: Vec::new() };
        finder.visit_file(file);
        Self::Items(finder.items)
    }

    pub fn contains(&self, position: LineColumn) -> bool {
        match self {
            Self::WholeFile => true,
            Self::Items(items) => items.iter().any(|item| item.contains(&position)),
        }
    }
}

fn is_test_file(path: &Path) -> bool {
    let has_test_name = path.file_name().is_some_and(|name| TEST_FILES.iter().any(|test| name == *test));
    let test_directory = Component::Normal(OsStr::new(TEST_DIRECTORY));
    has_test_name || path_in_package(path).components().any(|component| component == test_directory)
}

/// The part of `path` below the nearest `Cargo.toml`: a package that itself lives in some
/// directory called `tests` is not test code.
fn path_in_package(path: &Path) -> &Path {
    let package = path.ancestors().skip(1).find(|directory| directory.join("Cargo.toml").exists());
    let inside = package.and_then(|directory| path.strip_prefix(directory).ok());
    inside.unwrap_or(path)
}

struct TestItemFinder {
    items: Vec<RangeInclusive<LineColumn>>,
}

impl TestItemFinder {
    fn add_if_test(&mut self, attributes: &[Attribute], span: Span) {
        if attributes.iter().any(|attribute| is_cfg_test(attribute) || is_test_marker(attribute)) {
            self.items.push(span.start()..=span.end());
        }
    }
}

impl<'ast> Visit<'ast> for TestItemFinder {
    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.add_if_test(&node.attrs, node.span());
        visit::visit_item_mod(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.add_if_test(&node.attrs, node.span());
        visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        self.add_if_test(&node.attrs, node.span());
        visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        self.add_if_test(&node.attrs, node.span());
        visit::visit_impl_item_fn(self, node);
    }
}

/// The last part of the name decides, so `#[tokio::test]` and `#[rstest::rstest]` count too.
fn is_test_marker(attribute: &Attribute) -> bool {
    let name = attribute.path().segments.last();
    name.is_some_and(|name| TEST_ATTRIBUTES.iter().any(|known| name.ident == known))
}

pub fn is_cfg_test(attribute: &Attribute) -> bool {
    attribute.path().is_ident("cfg")
        && attribute.parse_args::<Meta>().is_ok_and(|condition| requires_test(&condition))
}

/// True for `test` and `all(test, ...)`, false for `not(test)` and `any(test, ...)`.
fn requires_test(condition: &Meta) -> bool {
    match condition {
        Meta::Path(path) => path.is_ident("test"),
        Meta::List(list) if list.path.is_ident("all") => {
            let parts = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated);
            parts.is_ok_and(|parts| parts.iter().any(requires_test))
        }
        _ => false,
    }
}
