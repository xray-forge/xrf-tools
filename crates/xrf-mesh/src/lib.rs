#![doc = include_str!("../README.md")]

pub(crate) mod mesh;
pub(crate) mod mesh_detail_level;
pub(crate) mod mesh_skin;
pub(crate) mod mesh_tangents;

pub use crate::mesh::Mesh;
pub use crate::mesh_detail_level::MeshDetailLevel;
pub use crate::mesh_skin::MeshSkin;
pub use crate::mesh_tangents::MeshTangents;
