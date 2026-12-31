#![doc = include_str!("../README.md")]

pub(crate) mod import_xray;
pub(crate) mod link_textures;
pub(crate) mod model_file;
mod model_group;
pub(crate) mod model_material;
pub(crate) mod model_picture;
pub(crate) mod model_picture_source;
pub(crate) mod model_search;
pub(crate) mod model_tree;
#[cfg(test)]
pub(crate) mod model_tree_fixture;
mod model_tree_root;
pub(crate) mod texture_match;
pub(crate) mod verify;

pub use model_group::ModelGroup;
