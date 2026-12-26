use xrf_error::XrfResult;
use xrf_ini::{IniFile, IniSection};
use xrf_math::{Matrix4x4, Vector3d};

use crate::object::editable_custom_object::EditableCustomObject;
use crate::object::editable_tool_object::EditableToolObject;
use crate::object::shape::editable_shape::EditableShape;
use crate::object::shape::editable_shape_element::EditableShapeElement;
use crate::part::editable_part_object::EditablePartObject;

/// Shape object, `CEditShape` in `shape.part`. A spawn point also holds one to give an entity such as a restrictor or a
/// zone its volume.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableShapeObject {
  pub object: EditableCustomObject,
  pub shape: EditableShape,
}

impl EditableShapeObject {
  /// Reads the object as `CEditShape::LoadLTX` does, from one section.
  ///
  /// # Errors
  ///
  /// Returns an error naming the field that is missing or malformed.
  pub fn read_from_section(section: &IniSection) -> XrfResult<Self> {
    Ok(Self {
      object: EditableCustomObject::read_from_section(section)?,
      shape: EditableShape::read_from_section(section)?,
    })
  }

  /// Writes the object as `CEditShape::SaveLTX` does, into one section.
  pub fn write_to_section(&self, section: &mut IniSection) {
    self.object.write_to_section(section);
    self.shape.write_to_section(section);
  }

  /// Returns the elements with the object's scale applied (`CEditShape::ApplyScale`), as the build hands them to an
  /// entity. A sphere's radius scales by `x` alone; the object's position and rotation are not applied.
  ///
  /// A unit scale leaves the elements as stored. `mul_43` would turn a box's negative zero positive, yet GSC's build
  /// kept it (vanilla `zaton`'s `zat_surge_hide_a2` in `level.spawn`).
  pub fn get_scaled_elements(&self) -> Vec<EditableShapeElement> {
    if self.object.transform.scale == Vector3d::ONE {
      return self.shape.elements.clone();
    }

    let scale: Matrix4x4 = Matrix4x4::from_scale(&self.object.transform.scale);

    self
      .shape
      .elements
      .iter()
      .map(|element| match element {
        EditableShapeElement::Sphere { center, radius } => EditableShapeElement::Sphere {
          center: scale.transform_point(center),
          radius: radius * self.object.transform.scale.x,
        },
        EditableShapeElement::Box(matrix) => {
          EditableShapeElement::Box(scale.multiply_affine(&Matrix4x4::from(matrix)).to_affine())
        }
      })
      .collect()
  }
}

impl EditableToolObject for EditableShapeObject {
  /// `OBJCLASS_SHAPE`.
  const CLASS_ID: i32 = 4;
  const TOOL_NAME: &'static str = "shape";

  fn read_from_object(object: &EditablePartObject<'_>) -> XrfResult<Self> {
    Self::read_from_section(object.section)
  }

  fn write_to_ini(&self, ini: &mut IniFile, section: &str) {
    self.write_to_section(ini.section_mut(section));
  }
}
