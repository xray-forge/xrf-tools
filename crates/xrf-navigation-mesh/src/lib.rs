#![doc = include_str!("../README.md")]

pub(crate) mod build;
pub(crate) mod cluster;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod heightfield;
pub(crate) mod lookup;
pub(crate) mod mesh;
pub(crate) mod path;
pub(crate) mod recast;
pub(crate) mod seam;
pub(crate) mod search;
pub(crate) mod state;
pub(crate) mod tile;

#[cfg(test)]
mod tests;

pub use crate::build::navigation_mesh_builder::NavigationMeshBuilder;
pub use crate::heightfield::walkable_cell::WalkableCell;
pub use crate::heightfield::walkable_heightfield::WalkableHeightfield;
pub use crate::mesh::navigation_link::NavigationLink;
pub use crate::mesh::navigation_link_kind::NavigationLinkKind;
pub use crate::mesh::navigation_location::NavigationLocation;
pub use crate::mesh::navigation_mesh::NavigationMesh;
pub use crate::mesh::navigation_polygon::NavigationPolygon;
pub use crate::mesh::navigation_polygon_id::NavigationPolygonId;
pub use crate::mesh::navigation_portal::NavigationPortal;
pub use crate::mesh::navigation_raycast::NavigationRaycast;
pub use crate::path::navigation_filter::NavigationFilter;
pub use crate::path::navigation_leg::NavigationLeg;
pub use crate::path::navigation_obstacle::NavigationObstacle;
pub use crate::path::navigation_obstacles::NavigationObstacles;
pub use crate::path::navigation_path_search::NavigationPathSearch;
pub use crate::path::navigation_turn::NavigationTurn;
