//! [migemo](https://www.kaoriya.net/software/cmigemo/) for the search bars:
//! a romaji query becomes a regex matching the Japanese it stands for, so
//! `ginkou` finds `資産:銀行`.
//!
//! The expansion runs in-process through the [`migemo`](::migemo) crate, a
//! Rust port of cmigemo over the same dictionary. Only the expansion lives
//! here; what the resulting pattern is matched against is up to the caller
//! (see [`Translator`](super::report::search::Translator)).

use std::cell::{Cell, OnceCell};
use std::fmt;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

/// Anything that can go wrong with migemo.
#[derive(thiserror::Error, Debug)]
pub enum MigemoError {
    #[error("failed to load the migemo dictionary{}", strict_hint(source, *strict))]
    LoadDictionary {
        #[source]
        source: ::migemo::Error,
        /// Whether it was loaded with `--migemo-strict`.
        strict: bool,
    },
    #[error("the migemo dictionary failed to load")]
    DictionaryUnavailable,
}

/// What to add to a dictionary load error to say that lenient loading might
/// have taken the file: only for a malformed file, not one that can't be read.
fn strict_hint(err: &::migemo::Error, strict: bool) -> &'static str {
    match err {
        ::migemo::Error::Io { .. } | ::migemo::Error::UnsupportedCompression { .. } => "",
        _ if strict => " (--migemo-strict=false repairs it as cmigemo does)",
        _ => "",
    }
}

impl MigemoError {
    /// Short tag for the search bar, which has one line to say what is wrong
    /// and still has the match count to show. Never shown in practice: the
    /// UI does not start without the dictionary.
    pub fn label(&self) -> &'static str {
        "[migemo failed]"
    }
}

/// Migemo run in-process by the [`migemo`](::migemo) crate, a Rust port of
/// cmigemo reading the same `migemo-dict` (or its static `migemo-sdict`): a
/// query is a plain function call.
///
/// The text dictionary takes a couple hundred milliseconds to load, so it is
/// loaded on a thread while the ledger is, and [`wait`](Self::wait)ed for
/// before the UI starts.
pub struct Migemo {
    /// Boxed: `Migemo` is hundreds of bytes inline, which would set the size
    /// of every `Translator`. `None` once it failed to load.
    migemo: OnceCell<Option<Box<::migemo::Migemo>>>,
    loading: Cell<Option<JoinHandle<Result<::migemo::Migemo, MigemoError>>>>,
}

impl fmt::Debug for Migemo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The dictionary is megabytes of trie.
        f.debug_struct("Migemo").finish_non_exhaustive()
    }
}

impl Migemo {
    /// Starts loading the dictionary at `path`.
    ///
    /// The conversion tables (romaji to kana and so on) are the crate's
    /// built-in ones, not the `*.dat` files next to the dictionary as cmigemo
    /// reads: Debian's are an older format that relies on cmigemo deriving
    /// `nk` → `んk` and `kk` → `っk` itself, which the crate does not, so
    /// `ginkou` would never reach 銀行.
    pub fn spawn_load(path: PathBuf, strict: bool) -> Self {
        let handle = std::thread::spawn(move || Self::load(&path, strict));
        Self {
            migemo: OnceCell::new(),
            loading: Cell::new(Some(handle)),
        }
    }

    fn load(path: &Path, strict: bool) -> Result<::migemo::Migemo, MigemoError> {
        let load = || {
            Ok(::migemo::Migemo::builder()
                .strict(strict)
                .dictionary_file(path)?
                .build())
        };
        load().map_err(|source| MigemoError::LoadDictionary { source, strict })
    }

    #[cfg(test)]
    fn loaded(migemo: ::migemo::Migemo) -> Self {
        Self {
            migemo: OnceCell::from(Some(Box::new(migemo))),
            loading: Cell::new(None),
        }
    }

    /// The loaded dictionary, waiting for it if it is still loading. Only the
    /// first call after a failed load says why.
    pub fn wait(&self) -> Result<&::migemo::Migemo, MigemoError> {
        if let Some(handle) = self.loading.take() {
            let loaded = handle
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            let (migemo, err) = match loaded {
                Ok(migemo) => (Some(Box::new(migemo)), None),
                Err(err) => (None, Some(err)),
            };
            // `loading` was full, so nothing has set `migemo` yet.
            let _ = self.migemo.set(migemo);
            if let Some(err) = err {
                return Err(err);
            }
        }
        self.migemo
            .get()
            .and_then(Option::as_deref)
            .ok_or(MigemoError::DictionaryUnavailable)
    }

