#![doc = include_str!("../README.md")]

pub(crate) mod build;
pub(crate) mod heightfield;
pub(crate) mod mesh;
pub(crate) mod recast;
pub(crate) mod seam;
pub(crate) mod state;
pub(crate) mod tile;

#[cfg(test)]
mod tests;

pub use crate::build::navigation_mesh_builder::NavigationMeshBuilder;
pub use crate::heightfield::walkable_cell::WalkableCell;
pub use crate::heightfield::walkable_heightfield::WalkableHeightfield;
pub use crate::mesh::navigation_link::NavigationLink;
pub use crate::mesh::navigation_link_kind::NavigationLinkKind;
pub use crate::mesh::navigation_mesh::NavigationMesh;
pub use crate::mesh::navigation_polygon::NavigationPolygon;
pub use crate::mesh::navigation_polygon_id::NavigationPolygonId;
pub use crate::mesh::navigation_portal::NavigationPortal;
pub use crate::mesh::navigation_reachability::NavigationReachability;
