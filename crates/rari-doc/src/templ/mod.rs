//! # Module Overview
//!
//! This module serves as the entry point for various submodules that handle different aspects
//! of the parsing and rendering.

pub mod api;
pub mod api_name_index;
pub mod css_feature_index;
pub mod js_ref_index;
pub mod parser;
pub mod render;
pub mod templs;

use std::sync::{Arc, OnceLock};

use crate::error::DocError;

/// Lazily built index over a tree of reference pages.
struct ReferenceIndex<T> {
    complete: OnceLock<Arc<T>>,
}

impl<T> ReferenceIndex<T> {
    const fn new() -> Self {
        Self {
            complete: OnceLock::new(),
        }
    }

    /// Returns the cached index, or builds it.
    fn get_or_build(
        &self,
        build: impl FnOnce() -> Result<T, DocError>,
    ) -> Result<Arc<T>, DocError> {
        if let Some(index) = self.complete.get() {
            return Ok(Arc::clone(index));
        }
        let built = build().map_err(|error| DocError::ReferenceIndexError(Box::new(error)))?;
        Ok(Arc::clone(self.complete.get_or_init(|| Arc::new(built))))
    }
}
