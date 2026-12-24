//! Where file contents come from.

use std::path::Path;

use crate::git::GitIndex;
use crate::source;

pub enum Reader {
    Disk,
    Index(GitIndex),
}

impl Reader {
    pub fn read(&self, path: &Path) -> Result<String, String> {
        match self {
            Self::Disk => source::read_limited(path),
            Self::Index(index) => index.read(path),
        }
    }
}
