//! A split's mesh as the SDK's exports and xrLC prepare it: packed into vertices, given tangents, cut into children
//! 16-bit indices reach, and ordered for the vertex cache.

pub(crate) mod mesh;
pub(crate) mod mesh_vertex;
pub(crate) mod mesh_vertex_bone;
pub(crate) mod packing;
pub(crate) mod split_partition;
pub(crate) mod tangent_basis;
pub(crate) mod tangent_directions;
pub(crate) mod vertex_cache_order;

#[cfg(test)]
mod tests;
