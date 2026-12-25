use crate::issue::definition_location::DefinitionLocation;
use crate::source::definition_statement::DefinitionStatement;
use crate::tree::definition_key::DefinitionKey;

/// One header of a definition file with the lines under it: `[weapon.wpn_ak74.fire]`.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionFilePart {
  pub(crate) key: DefinitionKey,
  /// The header's path past the definition's name, `fire`; empty for the definition itself.
  pub(crate) path: String,
  /// Whether `!` marks the header, so it changes a definition rather than declaring one.
  pub(crate) is_patch: bool,
  pub(crate) location: DefinitionLocation,
  pub(crate) statements: Vec<DefinitionStatement>,
}

impl DefinitionFilePart {
  /// Whether it heads a part inside a definition with no line under it. A definition's own header needs none, as it
  /// declares the definition.
  pub(crate) fn is_bare(&self) -> bool {
    !self.path.is_empty() && self.statements.is_empty()
  }
}
