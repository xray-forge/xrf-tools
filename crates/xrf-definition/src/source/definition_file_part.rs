use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::source::definition_header_operation::DefinitionHeaderOperation;
use crate::source::definition_statement::DefinitionStatement;

/// Header of a definition file with the lines under it: `[weapon.wpn_ak74.fire]`.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionFilePart {
  pub(crate) key: DefinitionKey,
  /// Header's path after the definition's name, such as `fire`; empty for the definition itself.
  pub(crate) path: String,
  pub(crate) operation: DefinitionHeaderOperation,
  pub(crate) location: DefinitionLocation,
  pub(crate) statements: Vec<DefinitionStatement>,
}

impl DefinitionFilePart {
  /// Returns whether the header changes a definition instead of declaring one.
  pub(crate) fn is_patch(&self) -> bool {
    self.operation == DefinitionHeaderOperation::Patch
  }

  /// Returns whether this is a part's header with no line under it.
  ///
  /// A definition's own header is never bare, since it declares the definition.
  pub(crate) fn is_bare(&self) -> bool {
    !self.path.is_empty() && self.statements.is_empty()
  }
}
