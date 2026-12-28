//! Geometry steps shared by the skeleton and the static export: face corners, object bounds and detail levels.
//!
//! Packing, tangents, cutting and ordering a split come from `xrf-geometry`, shared with the level compiler.

pub(crate) mod child_levels;
pub(crate) mod object_bounds;
pub(crate) mod source;
