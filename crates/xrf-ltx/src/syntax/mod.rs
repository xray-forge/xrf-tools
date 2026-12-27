//! Characters and reserved names of an LTX file, and reading of its values as the engine does.

pub(crate) mod ltx_engine_value;
pub(crate) mod ltx_section_name;
pub(crate) mod ltx_syntax;

pub(crate) use crate::syntax::ltx_engine_value::{find_value_change, new_value_change_error, strip_engine_comment};
pub use crate::syntax::ltx_engine_value::{
  is_value_kept, read_engine_bool, read_engine_float, read_engine_floats, scan_engine_float,
};
pub use crate::syntax::ltx_section_name::fold_section_name;
pub(crate) use crate::syntax::ltx_syntax::{
  DEFAULT_KV_SEPARATOR, EMPTY_VALUE_KV_SEPARATOR, LTX_LINE_SEPARATOR, LTX_SCHEME_STRICT_FIELD, LTX_SYMBOL_ARRAY,
  LTX_SYMBOL_COMMENT, LTX_SYMBOL_INCLUDE, LTX_SYMBOL_INHERIT, LTX_SYMBOL_OPTIONAL, LTX_SYMBOL_SECTION_CLOSE,
  LTX_SYMBOL_SECTION_OPEN, ROOT_SECTION, VIRTUAL_LTX_PATH,
};
pub use crate::syntax::ltx_syntax::{
  LTX_SCHEME_EXTENSION, LTX_SCHEME_FIELD, LTX_SCHEME_LTX_FILENAME, LTX_SYMBOL_ANY, LTX_SYMBOL_INCLUDE_WILDCARD,
  LTX_SYMBOL_SCHEME, SYSTEM_LTX_FILENAME, SYSTEM_LTX_LOGICAL_PATH,
};
