//! Dialects that turn a tree of documents into a resolved config, and the result of a resolution.

pub(crate) mod ltx_dialect;
pub(crate) mod ltx_late_parent;
pub(crate) mod ltx_text_interner;
pub(crate) mod resolution;
pub(crate) mod standard;

pub use crate::dialect::ltx_dialect::LtxDialect;
pub use crate::dialect::ltx_late_parent::LtxLateParent;
pub use crate::dialect::ltx_text_interner::LtxTextInterner;
pub use crate::dialect::resolution::{
  LtxFieldOrigin, LtxProvenance, LtxResolution, LtxResolutionDiagnostic, LtxResolveRequest,
};
pub use crate::dialect::standard::LtxStandardDialect;
pub(crate) use crate::dialect::standard::{LtxIncludeMerger, LtxLoadOrder, LtxOpenSection, LtxStandardLowering};
