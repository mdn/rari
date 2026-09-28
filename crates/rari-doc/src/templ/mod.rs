//! # Module Overview
//!
//! This module serves as the entry point for various submodules that handle different aspects
//! of the parsing and rendering.

pub mod api;
pub mod api_name_index;
pub mod css_feature_index;
pub mod element_xref;
pub mod js_ref_index;
pub mod parser;
pub mod render;
pub mod templs;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use crate::error::DocError;
use crate::pages::page::{Page, PageReader};

/// An index and the paths of the pages it skipped.
type Partial<T> = (Arc<T>, Arc<[PathBuf]>);

/// Lazily built index over a tree of reference pages.
///
/// An index that skipped unreadable pages is kept only until one of them
/// reads again, so under `rari serve` a fixed page resolves without a restart.
struct ReferenceIndex<T> {
    complete: OnceLock<Arc<T>>,
    partial: Mutex<Option<Partial<T>>>,
}

impl<T> ReferenceIndex<T> {
    const fn new() -> Self {
        Self {
            complete: OnceLock::new(),
            partial: Mutex::new(None),
        }
    }

    /// Returns the cached index, or builds it. `build` also returns the paths
    /// of the pages it skipped.
    fn get_or_build(
        &self,
        build: impl FnOnce() -> Result<(T, Vec<PathBuf>), DocError>,
    ) -> Result<Arc<T>, DocError> {
        if let Some(index) = self.complete.get() {
            return Ok(Arc::clone(index));
        }
        let partial = self.partial.lock().unwrap().clone();
        if let Some((index, skipped)) = partial
            && !skipped.iter().any(|path| Page::read(path, None).is_ok())
        {
            return Ok(index);
        }
        let (built, skipped) =
            build().map_err(|error| DocError::ReferenceIndexError(Box::new(error)))?;
        let built = Arc::new(built);
        if skipped.is_empty() {
            self.partial.lock().unwrap().take();
            Ok(Arc::clone(self.complete.get_or_init(|| built)))
        } else {
            *self.partial.lock().unwrap() = Some((Arc::clone(&built), skipped.into()));
            Ok(built)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn reference_index_is_built_once_while_skipped_pages_stay_unreadable() {
        struct Case {
            name: &'static str,
            skipped: Vec<PathBuf>,
        }

        for Case { name, skipped } in [
            Case {
                name: "complete",
                skipped: vec![],
            },
            Case {
                name: "partial",
                skipped: vec![PathBuf::from("en-us/missing/index.md")],
            },
        ] {
            let index = ReferenceIndex::new();
            let builds = Cell::new(0);
            for _ in 0..3 {
                let built = index
                    .get_or_build(|| {
                        builds.set(builds.get() + 1);
                        Ok((name, skipped.clone()))
                    })
                    .unwrap();
                assert_eq!(*built, name);
            }
            assert_eq!(builds.get(), 1, "{name}");
        }
    }
}
