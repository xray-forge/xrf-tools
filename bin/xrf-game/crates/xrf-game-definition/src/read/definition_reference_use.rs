use xrf_definition::{DefinitionKey, DefinitionLocation};

/// Reference to another definition, kept until every definition is read.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionReferenceUse {
  /// Definition referred to.
  pub(crate) target: DefinitionKey,
  /// Definition containing the reference.
  pub(crate) key: DefinitionKey,
  pub(crate) path: String,
  pub(crate) location: DefinitionLocation,
}
