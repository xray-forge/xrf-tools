//! Passes that draw a level's frame, grouped by the part of the frame they draw.
//!
//! A group holds its passes, built once for all views, its view stage where it has one, and a directory per feature
//! with that feature's unit, passes, parameters and uniforms. `view` holds what a view's units share, including the
//! `ViewFeature` trait, and `page` holds what is drawn around and over a view: the backdrop, the grid, helpers,
//! overlays and picking.

pub(crate) mod effects;
pub(crate) mod image;
pub(crate) mod lighting;
pub(crate) mod page;
pub(crate) mod scene;
pub(crate) mod tracing;
pub(crate) mod view;
pub(crate) mod weather;
