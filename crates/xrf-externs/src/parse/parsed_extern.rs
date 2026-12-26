use crate::manifest::extern_export::ExternExport;
use crate::parse::extern_source_location::ExternSourceLocation;

/// Parsed declaration with its source location.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedExtern {
  pub export: ExternExport,
  pub location: ExternSourceLocation,
  pub name: String,
}
