use serde::Serialize;
use xray_editable_object::EditableBone;

/// Bone of an object as authored, with the physics set in the Actor Editor.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedObjectBone {
  pub name: String,
  /// Parent bone, empty for the root.
  pub parent: String,
  pub game_material: String,
  /// Collision shape: `None`, `Box`, `Sphere` or `Cylinder`.
  pub shape: String,
  /// Joint to the parent: `Rigid`, `Cloth`, `Joint`, `Wheel`, `None` or `Slider`.
  pub joint: String,
  /// Mass in kilograms, or null when the object stores none.
  pub mass: Option<f32>,
}

impl SelectedObjectBone {
  pub fn of(bone: &EditableBone) -> Self {
    Self {
      name: bone.definition.name.clone(),
      parent: bone.definition.parent.clone(),
      game_material: bone.game_material.clone(),
      shape: format!("{:?}", bone.shape.kind),
      joint: format!("{:?}", bone.joint.kind),
      mass: bone.mass.as_ref().map(|mass| mass.mass),
    }
  }
}
