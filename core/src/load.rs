//! Contains the functions to load Ledger file,
//! with recursively resolving the `include` directives.

// Re-exported because it appears in the public [`Loader`] API (see
// [`Loader::with_error_renderer`]); lets downstream crates name the type
// without pinning their own (possibly mismatched) annotate-snippets
// dependency.
pub use annotate_snippets::Renderer;

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use crate::{parse, syntax};

mod fs;

pub use fs::{FakeFileSystem, FileSystem, ProdFileSystem};

/// Error caused by [Loader::load].
#[derive(thiserror::Error, Debug)]
pub enum LoadError {
    #[error("failed to perform IO on file {1}")]
    IO(#[source] std::io::Error, PathBuf),
    #[error("failed to parse file {1}")]
    Parse(#[source] parse::ParseError, PathBuf),
    #[error("loading file path {0} doesn't have parent, maybe filesystem root is passed")]
    RootLoadingPath(PathBuf),
    #[error("invalid Unicode path is not supported: {0}")]
    InvalidUnicodePath(String),
    #[error("invalid glob pattern specified")]
    InvalidIncludeGlob(#[from] glob::PatternError),
    #[error("failed to match glob pattern")]
    GlobFailure(#[from] glob::GlobError),
    #[error("file {0} includes itself, directly or via other files")]
    IncludeCycle(PathBuf),
}

/// Loader is an object to keep loading a given file and may recusrively load them as `repr::LedgerEntry`,
/// with the metadata about filename or line/column to point the error in a user friendly manner.
pub struct Loader<F: FileSystem> {
    source: PathBuf,
    error_style: annotate_snippets::Renderer,
    filesystem: F,
}

/// Creates a new [`Loader`] instance with [`ProdFileSystem`].
pub fn new_loader(source: PathBuf) -> Loader<ProdFileSystem> {
    Loader::new(source, ProdFileSystem)
}

impl<F: FileSystem> Loader<F> {
    /// Create a new instance of `Loader` to load the given path.
    ///
    /// It might look weird to have the source path as a `Loader` member,
    /// but that would give future flexibility to support loading from stdio/network without include,
    /// or completely static one.
    pub fn new(source: PathBuf, filesystem: F) -> Self {
        Self {
            source,
            error_style: annotate_snippets::Renderer::styled(),
            filesystem,
        }
    }

    /// Create a new instance with the given `renderer`.
    pub fn with_error_renderer(self, renderer: annotate_snippets::Renderer) -> Self {
        Self {
            source: self.source,
            error_style: renderer,
            filesystem: self.filesystem,
        }
    }

    /// Returns a [`annotate_snippets::Renderer`] instance.
    pub(crate) fn error_style(&self) -> &annotate_snippets::Renderer {
        &self.error_style
    }

    /// Returns a `filesystem` reference.
    pub(crate) fn filesystem(&self) -> &F {
        &self.filesystem
    }

    /// Loads [syntax::LedgerEntry] and invoke callback on every entry,
    /// recursively resolving `include` directives.
    pub fn load<T, E, Deco>(&self, mut callback: T) -> Result<(), E>
    where
        T: FnMut(&Path, &parse::ParsedContext<'_>, &syntax::LedgerEntry<'_, Deco>) -> Result<(), E>,
        E: std::error::Error + From<LoadError>,
        Deco: syntax::decoration::Decoration,
    {
        let popts = parse::ParseOptions::default().with_error_style(self.error_style.clone());
        self.load_impl(&popts, &self.source, &mut Vec::new(), &mut callback)
    }

    fn load_impl<T, E, Deco>(
        &self,
        parse_options: &parse::ParseOptions,
        path: &Path,
        // files currently being loaded, to detect include cycle.
        // Including the same file twice from different files is not a cycle.
        loading: &mut Vec<F::FileId>,
        callback: &mut T,
    ) -> Result<(), E>
    where
        T: FnMut(&Path, &parse::ParsedContext<'_>, &syntax::LedgerEntry<'_, Deco>) -> Result<(), E>,
        E: std::error::Error + From<LoadError>,
        Deco: syntax::decoration::Decoration,
    {
        let path: Cow<'_, Path> = F::canonicalize_path(path);
        let (id, content) = self
            .filesystem
            .load_file_utf8(&path)
            .map_err(|err| LoadError::IO(err, path.clone().into_owned()))?;
        if loading.contains(&id) {
            return Err(LoadError::IncludeCycle(path.into_owned()).into());
        }
        loading.push(id);
        for parsed in parse::parse_ledger(parse_options, &content) {
            let (ctx, entry) =
                parsed.map_err(|e| LoadError::Parse(e, path.clone().into_owned()))?;
            match &entry.statement {
                syntax::LedgerStatement::Include(p) => {
                    let include_path: PathBuf = p.0.as_ref().into();
                    let target: String = path
                        .as_ref()
                        .parent()
                        .ok_or_else(|| LoadError::RootLoadingPath(path.as_ref().to_owned()))?
                        .join(include_path)
                        .into_os_string()
                        .into_string()
                        .map_err(|x| {
                            LoadError::InvalidUnicodePath(format!("{}", PathBuf::from(x).display()))
                        })?;
                    let mut paths: Vec<PathBuf> = self.filesystem.glob(&target)?;
                    if paths.is_empty() {
                        return Err(LoadError::IO(
                            std::io::Error::new(
                                std::io::ErrorKind::NotFound,
                                format!("glob {} does not hit any files", target),
                            ),
                            PathBuf::from(target),
                        )
                        .into());
                    }
                    log::debug!("glob {} hit {} files", target, paths.len());
                    paths.sort_unstable();
                    for path in &paths {
                        self.load_impl(parse_options, path, loading, callback)?;
                    }
                    Ok(())
                }
                _ => callback(&path, &ctx, &entry),
            }?;
        }
        loading.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::{borrow::Borrow, collections::HashMap, path::Path, vec::Vec};

    use indoc::indoc;
    use maplit::hashmap;
    use pretty_assertions::assert_eq;

    /// Parses the expected entries, given as a fragment per contiguous run of
    /// entries the loader reports from one file.
    ///
    /// A fragment starts wherever the preceding `include` directive was, so its
    /// first entry's [`syntax::Separation`] cannot be derived from the fragment
    /// itself and is given explicitly.
    fn parse_static_ledger_entry(
        input: &[(&Path, syntax::Separation, &'static str)],
    ) -> Result<Vec<(PathBuf, syntax::plain::LedgerEntry<'static>)>, parse::ParseError> {
        let opts = parse::ParseOptions::default();
        input
            .iter()
            .flat_map(|(p, first_separation, content)| {
                parse::parse_ledger(&opts, content)
                    .enumerate()
                    .map(|(i, elem)| {
                        elem.map(|(_ctx, mut entry)| {
                            if i == 0 {
                                entry.separation = *first_separation;
                            }
                            (p.to_path_buf(), entry)
                        })
                    })
            })
            .collect()
    }

    /// Loads entries and compares them, in order, against `want`.
    ///
    /// Loaded entries borrow from the loader only within the callback, so they're
    /// compared there. `want` lives longer, which is fine as
    /// [`syntax::LedgerEntry`] is covariant over its lifetime.
    fn load_and_compare<L, F>(
        loader: L,
        want: &[(PathBuf, syntax::plain::LedgerEntry<'static>)],
    ) -> Result<(), LoadError>
    where
        L: Borrow<Loader<F>>,
        F: FileSystem,
    {
        let mut i = 0;
        loader.borrow().load(|path, _ctx, entry| {
            let Some((want_path, want_entry)) = want.get(i) else {
                panic!("unexpected extra entry at {}: {:?}", path.display(), entry);
            };
            assert_eq!(
                (want_path.as_path(), want_entry),
                (path, entry),
                "entry #{i}"
            );
            i += 1;
            Ok::<(), LoadError>(())
        })?;
        assert_eq!(want.len(), i, "fewer entries loaded than expected");
        Ok(())
    }

    #[test]
    fn load_valid_input_real_file() {
        let mut testdata_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        assert!(
            testdata_dir.pop(),
            "CARGO_MANIFEST_DIR={} must have parent dir",
            testdata_dir.display()
        );
        testdata_dir.push("testdata/load");
        testdata_dir = dunce::canonicalize(testdata_dir).unwrap();
        let root = testdata_dir.join("recursive.ledger");
        let child1 = testdata_dir.join("child1.ledger");
        let child2 = testdata_dir.join("sub").join("child2.ledger");
        let child3 = testdata_dir.join("child3.ledger");
        let child4 = testdata_dir.join("sub").join("child4.ledger");
        let want = parse_static_ledger_entry(&[
            (
                &root,
                syntax::Separation::Immediate,
                indoc! {"
            ; Demonstrates include feature including glob, parent dir, ...

            account Expenses:Grocery
                note スーパーマーケットで買ったやつ全部
                ; comment
                alias Expenses:CVS

            2024/01/01 Initial Balance
                Equity:Opening Balance                  -1000.00 CHF
                Assets:Bank:ZKB                          1000.00 CHF
            "},
            ),
            (
                &child2,
                syntax::Separation::Immediate,
                indoc! {"
            2024/01/01 * Complicated salary
                Income:Salary                          -3,000.00 CHF
                Assets:Bank:ZKB                         2,500.00 CHF
                Expenses:Income Tax                       312.34 CHF
                Expenses:Social Tax                        37.66 CHF
                Assets:Fixed:年金                         150.00 CHF
            "},
            ),
            (
                &child3,
                syntax::Separation::Immediate,
                indoc! {"
            2024/03/01 * SBB CFF FFS
                Assets:Bank:ZKB                            -5.60 CHF
                Expenses:Travel:Train                       5.60 CHF
            "},
            ),
            (
                &child2,
                // Follows a blank line after `include ../child3.ledger`.
                syntax::Separation::BlankLine,
                indoc! {"
            2024/01/25 ! RSU
                ; TODO: FMV not determined
                Income:RSU                    (-50.0000 * 100.23 USD)
                Expenses:Income Tax
                Assets:Broker                            40.0000 OKANE @ 100.23 USD
            "},
            ),
            (
                &child4,
                syntax::Separation::Immediate,
                indoc! {"
            2024/7/1 * Send money
                Assets:Bank:ZKB                         -1000.00 CHF
                Assets:Wire:Wise                         1000.00 CHF
            "},
            ),
            (
                &child1,
                // Follows a blank line after `include sub/child*.ledger`.
                syntax::Separation::BlankLine,
                indoc! {"
            2024/05/01 * Migros
                Expenses:Grocery                          -10.00 CHF
                Assets:Bank:ZKB                            10.00 CHF
            "},
            ),
        ])
        .expect("test input parse must not fail");
        load_and_compare(new_loader(root.clone()), &want).expect("failed to parse the test data");
    }

    #[test]
    fn load_valid_fake() {
        let fake = hashmap! {
            PathBuf::from("path/to/root.ledger") => indoc! {"
                include child1.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/child1.ledger") => indoc! {"
                include sub/*.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/sub/child2.ledger") => "".as_bytes().to_vec(),
            PathBuf::from("path/to/sub/child3.ledger") => indoc! {"
                ; comment here
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/sub/.unloaded.ledger") => indoc! {"
                completely invalid file, should not be loaded
            "}.as_bytes().to_vec(),
        };

        let want = parse_static_ledger_entry(&[(
            Path::new("path/to/sub/child3.ledger"),
            syntax::Separation::Immediate,
            indoc! {"
            ; comment here
            "},
        )])
        .expect("test input parse must not fail");

        load_and_compare(
            Loader::new(
                PathBuf::from("path/to/root.ledger"),
                FakeFileSystem::from(fake),
            ),
            &want,
        )
        .expect("parse failed");
    }

    fn load_fake(files: HashMap<PathBuf, Vec<u8>>) -> Result<usize, LoadError> {
        let mut count = 0;
        Loader::new(
            PathBuf::from("path/to/root.ledger"),
            FakeFileSystem::from(files),
        )
        .load(|_path, _ctx, _entry: &syntax::plain::LedgerEntry| {
            count += 1;
            Ok::<(), LoadError>(())
        })?;
        Ok(count)
    }

    #[test]
    fn load_fails_on_self_include_glob() {
        let fake = hashmap! {
            PathBuf::from("path/to/root.ledger") => indoc! {"
                include *.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/child.ledger") => "".as_bytes().to_vec(),
        };

        let got = load_fake(fake).expect_err("must fail");

        assert!(
            matches!(&got, LoadError::IncludeCycle(p) if p == Path::new("path/to/root.ledger")),
            "unexpected error: {got:?}"
        );
    }

    #[test]
    fn load_fails_on_indirect_include_cycle() {
        let fake = hashmap! {
            PathBuf::from("path/to/root.ledger") => indoc! {"
                include child.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/child.ledger") => indoc! {"
                include root.ledger
            "}.as_bytes().to_vec(),
        };

        let got = load_fake(fake).expect_err("must fail");

        assert!(
            matches!(&got, LoadError::IncludeCycle(p) if p == Path::new("path/to/root.ledger")),
            "unexpected error: {got:?}"
        );
    }

    #[test]
    fn load_fails_on_include_cycle_via_hard_link() {
        let dir = tempfile::tempdir().expect("tempdir must be created");
        let root = dir.path().join("root.ledger");
        let link = dir.path().join("link.ledger");
        std::fs::write(&root, "include link.ledger\n").expect("write must succeed");
        std::fs::hard_link(&root, &link).expect("hard link must be created");

        let got = new_loader(root)
            .load(|_path, _ctx, _entry: &syntax::plain::LedgerEntry| Ok::<(), LoadError>(()))
            .expect_err("must fail");

        assert!(
            matches!(&got, LoadError::IncludeCycle(p) if p.ends_with("link.ledger")),
            "unexpected error: {got:?}"
        );
    }

    /// A named pipe can be read only once, so opening it again would block forever.
    #[cfg(unix)]
    #[test]
    fn load_opens_named_pipe_only_once() {
        let dir = tempfile::tempdir().expect("tempdir must be created");
        let root = dir.path().join("root.fifo");
        let child = dir.path().join("child.fifo");
        let status = std::process::Command::new("mkfifo")
            .args([&root, &child])
            .status()
            .expect("mkfifo must run");
        assert!(status.success(), "mkfifo failed: {status}");
        let writers = [
            (root.clone(), "include child.fifo\n"),
            (child, "; comment\n"),
        ]
        .map(|(path, content)| std::thread::spawn(move || std::fs::write(path, content)));

        // Loads in another thread, so that a regression fails instead of hanging the test.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut count = 0;
            let result =
                new_loader(root).load(|_path, _ctx, _entry: &syntax::plain::LedgerEntry| {
                    count += 1;
                    Ok::<(), LoadError>(())
                });
            let _ = tx.send(result.map(|()| count));
        });
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("load must not block");

        assert_eq!(1, got.expect("must succeed"));
        for writer in writers {
            writer
                .join()
                .expect("writer must not panic")
                .expect("write must succeed");
        }
    }

    #[test]
    fn load_allows_same_file_included_twice() {
        let fake = hashmap! {
            PathBuf::from("path/to/root.ledger") => indoc! {"
                include a.ledger
                include b.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/a.ledger") => indoc! {"
                include common.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/b.ledger") => indoc! {"
                include common.ledger
            "}.as_bytes().to_vec(),
            PathBuf::from("path/to/common.ledger") => indoc! {"
                ; comment
            "}.as_bytes().to_vec(),
        };

        assert_eq!(2, load_fake(fake).expect("must succeed"));
    }

    #[test]
    fn load_non_existing_file() {
        let fake = hashmap! {
            PathBuf::from("/path/to/root.ledger") => indoc! {"
                ; foo
            "}.as_bytes().to_vec(),
        };

        let got_err = load_and_compare(
            Loader::new(
                PathBuf::from("/path/to/not_found.ledger"),
                FakeFileSystem::from(fake),
            ),
            &[],
        )
        .unwrap_err();

        match got_err {
            LoadError::IO(e, _) => assert!(
                e.kind() == std::io::ErrorKind::NotFound,
                "should cause NotFound IO error: got {:?}",
                e
            ),
            _ => panic!("unexpected error: {:?}", got_err),
        }
    }

    #[test]
    fn load_include_non_existing_file() {
        let fake = hashmap! {
            PathBuf::from("/path/to/root.ledger") => indoc! {"
                include non_existing.ledger
            "}.as_bytes().to_vec(),
        };

        let got_err = load_and_compare(
            Loader::new(
                PathBuf::from("/path/to/root.ledger"),
                FakeFileSystem::from(fake),
            ),
            &[],
        )
        .expect_err("parse failed");

        match got_err {
            LoadError::IO(e, _) => assert!(
                e.kind() == std::io::ErrorKind::NotFound,
                "should cause NotFound IO error: got {:?}",
                e
            ),
            _ => panic!("unexpected error: {:?}", got_err),
        }
    }
}
