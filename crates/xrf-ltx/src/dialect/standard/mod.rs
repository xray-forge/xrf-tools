//! Standard LTX: includes merged in read order, inheritance resolved eagerly.

pub(crate) mod ltx_include_merger;
pub(crate) mod ltx_load_order;
pub(crate) mod ltx_open_section;
pub(crate) mod ltx_standard_dialect;
pub(crate) mod ltx_standard_lower;
pub(crate) mod ltx_standard_lowering;

pub(crate) use crate::dialect::standard::ltx_include_merger::LtxIncludeMerger;
pub(crate) use crate::dialect::standard::ltx_load_order::LtxLoadOrder;
pub(crate) use crate::dialect::standard::ltx_open_section::LtxOpenSection;
pub use crate::dialect::standard::ltx_standard_dialect::LtxStandardDialect;
pub(crate) use crate::dialect::standard::ltx_standard_lowering::LtxStandardLowering;
