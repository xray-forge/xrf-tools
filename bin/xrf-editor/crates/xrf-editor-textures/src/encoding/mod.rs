//! Comparison of the formats a texture could be written in, and the open documents that keep the pixels and encodes.

pub(crate) mod commands;
mod document;
mod report;
mod request;
pub(crate) mod routes;

pub use document::TextureDocuments;
pub(crate) use document::{TextureComparison, TextureContent, TextureDocument};
pub(crate) use report::{
  TextureDocumentOpened, TextureEncodingComparison, TextureEncodingCurrent, TextureEncodingReport,
  TextureFormatSupport, TextureRendererSupport,
};
pub(crate) use request::{TexturesCompareRequest, TexturesOpenDocumentRequest};
