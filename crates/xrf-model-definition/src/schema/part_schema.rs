use xrf_ltx_schema::{LtxSchema, LtxSchemaField};

/// Schema of a definition or of a part of one, field by field.
pub(crate) struct PartSchema {
  schema: LtxSchema,
}

impl PartSchema {
  pub(crate) fn new(description: &str) -> Self {
    Self {
      schema: LtxSchema {
        description: String::from(description),
        ..LtxSchema::default()
      },
    }
  }

  /// Makes the schema that of the definitions of `kind`.
  pub(crate) fn of_kind(mut self, kind: &str) -> Self {
    self.schema.kind = Some(String::from(kind));

    self
  }

  /// Adds the field `name`.
  pub(crate) fn with(mut self, name: &str, mut field: LtxSchemaField, description: &str) -> Self {
    field.description = String::from(description);
    self.schema.fields.insert(String::from(name), field);

    self
  }

  pub(crate) fn build(self) -> LtxSchema {
    self.schema
  }
}
