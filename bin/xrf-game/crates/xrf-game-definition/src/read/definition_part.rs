use crate::read::definition_reader::DefinitionReader;
use crate::schema::definition_schema::DefinitionSchema;

/// A struct a definition, or a part of one, reads into. `#[derive(Definition)]` writes it from the struct's fields.
pub trait DefinitionPart: Sized {
  fn describe() -> &'static DefinitionSchema;

  /// Reads every field, so each issue is told; `None` where a field it needs did not read.
  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self>;
}
