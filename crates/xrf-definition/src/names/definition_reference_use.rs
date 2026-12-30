use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;

/// Reference to another definition, kept until every definition is read.
#[derive(Clone, Debug)]
pub struct DefinitionReferenceUse {
  /// Definition referred to.
  pub target: DefinitionKey,
  /// Definition containing the reference.
  pub key: DefinitionKey,
  pub path: String,
  pub location: DefinitionLocation,
}
