use crate::schema::definition_schema::DefinitionSchema;

/// Kind of definition and its schema.
#[derive(Clone, Debug)]
pub struct DefinitionKindSchema {
  /// Word that names the kind in headers.
  pub name: &'static str,
  pub schema: &'static DefinitionSchema,
  /// Names that the game has without a definition.
  pub built_in: Vec<&'static str>,
  /// Wider kind that each of these is one of, if there is one.
  pub wider: Option<&'static str>,
}
