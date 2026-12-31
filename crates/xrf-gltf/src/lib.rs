#![doc = include_str!("../README.md")]

pub(crate) mod array_usage;
pub(crate) mod gltf_buffer_file;
pub(crate) mod gltf_builder;
pub(crate) mod gltf_container;
pub(crate) mod gltf_content;
pub(crate) mod gltf_document;
pub(crate) mod gltf_file;
pub(crate) mod gltf_format;
pub(crate) mod gltf_image;
pub(crate) mod gltf_image_links;
pub(crate) mod gltf_image_source;
pub(crate) mod gltf_uri;

#[cfg(test)]
mod tests;

/// The document's own types, as the format's JSON names them.
pub use gltf::json;
/// The same document with its references followed, as [`GltfFile::get_document`] returns it.
pub use gltf::{Accessor, Animation, Document, Material, Node, Primitive, Scene, Skin, animation};

pub use crate::gltf_buffer_file::GltfBufferFile;
pub use crate::gltf_builder::GltfBuilder;
pub use crate::gltf_content::GltfContent;
pub use crate::gltf_document::read_gltf_document;
pub use crate::gltf_file::GltfFile;
pub use crate::gltf_format::GltfFormat;
pub use crate::gltf_image::GltfImage;
pub use crate::gltf_image_links::GltfImageLinks;
pub use crate::gltf_image_source::GltfImageSource;
pub use crate::gltf_uri::{format_uri, parse_uri};
