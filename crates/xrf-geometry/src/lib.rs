#![doc = include_str!("../README.md")]

pub(crate) mod fit;
pub(crate) mod mesh;
pub(crate) mod progressive;
pub(crate) mod ray;
pub(crate) mod simplify;
pub(crate) mod sky;
pub(crate) mod tracer;
pub(crate) mod triangle;
pub(crate) mod weld;

#[cfg(test)]
mod tests;

pub use crate::fit::convex_hull_2d::ConvexHull2d;
pub use crate::fit::symmetric_eigen::SymmetricEigen;
pub use crate::mesh::mesh::Mesh;
pub use crate::mesh::mesh_vertex::MeshVertex;
pub use crate::mesh::mesh_vertex_bone::MeshVertexBone;
pub use crate::mesh::packing::vertex_packer::VertexPacker;
pub use crate::mesh::packing::vertex_packing::VertexPacking;
pub use crate::mesh::split_partition::SplitPartition;
pub use crate::mesh::tangent_basis::TangentBasis;
pub use crate::mesh::tangent_directions::TangentDirections;
pub use crate::mesh::vertex_cache_order::VertexCacheOrder;
pub use crate::progressive::progressive_mesh::ProgressiveMesh;
pub use crate::progressive::progressive_point::ProgressivePoint;
pub use crate::progressive::progressive_window::ProgressiveWindow;
pub use crate::ray::box2_pick::Box2Pick;
pub use crate::ray::facing::Facing;
pub use crate::ray::ray::Ray;
pub use crate::ray::ray_crossing::RayCrossing;
pub use crate::simplify::level_tolerance::LevelTolerance;
pub use crate::simplify::mesh_levels::MeshLevels;
pub use crate::sky::heading_pitch::HeadingPitch;
pub use crate::sky::sky::Sky;
pub use crate::sky::sky_light::SkyLight;
pub use crate::tracer::bvh::bvh_tracer::BvhTracer;
pub use crate::tracer::trace_hit::TraceHit;
pub use crate::tracer::tracer::Tracer;
pub use crate::tracer::xrlc::xrlc_tracer::XrlcTracer;
pub use crate::triangle::face_area::FaceArea;
pub use crate::triangle::triangle::Triangle;
pub use crate::weld::pack_grid::PackGrid;
pub use crate::weld::point_welder::PointWelder;
pub use crate::weld::spatial_hash::SpatialHash;