    /// The regex `input` stands for, as migemo expands it, in `regex`-crate
    /// syntax.
    pub fn query(&self, input: &str) -> Result<String, MigemoError> {
        Ok(self.wait()?.query(input))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use assert_matches::assert_matches;

    /// A dictionary with just enough words to tell a romaji query expanded
    /// from one that did not.
    const TINY_DICT: &str = "ぎんこう\t銀行\nしさん\t資産\n";

    pub(crate) fn tiny_dict() -> Migemo {
        let dict = ::migemo::Dictionary::parse_strict(TINY_DICT).unwrap();
        Migemo::loaded(::migemo::Migemo::builder().dictionary(dict).build())
    }

    fn matches(pattern: &str, text: &str) -> bool {
        regex::RegexBuilder::new(pattern)
            .case_insensitive(true)
            .build()
            .unwrap_or_else(|err| panic!("`{pattern}` is not a regex: {err}"))
            .is_match(text)
    }

    #[test]
    fn dict_expands_romaji_into_the_words_it_reads_as() {
        let dict = tiny_dict();
        let pattern = dict.query("ginkou").unwrap();
        assert!(matches(&pattern, "資産:銀行"), "{pattern}");
        // The romaji itself stays one of the alternatives.
        assert!(matches(&pattern, "Assets:Ginkou"), "{pattern}");
        assert!(!matches(&pattern, "資産:現金"), "{pattern}");
        // A prefix already reaches the word, as incremental search needs.
        assert!(matches(&dict.query("gin").unwrap(), "銀行"));
    }

    /// The pattern feeds the `regex` crate, so what migemo treats as text must
    /// come out escaped.
    #[test]
    fn dict_escapes_regex_metacharacters() {
        let pattern = tiny_dict().query("a.b").unwrap();
        assert!(matches(&pattern, "a.b"), "{pattern}");
        assert!(!matches(&pattern, "axb"), "{pattern}");
    }

    #[test]
    fn spawn_load_reads_the_dictionary_in_the_background() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("migemo-dict");
        std::fs::write(&path, TINY_DICT).unwrap();
        let dict = Migemo::spawn_load(path, true);
        assert!(matches(&dict.query("ginkou").unwrap(), "銀行"));
    }

    #[test]
    fn spawn_load_reports_a_missing_file_once() {
        let dir = tempfile::tempdir().unwrap();
        let dict = Migemo::spawn_load(dir.path().join("missing"), true);
        let err = dict.wait().unwrap_err();
        assert_matches!(
            &err,
            MigemoError::LoadDictionary {
                source: ::migemo::Error::Io { .. },
                strict: true
            }
        );
        // No hint about strictness for a file that is not there.
        assert!(!err.to_string().contains("--migemo-strict"), "{err}");
        assert_matches!(dict.query("a"), Err(MigemoError::DictionaryUnavailable));
    }

    /// cmigemo drops a word containing NUL; strict loading refuses the file,
    /// and says how to load it anyway.
    #[test]
    fn strict_rejects_what_lenient_repairs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("migemo-dict");
        std::fs::write(&path, format!("{TINY_DICT}かね\t金\0\n")).unwrap();

        let err = Migemo::spawn_load(path.clone(), true).wait().unwrap_err();
        assert_matches!(
            &err,
            MigemoError::LoadDictionary {
                source: ::migemo::Error::Parse { line: 3, .. },
                strict: true
            }
        );
        assert!(err.to_string().contains("--migemo-strict=false"), "{err}");

        let lenient = Migemo::spawn_load(path, false);
        assert!(matches(&lenient.query("ginkou").unwrap(), "銀行"));
    }

    /// The real dictionary, which CI does not have:
    ///
    /// ```shell
    /// OKANE_TEST_MIGEMO_DICT=/usr/share/cmigemo/utf-8/migemo-dict cargo test
    /// ```
    #[test]
    fn real_dict_expands_a_romaji_query() {
        let Ok(path) = std::env::var("OKANE_TEST_MIGEMO_DICT") else {
            eprintln!("skipped: set OKANE_TEST_MIGEMO_DICT to a migemo-dict to run this");
            return;
        };
        let dict = Migemo::spawn_load(PathBuf::from(path), true);
        for (query, account) in [
            ("ginkou", "資産:銀行"),
            ("shisan", "資産"),
            ("gakkou", "学校"),
        ] {
            let pattern = dict.query(query).unwrap();
            assert!(
                matches(&pattern, account),
                "{query} expanded to `{pattern}`"
            );
        }
    }
}
