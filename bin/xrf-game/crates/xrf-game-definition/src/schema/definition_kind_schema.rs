use crate::schema::definition_schema::DefinitionSchema;

/// A kind of definition and what its definitions hold.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionKindSchema {
  /// The word headers name the kind by.
  pub name: &'static str,
  pub schema: &'static DefinitionSchema,
}
