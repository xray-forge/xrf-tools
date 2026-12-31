//! Progressive meshes by sliding windows.

pub(crate) mod progressive_collapse;
pub(crate) mod progressive_mesh;
pub(crate) mod progressive_point;
pub(crate) mod progressive_quadric;
pub(crate) mod progressive_shape;
pub(crate) mod progressive_triangle;
pub(crate) mod progressive_window;

#[cfg(test)]
mod tests;
