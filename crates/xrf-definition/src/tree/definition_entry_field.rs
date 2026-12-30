use xrf_ltx::LtxValue;

use crate::issue::definition_location::DefinitionLocation;

/// Field of a merged definition, with the location of its last change.
#[derive(Clone, Debug)]
pub struct DefinitionEntryField {
  /// Text or list; a record is split into the fields it holds.
  pub value: LtxValue,
  pub location: DefinitionLocation,
}
