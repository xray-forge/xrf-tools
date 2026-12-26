use serde::Serialize;

use crate::structure::{LtxStructureEntry, LtxStructureInclude, LtxStructureParseError, LtxStructureSection};

/// One config as written, judged against its resolution.
///
/// It leaves out keys and values, which the text already shows, except those before the first header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxFileStructure {
  /// Engine identity of the config.
  pub path: String,
  /// Entry points whose resolution reaches this config, in project order; empty for an attachment.
  pub entry_points: Vec<String>,
  pub sections: Vec<LtxStructureSection>,
  /// Keys written before the first section header, in file order.
  pub root_entries: Vec<LtxStructureEntry>,
  pub includes: Vec<LtxStructureInclude>,
  /// Syntax error when the file did not parse, which leaves the other lists empty.
  pub parse_error: Option<LtxStructureParseError>,
}

impl LtxFileStructure {
  /// Creates the structure of a config no entry point reaches, so no resolution judges it.
  ///
  /// Under DLTX that is an attachment. The config it patches is not recorded, and judging it against another root would
  /// report every parent as unresolved.
  pub fn new_unreached(path: &str) -> Self {
    Self {
      entry_points: Vec::new(),
      includes: Vec::new(),
      parse_error: None,
      path: String::from(path),
      root_entries: Vec::new(),
      sections: Vec::new(),
    }
  }
}
