use xrf_ltx::LtxKeyOperation;

use crate::issue::definition_location::DefinitionLocation;

/// One field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// The field's whole path inside its definition, the header's part of it included: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: LtxKeyOperation,
  /// The value as written; empty where the operation takes none.
  pub(crate) text: String,
  pub(crate) location: DefinitionLocation,
}
