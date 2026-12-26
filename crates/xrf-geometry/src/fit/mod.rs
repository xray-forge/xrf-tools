//! Fits of axes and outlines to points in double precision, for boxes and planes as the SDK's exports fit them.

pub(crate) mod convex_hull_2d;
pub(crate) mod symmetric_eigen;

#[cfg(test)]
mod tests;
