use xrf_definition::DefinitionEntry;
use xrf_ltx_schema::LtxSchema;

use crate::rig::rig_bone::RigBone;
use crate::rig::rig_mask::RigMask;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Properties of a skeleton's bones for physics, for bullets and for clips.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigDefinition {
  pub bones: Vec<RigBone>,
  /// Parts of the body that a clip can move alone.
  pub masks: Vec<RigMask>,
}

impl RigDefinition {
  /// Kind in the header of the definition.
  pub const KIND: &'static str = "rig";
  /// Part with the bones.
  pub const BONES: &'static str = "bones";
  /// Part with the masks.
  pub const MASKS: &'static str = "masks";

  pub(crate) fn describe() -> LtxSchema {
    PartSchema::new(
      "What the bones of a skeleton are to physics, to bullets and to clips. Their shapes are in the glTF file.",
    )
    .of_kind(Self::KIND)
    .with(
      Self::BONES,
      SchemaField::required(SchemaField::map(SchemaField::part(RigBone::SCHEMA))),
      "Each bone by its name in the glTF file.",
    )
    .with(
      Self::MASKS,
      SchemaField::optional(SchemaField::map(SchemaField::list(SchemaField::TEXT, Some(1)))),
      "Parts of the body that a clip can move alone, each a list of bones.",
    )
    .build()
  }

  /// Reads the rig in `entry`, its bones in the order they are written, and its masks by their names.
  pub(crate) fn read(entry: &DefinitionEntry) -> Self {
    Self {
      bones: entry
        .list_names(Self::BONES)
        .into_iter()
        .map(|it| RigBone::read(entry, it))
        .collect(),
      masks: RigMask::read_list(entry),
    }
  }

  /// Appends the definition to a file under `name`.
  pub fn write(&self, name: &str, text: &mut DefinitionText) {
    if !self.masks.is_empty() {
      text.push_header(Self::KIND, name, Self::MASKS);
    }

    for mask in &self.masks {
      text.push_field(&mask.name, &DefinitionText::create_names(&mask.bones));
    }

    text.push_header(Self::KIND, name, Self::BONES);

    for bone in &self.bones {
      text.push_record(&bone.name, bone.list_fields());
      text.push_record(&format!("{}.joint", bone.name), bone.joint.list_fields());
    }
  }
}
