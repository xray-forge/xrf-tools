#![doc = include_str!("../README.md")]

pub(crate) mod array_usage;
pub(crate) mod embedded_image;
pub(crate) mod glb_container;
pub(crate) mod glb_file;
pub(crate) mod glb_image_links;
pub(crate) mod gltf_builder;
pub(crate) mod gltf_document;
pub(crate) mod gltf_uri;

#[cfg(test)]
mod tests;

/// The document's own types, as the format's JSON names them.
pub use gltf::json;
/// The same document with its references followed, as [`GlbFile::get_document`] returns it.
pub use gltf::{Accessor, Animation, Document, Node, animation};

pub use crate::embedded_image::EmbeddedImage;
pub use crate::glb_file::GlbFile;
pub use crate::glb_image_links::GlbImageLinks;
pub use crate::gltf_builder::GltfBuilder;
pub use crate::gltf_document::read_glb_document;
pub use crate::gltf_uri::format_uri;
