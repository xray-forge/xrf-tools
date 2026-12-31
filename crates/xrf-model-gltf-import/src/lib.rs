#![doc = include_str!("../README.md")]

pub(crate) mod clip;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod game_space;
pub(crate) mod gltf_model_import;
pub(crate) mod gltf_model_source;
pub(crate) mod image;
pub(crate) mod mesh;
pub(crate) mod model_tree_root;
pub(crate) mod placed_node;
pub(crate) mod skeleton;

#[cfg(test)]
mod tests;

pub use crate::clip::GltfClipImport;
pub use crate::gltf_model_import::GltfModelImport;
pub use crate::gltf_model_source::GltfModelSource;
pub use crate::image::ModelImageReference;
pub use crate::mesh::{GltfMaterialName, ModelPart};
pub use crate::model_tree_root::ModelTreeRoot;
pub use crate::placed_node::PlacedNode;
