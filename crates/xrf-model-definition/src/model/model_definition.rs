use xrf_ltx_schema::LtxSchema;

use crate::model::material_remap::MaterialRemap;
use crate::model::model_provenance::ModelProvenance;
use crate::rig::rig_definition::RigDefinition;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Model to draw: its glTF file, the rig of its skeleton and the clips it plays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelDefinition {
  /// Path of its glTF file from the root of the game data.
  pub source: String,
  /// Materials it draws in place of those in the file.
  pub material_remaps: Vec<MaterialRemap>,
  /// Name of its rig.
  pub rig: Option<String>,
  /// Names of the clip sets it plays, each standing for those below it too.
  pub clip_sets: Vec<String>,
  /// Name of the model drawn in its place from afar.
  pub distant_model: Option<String>,
  pub provenance: ModelProvenance,
}

impl ModelDefinition {
  /// Kind in the header of the definition.
  pub const KIND: &'static str = "model";

  pub(crate) fn describe() -> LtxSchema {
    PartSchema::new("Model to draw: its glTF file, the rig of its skeleton and the clips it plays.")
      .of_kind(Self::KIND)
      .with(
        "source",
        SchemaField::required(SchemaField::TEXT),
        "Path of its glTF file from the root of the game data. Several models may name one file.",
      )
      .with(
        "material_remaps",
        SchemaField::optional(SchemaField::list(SchemaField::part(MaterialRemap::SCHEMA), None)),
        "Materials it draws in place of those in the file, so that one file serves models of several looks.",
      )
      .with(
        "rig",
        SchemaField::optional(SchemaField::reference(RigDefinition::KIND)),
        "Rig of its skeleton. Models with the same bones may share one.",
      )
      .with(
        "clip_sets",
        SchemaField::optional(SchemaField::list(SchemaField::TEXT, None)),
        "Clip sets it plays. A name stands for that set and for every set whose name goes on from it after a dot. Of two \
         clips with one name, that of the earlier set plays. The clips in the model's own file come before all sets, \
         unless one is of that file.",
      )
      .with(
        "distant_model",
        SchemaField::optional(SchemaField::reference(Self::KIND)),
        "Model drawn in its place from afar.",
      )
      .with(
        "provenance",
        SchemaField::required(SchemaField::part(ModelProvenance::SCHEMA)),
        "",
      )
      .build()
  }

  /// Appends the definition to a file under `name`.
  pub fn write(&self, name: &str, text: &mut DefinitionText) {
    text.push_header(Self::KIND, name, "");
    text.push_field("source", &DefinitionText::create_text(&self.source));

    for (index, remap) in self.material_remaps.iter().enumerate() {
      text.push_record(&format!("material_remaps.{}", index + 1), remap.list_fields());
    }

    if let Some(rig) = &self.rig {
      text.push_field("rig", &DefinitionText::create_text(rig));
    }

    if !self.clip_sets.is_empty() {
      text.push_field("clip_sets", &DefinitionText::create_names(&self.clip_sets));
    }

    if let Some(model) = &self.distant_model {
      text.push_field("distant_model", &DefinitionText::create_text(model));
    }

    let fields: Vec<(&str, &str)> = self.provenance.list_fields();

    if !fields.is_empty() {
      text.push_header(Self::KIND, name, "provenance");
    }

    // A line each, since only the first quoted text of a line may hold what starts a comment.
    for (field, value) in fields {
      text.push_field(field, &DefinitionText::create_text(value));
    }
  }
}
