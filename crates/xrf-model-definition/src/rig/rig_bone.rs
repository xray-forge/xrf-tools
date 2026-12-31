use xrf_definition::DefinitionEntry;
use xrf_ltx::LtxValueField;
use xrf_ltx_schema::{LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaType};

use crate::rig::rig_definition::RigDefinition;
use crate::rig::rig_joint::RigJoint;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Properties of a bone for physics and for bullets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigBone {
  /// Name of the bone in the glTF file.
  pub name: String,
  /// Surface of its hit shape.
  pub surface: Option<String>,
  /// Mass in kilograms.
  pub mass: f32,
  /// Place of the mass in the bone's own space, in metres.
  pub center_of_mass: [f32; 3],
  /// Whether rays pass through its hit shape.
  pub ignores_rays: bool,
  /// Whether its hit shape touches nothing.
  pub ignores_physics: bool,
  /// Whether fog passes through its hit shape.
  pub ignores_fog: bool,
  /// Whether the bone disappears once its joint breaks.
  pub is_removed_on_break: bool,
  pub joint: RigJoint,
}

impl RigBone {
  pub(crate) const SCHEMA: &'static str = "rig.bone";

  pub(crate) fn describe() -> LtxSchema {
    let switch = || SchemaField::defaulted(SchemaField::SWITCH, "false");

    PartSchema::new("")
      .with(
        "surface",
        SchemaField::optional(SchemaField::TEXT),
        "Surface that a bullet or a step meets on its hit shape.",
      )
      .with(
        "mass",
        SchemaField::defaulted(SchemaField::number(SchemaField::FROM_ZERO, Some("kg")), "0"),
        "Mass of its body.",
      )
      .with(
        "center_of_mass",
        LtxSchemaField::new(
          LtxSchemaType::Scalar {
            scalar: LtxSchemaScalar::Vector,
            bounds: LtxSchemaBounds::UNBOUNDED,
            unit: Some(String::from("m")),
          },
          LtxSchemaPresence::Default(DefinitionText::create_numbers(&[0.0; 3])),
        ),
        "Place of the mass in the bone's own space, as the glTF file has it.",
      )
      .with(
        "ignores_rays",
        switch(),
        "Whether bullets and looks pass through its hit shape.",
      )
      .with("ignores_physics", switch(), "Whether its hit shape touches nothing.")
      .with("ignores_fog", switch(), "Whether fog passes through its hit shape.")
      .with(
        "removed_on_break",
        switch(),
        "Whether the bone disappears once its joint breaks.",
      )
      .with(
        "joint",
        SchemaField::required(SchemaField::part(RigJoint::SCHEMA)),
        "Joint to its parent.",
      )
      .build()
  }

  /// Reads the bone that `rig` calls `name`. What the schema refuses is as when it is left out.
  pub(crate) fn read(rig: &DefinitionEntry, name: &str) -> Self {
    let locate = |field: &str| format!("{}.{name}.{field}", RigDefinition::BONES);
    let read_number = |text: &str| text.parse().ok().filter(|it: &f32| it.is_finite());
    let is_set = |field: &str| rig.get_text(&locate(field)) == Some("true");

    Self {
      name: String::from(name),
      surface: rig.get_text(&locate("surface")).map(String::from),
      mass: rig
        .get_text(&locate("mass"))
        .and_then(read_number)
        .filter(|it| *it >= 0.0)
        .unwrap_or_default(),
      center_of_mass: rig
        .list_texts(&locate("center_of_mass"))
        .iter()
        .map(|it| read_number(it))
        .collect::<Option<Vec<f32>>>()
        .and_then(|it| it.try_into().ok())
        .unwrap_or_default(),
      ignores_rays: is_set("ignores_rays"),
      ignores_physics: is_set("ignores_physics"),
      ignores_fog: is_set("ignores_fog"),
      is_removed_on_break: is_set("removed_on_break"),
      joint: RigJoint::read(rig, &locate("joint")),
    }
  }

  /// Lists the fields of the bone that are not at their defaults, without its joint.
  pub(crate) fn list_fields(&self) -> Vec<LtxValueField> {
    let mut fields: Vec<LtxValueField> = Vec::new();

    if let Some(surface) = &self.surface {
      fields.push(DefinitionText::create_field(
        "surface",
        DefinitionText::create_text(surface),
      ));
    }

    fields.push(DefinitionText::create_field(
      "mass",
      DefinitionText::create_number(self.mass),
    ));

    if self.center_of_mass != [0.0; 3] {
      fields.push(DefinitionText::create_field(
        "center_of_mass",
        DefinitionText::create_numbers(&self.center_of_mass),
      ));
    }

    for (name, is_set) in [
      ("ignores_rays", self.ignores_rays),
      ("ignores_physics", self.ignores_physics),
      ("ignores_fog", self.ignores_fog),
      ("removed_on_break", self.is_removed_on_break),
    ] {
      if is_set {
        fields.push(DefinitionText::create_field(name, DefinitionText::create_text("true")));
      }
    }

    fields
  }
}
