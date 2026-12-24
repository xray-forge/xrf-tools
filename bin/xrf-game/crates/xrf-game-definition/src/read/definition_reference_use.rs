use crate::issue::definition_location::DefinitionLocation;
use crate::tree::definition_key::DefinitionKey;

/// A field naming another definition, kept until every definition is read.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionReferenceUse {
  /// The definition named.
  pub(crate) target: DefinitionKey,
  /// The definition naming it, and where in it.
  pub(crate) key: DefinitionKey,
  pub(crate) path: String,
  pub(crate) location: DefinitionLocation,
}
