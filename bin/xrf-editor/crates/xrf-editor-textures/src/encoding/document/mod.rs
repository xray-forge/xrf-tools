//! The texture the editor has open: the pixels its readings found and the encodes weighed of them, held until it is let
//! go, and what the page names a file's content by.

mod texture_comparison;
mod texture_content;
mod texture_document;
mod texture_documents;

pub(crate) use texture_comparison::TextureComparison;
pub(crate) use texture_content::TextureContent;
pub(crate) use texture_document::TextureDocument;
pub use texture_documents::TextureDocuments;
