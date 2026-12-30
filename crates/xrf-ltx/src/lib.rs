#![doc = include_str!("../README.md")]

pub(crate) mod binding;
pub(crate) mod condlist;
pub(crate) mod dialect;
pub(crate) mod document;
pub(crate) mod editing;
pub(crate) mod ltx;
pub(crate) mod scheme;
pub(crate) mod source;
pub(crate) mod syntax;
pub(crate) mod value;

pub use crate::binding::{
  DirectoryImportExport, LtxImportExport, LtxRead, LtxRecord, LtxRecordReader, LtxRecordSection, LtxRecordWriter,
  LtxSectionRead, LtxSectionWrite, LtxWrite, META_TYPE_FIELD,
};
pub use crate::condlist::{Condlist, CondlistBranch, CondlistCondition};
pub use crate::dialect::{
  LtxDialect, LtxFieldOrigin, LtxLateParent, LtxProvenance, LtxResolution, LtxResolutionDiagnostic, LtxResolveRequest,
  LtxStandardDialect, LtxTextInterner,
};
pub use crate::document::{
  LtxCheck, LtxDocument, LtxItem, LtxItemKind, LtxKeyOperation, LtxSectionOperation, LtxSourceLine, LtxSpan,
};
pub use crate::editing::LtxSourceEditor;
pub use crate::ltx::{Ltx, Section};
pub use crate::scheme::{
  LtxFieldDataType, LtxFieldScheme, LtxSchemeDeclarations, LtxSchemeError, LtxSchemeParser, LtxSectionFieldSchemes,
  LtxSectionScheme, LtxSectionSchemes,
};
pub use crate::source::{LtxDocumentSource, LtxIncludeMask};
pub use crate::syntax::{
  LTX_SCHEME_EXTENSION, LTX_SCHEME_FIELD, LTX_SCHEME_LTX_FILENAME, LTX_SYMBOL_ANY, LTX_SYMBOL_INCLUDE_WILDCARD,
  LTX_SYMBOL_SCHEME, SYSTEM_LTX_FILENAME, SYSTEM_LTX_LOGICAL_PATH, fold_section_name, is_value_kept, read_engine_bool,
  read_engine_float, read_engine_floats, scan_engine_float,
};
pub use crate::value::{LtxValue, LtxValueField};
