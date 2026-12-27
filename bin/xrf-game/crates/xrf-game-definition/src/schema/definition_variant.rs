use crate::schema::definition_schema::DefinitionSchema;

/// Variant of a part, by the word that picks it.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionVariant {
  pub name: &'static str,
  pub schema: &'static DefinitionSchema,
}
