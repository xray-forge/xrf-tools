use xrf_error::{XrfError, XrfResult};
use xrf_ini::{IniFile, IniSection};
use xrf_math::Vector3d;

use crate::level::editable_level_value::EditableLevelValue;
use crate::object::editable_custom_object::EditableCustomObject;
use crate::object::editable_tool_object::EditableToolObject;
use crate::part::editable_part_object::EditablePartObject;

/// Library object placed in a scene, `CSceneObject` in `scene_object.part`. The build merges it into the level's static
/// geometry or exports it as a multi-use model.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableSceneObject {
  pub object: EditableCustomObject,
  /// Path of the `.object` under `$objects$` without its extension, such as `statics\stol\stol_4`.
  pub reference: String,
  /// `CSceneObject::m_Flags`, as stored.
  pub flags: u32,
}

impl EditableSceneObject {
  /// `SCENEOBJ_CURRENT_VERSION`, the version the editor writes.
  pub const VERSION: u32 = 0x12;

  /// Section of the tool itself, the editor's `AppendRandom` saved in lower case.
  pub const APPEND_RANDOM_SECTION: &'static str = "appendrandom";
}

impl EditableToolObject for EditableSceneObject {
  /// `OBJCLASS_SCENEOBJECT`.
  const CLASS_ID: i32 = 2;
  const TOOL_NAME: &'static str = "scene_object";
  const KEEPS_FLAGS: bool = true;

  /// Reads the object as `CSceneObject::LoadLTX` does, at any version.
  fn read_from_object(object: &EditablePartObject<'_>) -> XrfResult<Self> {
    let section: &IniSection = object.section;
    let reference: &str = section.get_required("reference_name")?;

    if reference.is_empty() {
      return Err(XrfError::invalid(format!(
        "Scene object [{}] references no library object",
        section.get_name()
      )));
    }

    Ok(Self {
      object: EditableCustomObject::read_from_section(section)?,
      reference: reference.to_owned(),
      flags: EditableLevelValue::read_u32(section, "flags")?,
    })
  }

  /// Writes the object as `CSceneObject::SaveLTX` does, at [`Self::VERSION`].
  fn write_to_ini(&self, ini: &mut IniFile, section: &str) {
    let section: &mut IniSection = ini.section_mut(section);

    self.object.write_to_section(section);
    section.set("version", Self::VERSION.to_string());
    section.set("reference_name", self.reference.clone());
    section.set("flags", EditableLevelValue::format_u32(self.flags));
  }

  /// Writes the default `[appendrandom]` (`ESceneObjectTool::ESceneObjectTool`): scale 1 to 1, rotation 0 to 0, no
  /// objects. `LoadLTX` requires every key.
  fn write_new_tool_data(tool_data: &mut IniFile) {
    let section: &mut IniSection = tool_data.section_mut(Self::APPEND_RANDOM_SECTION);

    for (key, value) in [
      ("AppendRandomMaxRotation", Vector3d::ZERO),
      ("AppendRandomMaxScale", Vector3d::ONE),
      ("AppendRandomMinRotation", Vector3d::ZERO),
      ("AppendRandomMinScale", Vector3d::ONE),
    ] {
      section.set(key, EditableLevelValue::format_vector3(&value));
    }

    section.set("AppendRandomObjects_size", "0");
  }
}
