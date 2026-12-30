//! Section schemes, declared in `*.scheme.ltx` files, that say which fields a section may hold.

pub(crate) mod ltx_field_data_type;
pub(crate) mod ltx_field_scheme;
pub(crate) mod ltx_scheme_declarations;
pub(crate) mod ltx_scheme_error;
pub(crate) mod ltx_scheme_parser;
pub(crate) mod ltx_section_scheme;
pub(crate) mod tuple_separator;

pub use crate::scheme::ltx_field_data_type::LtxFieldDataType;
pub use crate::scheme::ltx_field_scheme::LtxFieldScheme;
pub use crate::scheme::ltx_scheme_declarations::LtxSchemeDeclarations;
pub use crate::scheme::ltx_scheme_error::LtxSchemeError;
pub use crate::scheme::ltx_scheme_parser::LtxSchemeParser;
pub use crate::scheme::ltx_section_scheme::{LtxSectionFieldSchemes, LtxSectionScheme, LtxSectionSchemes};
pub(crate) use crate::scheme::tuple_separator::TupleSeparator;
