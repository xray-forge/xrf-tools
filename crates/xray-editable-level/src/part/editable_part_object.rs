use xrf_error::XrfResult;
use xrf_ini::IniSection;

use crate::object::editable_object_transform::EditableObjectTransform;

/// Object of a text part: its `[object_N]` section and the sections named after it, such as `[object_N_spawndata]` or
/// `[object_N_attached_0]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditablePartObject<'a> {
  pub index: usize,
  pub section: &'a IniSection,
  /// Sections whose names start with the object's and `_`, in file order.
  pub children: Vec<&'a IniSection>,
}

impl EditablePartObject<'_> {
  /// Prefix of an object's section name, before its index (`ESceneCustomOTools::SaveLTX`).
  pub const SECTION_PREFIX: &str = "object_";

  /// Returns the section name of the object at `index`.
  pub fn get_section_name(index: usize) -> String {
    format!("{}{index}", Self::SECTION_PREFIX)
  }

  /// Reads the object's `ObjClassID`, `clsid`.
  ///
  /// # Errors
  ///
  /// Returns an error when the field is missing or not an integer.
  pub fn get_class_id(&self) -> XrfResult<i32> {
    self.section.get_parsed::<i32>("clsid")
  }

  /// # Errors
  ///
  /// Returns an error when the field is missing.
  pub fn get_name(&self) -> XrfResult<&str> {
    self.section.get_required("name")
  }

  /// Reads the object's position, rotation and scale.
  ///
  /// # Errors
  ///
  /// Returns an error naming the field that is missing or not three floats.
  pub fn get_transform(&self) -> XrfResult<EditableObjectTransform> {
    EditableObjectTransform::read_from_section(self.section)
  }

  /// Returns a section named after the object, such as `[object_N_spawndata]` for `spawndata`.
  pub fn get_child(&self, suffix: &str) -> Option<&IniSection> {
    let name: String = format!("{}_{suffix}", self.section.get_name());

    self.children.iter().find(|child| child.get_name() == name).copied()
  }
}
