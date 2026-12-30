#![doc = include_str!("../README.md")]

pub(crate) mod array_usage;
pub(crate) mod gltf_builder;
pub(crate) mod gltf_document;
pub(crate) mod gltf_uri;

#[cfg(test)]
mod tests;

/// The document's own types, as the format's JSON names them.
pub use gltf::json;

pub use crate::gltf_builder::GltfBuilder;
pub use crate::gltf_document::read_glb_document;
pub use crate::gltf_uri::format_uri;
