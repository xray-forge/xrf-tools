//! The candidate formats a texture could be written in, weighed against it, and the document that keeps the encodes and
//! the pixels they were made of until the editor lets the texture go.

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
