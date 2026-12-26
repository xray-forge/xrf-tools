//! Simplification of a mesh into the few levels of detail a model is drawn from at a distance.

pub(crate) mod level_tolerance;
pub(crate) mod mesh_levels;
pub(crate) mod mesh_simplifier;
pub(crate) mod plane_quadric;
pub(crate) mod surface;
pub(crate) mod surface_collapse;

#[cfg(test)]
mod tests;
