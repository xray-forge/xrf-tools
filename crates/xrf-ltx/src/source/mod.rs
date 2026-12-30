//! Sources of LTX documents: the trait a dialect resolves through, and its host filesystem implementation.

pub(crate) mod ltx_document_source;
pub(crate) mod ltx_filesystem_source;
pub(crate) mod ltx_include_chain;
pub(crate) mod ltx_include_mask;

pub use crate::source::ltx_document_source::LtxDocumentSource;
pub(crate) use crate::source::ltx_filesystem_source::LtxFilesystemSource;
pub use crate::source::ltx_include_chain::LtxIncludeChain;
pub use crate::source::ltx_include_mask::LtxIncludeMask;
