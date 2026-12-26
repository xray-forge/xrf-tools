use xrf_ltx::LtxKeyOperation;

use crate::issue::definition_location::DefinitionLocation;

/// Field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// Field's whole path inside its definition, including the header's part: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: LtxKeyOperation,
  /// Value as written; empty when the operation takes none.
  pub(crate) text: String,
  pub(crate) location: DefinitionLocation,
}
