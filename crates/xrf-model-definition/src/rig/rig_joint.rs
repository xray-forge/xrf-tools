use xrf_ltx::LtxValueField;
use xrf_ltx_schema::{LtxSchema, LtxSchemaField, LtxSchemaType};

use crate::rig::joint_limit::JointLimit;
use crate::rig::rig_joint_kind::RigJointKind;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Joint of a bone to its parent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigJoint {
  pub kind: RigJointKind,
  /// Turns about the bone's own X, Y and Z axes in degrees. The bone does not turn about an axis without one.
  pub angular_limits: [Option<JointLimit>; 3],
  /// Slide along the bone's own Z axis in metres.
  pub linear_limit_z: Option<JointLimit>,
  /// Torque it resists a turn with, in newton metres.
  pub friction: f32,
  /// Force in newtons that breaks it.
  pub break_force: Option<f32>,
  /// Torque in newton metres that breaks it.
  pub break_torque: Option<f32>,
}

impl RigJoint {
  pub(crate) const SCHEMA: &'static str = "rig.joint";

  const ANGULAR_LIMITS: [&'static str; 3] = ["angular_limit_x", "angular_limit_y", "angular_limit_z"];

  pub(crate) fn describe() -> LtxSchema {
    let [x, y, z] = Self::ANGULAR_LIMITS;
    let range = || SchemaField::optional(SchemaField::range());
    let strength = |unit: &str| SchemaField::optional(SchemaField::number(SchemaField::FROM_ZERO, Some(unit)));

    PartSchema::new("")
      .with("kind", Self::describe_kind(), "How the bone moves against its parent.")
      .with(
        x,
        range(),
        "Least and greatest turn in degrees about the bone's own X axis from its bind pose, as the glTF file and \
         Blender turn it. It does not turn without one, and turns freely from -180 to 180.",
      )
      .with(y, range(), "The same about Y.")
      .with(z, range(), "The same about Z.")
      .with(
        "linear_limit_z",
        range(),
        "Least and greatest slide in metres along the bone's own Z axis from its bind pose. It does not slide without one.",
      )
      .with(
        "friction",
        SchemaField::defaulted(SchemaField::number(SchemaField::FROM_ZERO, Some("N m")), "0"),
        "Torque that the joint resists a turn with.",
      )
      .with(
        "break_force",
        strength("N"),
        "Force that breaks the joint. A joint without either strength does not break.",
      )
      .with("break_torque", strength("N m"), "Torque that breaks the joint.")
      .build()
  }

  fn describe_kind() -> LtxSchemaField {
    let words: Vec<String> = RigJointKind::ALL.iter().map(|it| String::from(it.as_word())).collect();
    let mut field: LtxSchemaField =
      SchemaField::defaulted(LtxSchemaType::Enum(words), RigJointKind::default().as_word());

    field.enum_descriptions = RigJointKind::ALL
      .iter()
      .map(|it| (String::from(it.as_word()), String::from(it.get_description())))
      .collect();

    field
  }

  /// Lists the fields that are not at their defaults.
  pub(crate) fn list_fields(&self) -> Vec<LtxValueField> {
    let mut fields: Vec<LtxValueField> = Vec::new();

    if self.kind != RigJointKind::default() {
      fields.push(DefinitionText::create_field(
        "kind",
        DefinitionText::create_text(self.kind.as_word()),
      ));
    }

    for (name, limit) in Self::ANGULAR_LIMITS
      .into_iter()
      .zip(self.angular_limits)
      .chain([("linear_limit_z", self.linear_limit_z)])
    {
      if let Some(JointLimit { minimum, maximum }) = limit {
        fields.push(DefinitionText::create_field(
          name,
          DefinitionText::create_numbers(&[minimum, maximum]),
        ));
      }
    }

    for (name, number) in [
      ("friction", Some(self.friction).filter(|it| *it > 0.0)),
      ("break_force", self.break_force),
      ("break_torque", self.break_torque),
    ] {
      if let Some(number) = number {
        fields.push(DefinitionText::create_field(
          name,
          DefinitionText::create_number(number),
        ));
      }
    }

    fields
  }
}
