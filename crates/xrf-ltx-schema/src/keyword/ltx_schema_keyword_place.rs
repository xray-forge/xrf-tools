/// Place of a keyword in a schema file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LtxSchemaKeywordPlace {
  /// Line above the first schema: `@dialect = 1`.
  File,
  /// Line of a schema that is about the schema itself: `@kind = weapon`.
  Schema,
  /// Line below a field, after the field's name and a dot: `rate.description = "..."`.
  Field,
  /// Field of a record in braces: `{ type = f32, minimum = 0 }`.
  Record,
}

impl LtxSchemaKeywordPlace {
  /// Returns what an issue calls a keyword of this place.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::File => "keyword of a file",
      Self::Schema => "keyword of a schema",
      Self::Field => "keyword of a field",
      Self::Record => "keyword",
    }
  }
}
