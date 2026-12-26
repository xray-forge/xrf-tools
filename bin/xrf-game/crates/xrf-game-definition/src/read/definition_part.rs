use crate::read::definition_reader::DefinitionReader;
use crate::schema::definition_schema::DefinitionSchema;

/// Struct that a definition or a part of one reads into, implemented by `#[derive(Definition)]`.
pub trait DefinitionPart: Sized {
  fn describe() -> &'static DefinitionSchema;

  /// Reads every field, reporting each issue, and returns `None` when any field did not read.
  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self>;
}
