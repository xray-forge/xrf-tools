use xrf_ltx::LtxValueField;
use xrf_ltx_schema::LtxSchema;

use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Material that a model draws in place of one in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialRemap {
  /// Name of the material in the file.
  pub from: String,
  /// Name of the material to draw.
  pub to: String,
}

impl MaterialRemap {
  pub(crate) const SCHEMA: &'static str = "model.material_remap";

  pub(crate) fn describe() -> LtxSchema {
    PartSchema::new("")
      .with(
        "from",
        SchemaField::required(SchemaField::TEXT),
        "Name of a material in the glTF file. Every part that has it is drawn anew.",
      )
      .with(
        "to",
        SchemaField::required(SchemaField::TEXT),
        "Name of the material to draw, as `<texture>\\<shader>`.",
      )
      .build()
  }

  pub(crate) fn list_fields(&self) -> Vec<LtxValueField> {
    [("from", &self.from), ("to", &self.to)]
      .into_iter()
      .map(|(name, material)| DefinitionText::create_field(name, DefinitionText::create_text(material)))
      .collect()
  }
}
