//! Contains the file system abstraction used by [`Loader`](super::Loader).

use std::{
    borrow::Cow,
    collections::HashMap,
    path::{self, Path, PathBuf},
};

use super::LoadError;

/// Interface to abstract file system.
/// Normally you want to use [ProdFileSystem].
///
/// This trait is sealed: it's only to name the file system [`Loader`](super::Loader) uses,
/// and can't be implemented outside of this crate.
pub trait FileSystem: FileSystemImpl {}

/// Identity of a file in [`ProdFileSystem`].
/// It keeps the file open, so that the identity won't be reused by another file.
#[derive(Debug, PartialEq, Eq)]
pub struct ProdFileId(same_file::Handle);

/// Actual interface of [`FileSystem`].
/// It isn't exported from [`super`], so that it's not a part of the public API.
pub trait FileSystemImpl {
    /// Identity of a file: two IDs are equal if and only if they are of the same file.
    type FileId: Eq;

    /// canonicalize the given path.
    fn canonicalize_path<'a>(path: &'a Path) -> Cow<'a, Path>;

    /// Opens the file only once, and returns its identity and UTF-8 content.
    /// `path` must be the result of [`Self::canonicalize_path`].
    fn load_file_utf8(&self, path: &Path) -> Result<(Self::FileId, String), std::io::Error>;

    /// Load the given path and returns it as UTF-8 String.
    fn file_content_utf8<P: AsRef<Path>>(&self, path: P) -> Result<String, std::io::Error>;

    /// Returns all paths matching the given glob.
    /// Paths can be in arbitrary order, and caller must sort it beforehand.
    fn glob(&self, pattern: &str) -> Result<Vec<PathBuf>, LoadError>;
}

/// [FileSystem] to regularly reads the files recursively in the local files.
pub struct ProdFileSystem;

impl FileSystem for ProdFileSystem {}

impl FileSystemImpl for ProdFileSystem {
    type FileId = ProdFileId;

    fn canonicalize_path<'a>(path: &'a Path) -> Cow<'a, Path> {
        dunce::canonicalize(path)
            .map(|x| {
                if x == path {
                    Cow::Borrowed(path)
                } else {
                    Cow::Owned(x)
                }
            })
            .unwrap_or_else(|x| {
                log::warn!(
                    "failed to canonicalize path {}, likeky to fail to load: {}",
                    path.display(),
                    x
                );
                path.into()
            })
    }

    fn load_file_utf8(&self, path: &Path) -> Result<(Self::FileId, String), std::io::Error> {
        let handle = same_file::Handle::from_file(std::fs::File::open(path)?)?;
        let content = std::io::read_to_string(handle.as_file())?;
        Ok((ProdFileId(handle), content))
    }

    fn file_content_utf8<P: AsRef<Path>>(&self, path: P) -> Result<String, std::io::Error> {
        std::fs::read_to_string(path)
    }

    fn glob(&self, pattern: &str) -> Result<Vec<PathBuf>, LoadError> {
        let paths: Vec<PathBuf> = glob::glob_with(pattern, glob_match_options())?
            .collect::<Result<Vec<_>, glob::GlobError>>()?;
        Ok(paths)
    }
}

const fn glob_match_options() -> glob::MatchOptions {
    glob::MatchOptions {
        case_sensitive: true,
        require_literal_separator: true,
        require_literal_leading_dot: true,
    }
}

/// [FileSystem] with given set of filename and content mapping.
/// It won't cause any actual file read.
pub struct FakeFileSystem(HashMap<PathBuf, Vec<u8>>);

impl From<HashMap<PathBuf, Vec<u8>>> for FakeFileSystem {
    fn from(value: HashMap<PathBuf, Vec<u8>>) -> Self {
        Self(value)
    }
}

impl FileSystem for FakeFileSystem {}

impl FileSystemImpl for FakeFileSystem {
    type FileId = PathBuf;

    fn canonicalize_path<'a>(path: &'a Path) -> Cow<'a, Path> {
        let mut components = Vec::new();
        for pc in path.components() {
            match pc {
                path::Component::CurDir => (),
                path::Component::ParentDir => {
                    if components.pop().is_none() {
                        log::warn!(
                            "failed to pop parent, maybe wrong path given: {}",
                            path.display()
                        );
                    }
                }
                path::Component::RootDir => components.push("/"),
                path::Component::Prefix(_) => log::info!("ignore prefix: {:?}", pc),
                path::Component::Normal(pc) => {
                    components.push(pc.to_str().unwrap_or("invalid-unicode-component"))
                }
            }
        }
        Cow::Owned(components.join("/").into())
    }

    fn load_file_utf8(&self, path: &Path) -> Result<(Self::FileId, String), std::io::Error> {
        let content = self.file_content_utf8(path)?;
        Ok((path.to_owned(), content))
    }

    fn file_content_utf8<P: AsRef<Path>>(&self, path: P) -> Result<String, std::io::Error> {
        let path = path.as_ref();
        self.0
            .get(path)
            .ok_or(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("fake file {} not found", path.display()),
            ))
            .and_then(|x| {
                String::from_utf8(x.clone())
                    .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
            })
    }

    fn glob(&self, pattern: &str) -> Result<Vec<PathBuf>, LoadError> {
        let pattern = glob::Pattern::new(pattern)?;
        let mut paths: Vec<PathBuf> = self
            .0
            .keys()
            .filter(|x| pattern.matches_path_with(x, glob_match_options()))
            .cloned()
            .collect();
        paths.sort_by(|x, y| y.cmp(x));
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn canonicalize_simple() {
        assert_eq!(
            FakeFileSystem::canonicalize_path(Path::new("path/to/file")),
            Cow::Owned::<Path>(PathBuf::from("path/to/file")),
        );
    }

    #[test]
    fn canonicalize_up_and_current() {
        assert_eq!(
            FakeFileSystem::canonicalize_path(Path::new("path/to/sub/./.././file")),
            Cow::Owned::<Path>(PathBuf::from("path/to/file")),
        );
    }
}
