use xrf_error::XrfResult;
use xrf_ini::IniSection;

use crate::level::editable_level_value::EditableLevelValue;
use crate::object::editable_object_transform::EditableObjectTransform;

/// Flags, name and transform every scene object saves first, `CCustomObject::SaveLTX`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableCustomObject {
  /// `co_flags`: motion, grouping and other editor states, `0` for a new object. GSC's sound sources hold `2`, an older
  /// editor's visibility bit (`flVisible_notused`).
  pub flags: u32,
  /// Name, unique within the scene; the editor generates numbered ones (`<prefix>_0000`).
  pub name: String,
  pub transform: EditableObjectTransform,
}

impl EditableCustomObject {
  /// Creates a named object at a transform, with no flags.
  pub fn new(name: impl Into<String>, transform: EditableObjectTransform) -> Self {
    Self {
      flags: 0,
      name: name.into(),
      transform,
    }
  }

  /// # Errors
  ///
  /// Returns an error naming the field that is missing or malformed.
  pub fn read_from_section(section: &IniSection) -> XrfResult<Self> {
    Ok(Self {
      flags: EditableLevelValue::read_u32(section, "co_flags")?,
      name: section.get_required("name")?.to_owned(),
      transform: EditableObjectTransform::read_from_section(section)?,
    })
  }

  pub fn write_to_section(&self, section: &mut IniSection) {
    section.set("co_flags", EditableLevelValue::format_u32(self.flags));
    section.set("name", self.name.clone());
    self.transform.write_to_section(section);
  }
}
