//! Where file contents come from.

use std::path::Path;

use crate::git::Repository;
use crate::source;

pub enum Reader {
    Disk,
    Index(Repository),
}

impl Reader {
    pub fn read(&self, path: &Path) -> Result<String, String> {
        match self {
            Self::Disk => source::read_limited(path),
            Self::Index(repository) => repository.read(path),
        }
    }
}
