use xrf_ltx_schema::LtxSchema;

use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;

/// Where a model comes from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelProvenance {
  /// File the model was made in.
  pub source: Option<String>,
  pub created_by: Option<String>,
  /// Day as `2008-01-29`.
  pub created: Option<String>,
  pub edited_by: Option<String>,
  /// Day as `2008-01-29`.
  pub edited: Option<String>,
}

impl ModelProvenance {
  pub(crate) const SCHEMA: &'static str = "model.provenance";

  pub(crate) fn describe() -> LtxSchema {
    let text = || SchemaField::optional(SchemaField::TEXT);

    PartSchema::new("Where the model comes from. Nothing in the game reads it.")
      .with("source", text(), "File the model was made in.")
      .with("created_by", text(), "Who made it.")
      .with("created", text(), "Day it was made on, as 2008-01-29.")
      .with("edited_by", text(), "Who changed it last.")
      .with("edited", text(), "Day it was last changed on.")
      .build()
  }

  /// Lists the names and texts of the fields that are known.
  pub(crate) fn list_fields(&self) -> Vec<(&'static str, &str)> {
    [
      ("source", &self.source),
      ("created_by", &self.created_by),
      ("created", &self.created),
      ("edited_by", &self.edited_by),
      ("edited", &self.edited),
    ]
    .into_iter()
    .filter_map(|(name, text)| Some((name, text.as_deref()?)))
    .collect()
  }
}
