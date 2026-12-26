use xrf_error::{XrfError, XrfResult};
use xrf_ini::{IniFile, IniSection};

use crate::level::editable_level_guid::EditableLevelGuid;
use crate::object::editable_tool_object::EditableToolObject;
use crate::part::editable_level_part::EditableLevelPart;
use crate::part::editable_part_header::EditablePartHeader;
use crate::part::editable_part_modification::EditablePartModification;
use crate::part::editable_part_object::EditablePartObject;
use crate::part::editable_text_part::EditableTextPart;
use crate::scene::editable_scene_tool::EditableSceneTool;

/// Typed text part of an object tool: the scene's GUID, `[main]`, `[modif]`, and the objects in `[object_N]` order
/// (`ESceneCustomOTool::SaveLTX`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableObjectPart<T> {
  pub guid: EditableLevelGuid,
  /// Flags in `[main]`, present for a tool that keeps them ([`EditableToolObject::KEEPS_FLAGS`]). Another tool's are
  /// kept as stored; the editor ignores them.
  pub flags: Option<u32>,
  pub modification: EditablePartModification,
  pub objects: Vec<T>,
  /// Further `[main]` keys and sections the tool saves, as stored, such as the light tool's `[lcontrols]`.
  pub tool_data: IniFile,
}

impl<T: EditableToolObject> EditableObjectPart<T> {
  /// Creates a part of `objects` with no modification, clear flags where the tool keeps any, and a new tool's data
  /// ([`EditableToolObject::write_new_tool_data`]).
  pub fn new(guid: EditableLevelGuid, objects: Vec<T>) -> Self {
    let mut tool_data: IniFile = IniFile::default();

    T::write_new_tool_data(&mut tool_data);

    Self {
      guid,
      flags: T::KEEPS_FLAGS.then_some(0),
      modification: EditablePartModification::default(),
      objects,
      tool_data,
    }
  }

  /// Collects the sections and `[main]` keys that do not belong to the header, `[guid]`, `[modif]` or an object.
  fn read_tool_data(part: &EditableTextPart) -> IniFile {
    let mut tool: IniFile = IniFile::default();

    for section in part.ini.get_sections() {
      match section.get_name() {
        EditableLevelGuid::SECTION | EditablePartModification::SECTION => {}
        EditablePartHeader::SECTION => {
          for field in section.get_fields().iter().filter(|field| {
            ![
              T::TOOL_VERSION_KEY,
              EditablePartHeader::OBJECTS_COUNT_KEY,
              EditablePartHeader::FLAGS_KEY,
            ]
            .contains(&field.key.as_str())
          }) {
            tool
              .section_mut(EditablePartHeader::SECTION)
              .set(field.key.clone(), field.value.clone());
          }
        }
        name if name.starts_with(EditablePartObject::SECTION_PREFIX) => {}
        _ => {
          tool.insert_section(section.clone());
        }
      }
    }

    tool
  }

  /// # Errors
  ///
  /// Returns an error where the tool's `LoadLTX` refuses the part: no `[main]` or `[modif]`, another version, no flags
  /// where the tool requires them, an object of another class, or an object field missing or malformed.
  pub fn read_from_text_part(part: &EditableTextPart) -> XrfResult<Self> {
    let header: EditablePartHeader = part
      .get_header(T::TOOL_VERSION_KEY)?
      .ok_or_else(|| XrfError::invalid(format!("Part has no section [{}]", EditablePartHeader::SECTION)))?;

    if header.version != T::TOOL_VERSION || (T::KEEPS_FLAGS && header.flags.is_none()) {
      return Err(XrfError::invalid(format!(
        "Part of class {} holds tool version {}{}, where the tool reads version {}{}",
        T::CLASS_ID,
        header.version,
        if header.flags.is_some() { " with flags" } else { "" },
        T::TOOL_VERSION,
        if T::KEEPS_FLAGS { " with flags" } else { "" }
      )));
    }

    let objects: Vec<T> = part
      .get_objects()?
      .iter()
      .map(|object| {
        let class_id: i32 = object.get_class_id()?;

        if class_id != T::CLASS_ID {
          return Err(XrfError::invalid(format!(
            "Object [{}] is of class {class_id}, not the tool's {}",
            object.section.get_name(),
            T::CLASS_ID
          )));
        }

        T::read_from_object(object)
      })
      .collect::<XrfResult<Vec<T>>>()?;

    Ok(Self {
      guid: part.get_guid()?,
      flags: header.flags,
      modification: EditablePartModification::read_from_section(
        part.ini.get_section_required(EditablePartModification::SECTION)?,
      )?,
      objects,
      tool_data: Self::read_tool_data(part),
    })
  }

  /// Converts to the text part `EScene::SaveToolLTX` writes.
  ///
  /// # Errors
  ///
  /// Returns an error when the part holds more objects than `[main]` can count.
  pub fn to_text_part(&self) -> XrfResult<EditableTextPart> {
    let mut ini: IniFile = IniFile::default();

    EditablePartHeader {
      version: T::TOOL_VERSION,
      objects_count: u32::try_from(self.objects.len())
        .map_err(|_| XrfError::invalid(format!("Part holds {} objects", self.objects.len())))?,
      flags: self.flags,
    }
    .write_to_section(ini.section_mut(EditablePartHeader::SECTION), T::TOOL_VERSION_KEY);
    self
      .modification
      .write_to_section(ini.section_mut(EditablePartModification::SECTION));

    for section in self.tool_data.get_sections() {
      let written: &mut IniSection = ini.section_mut(section.get_name());

      for field in section.get_fields() {
        written.set(field.key.clone(), field.value.clone());
      }
    }

    for (index, object) in self.objects.iter().enumerate() {
      let name: String = EditablePartObject::get_section_name(index);
      let section: &mut IniSection = ini.section_mut(&name);

      section.set("clsid", T::CLASS_ID.to_string());
      object.write_to_ini(&mut ini, &name);
    }

    let mut part: EditableTextPart = EditableTextPart { ini };

    part.set_guid(&self.guid);

    Ok(part)
  }

  /// Reads the part of a scene's tool.
  ///
  /// # Errors
  ///
  /// Returns an error when the tool is not [`EditableToolObject::TOOL_NAME`] or holds other than one text part, or when
  /// [`Self::read_from_text_part`] fails.
  pub fn read_from_scene_tool(tool: &EditableSceneTool) -> XrfResult<Self> {
    match tool.parts.as_slice() {
      [EditableLevelPart::Text(part)] if tool.name == T::TOOL_NAME => Self::read_from_text_part(part),
      _ => Err(XrfError::invalid(format!(
        "Scene tool '{}' of {} parts is not the one text part of tool '{}'",
        tool.name,
        tool.parts.len(),
        T::TOOL_NAME
      ))),
    }
  }

  /// Converts to a scene's tool named [`EditableToolObject::TOOL_NAME`], with this as its one text part.
  ///
  /// # Errors
  ///
  /// Fails as [`Self::to_text_part`] does.
  pub fn to_scene_tool(&self) -> XrfResult<EditableSceneTool> {
    Ok(EditableSceneTool {
      name: T::TOOL_NAME.to_owned(),
      parts: vec![EditableLevelPart::Text(self.to_text_part()?)],
    })
  }
}
