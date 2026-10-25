//! The ```` ```bowery ```` block without the `tables` feature (EPIC-21).
//!
//! The same face as the real module, and nothing behind it: no block is
//! found, so every ```` ```bowery ```` fence renders as the code block it is
//! to `CommonMark`, byte for byte as before tables existed.

use std::path::Path;

use bower_core::prelude::BookSource;

use crate::publish::{RenderAsset, Target};
use crate::render::Renders;

/// No tables: this build does not link bowery.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tables;

impl Tables {
    /// Always no tables.
    ///
    /// # Errors
    ///
    /// Never.
    pub fn check(_book: &BookSource, _root: &Path) -> Result<Self, String> {
        Ok(Self)
    }

    /// Always no tables.
    ///
    /// # Errors
    ///
    /// Never.
    pub fn load(_root: &Path) -> Result<Self, String> {
        Ok(Self)
    }

    /// Nothing to replace.
    #[must_use]
    pub fn renders(&self, _target: Target, _site: Option<&str>) -> Renders {
        Renders::default()
    }

    /// Nothing to draw.
    #[must_use]
    pub fn stills(&self) -> Vec<RenderAsset> {
        Vec::new()
    }
}
