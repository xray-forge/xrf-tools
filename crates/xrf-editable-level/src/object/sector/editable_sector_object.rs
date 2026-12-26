use xrf_error::{XrfError, XrfResult};
use xrf_ini::{IniFile, IniSection};

use crate::level::editable_level_value::EditableLevelValue;
use crate::object::editable_custom_object::EditableCustomObject;
use crate::object::editable_tool_object::EditableToolObject;
use crate::object::sector::editable_sector_item::EditableSectorItem;
use crate::part::editable_part_object::EditablePartObject;

/// Sector of a scene, `CSector` in `sector.part`: meshes the renderer culls together, joined to other sectors by
/// portals.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableSectorObject {
  pub object: EditableCustomObject,
  /// Colour in the editor: red, green, blue and alpha bytes.
  pub color: [u8; 4],
  /// Whether the sector takes everything no other sector holds.
  pub is_default: bool,
  pub items: Vec<EditableSectorItem>,
  /// Index of the level map the sector switches to, 255 for none (`m_map_idx`).
  pub map_index: u8,
}

impl EditableSectorObject {
  /// `SECTOR_VERSION`, the version the editor writes.
  pub const VERSION: u32 = 0x12;

  /// Oldest version `CSector::LoadLTX` reads, which has no map index.
  pub const MIN_VERSION: u32 = 0x11;

  /// Map index of a sector that switches to none.
  pub const NO_MAP: u8 = u8::MAX;

  fn read_color(section: &IniSection) -> XrfResult<[u8; 4]> {
    let value: &str = section.get_required("sector_color")?;
    let channels: Vec<u8> = value
      .split(',')
      .map(|channel| channel.trim().parse::<u8>())
      .collect::<Result<Vec<u8>, _>>()
      .map_err(|error| {
        XrfError::invalid(format!(
          "[{}] sector_color '{value}' is not four bytes: {error}",
          section.get_name()
        ))
      })?;

    channels.try_into().map_err(|channels: Vec<u8>| {
      XrfError::invalid(format!(
        "[{}] sector_color '{value}' holds {} channels, not four",
        section.get_name(),
        channels.len()
      ))
    })
  }
}

impl EditableToolObject for EditableSectorObject {
  /// `OBJCLASS_SECTOR`.
  const CLASS_ID: i32 = 8;
  const TOOL_NAME: &'static str = "sector";
  const KEEPS_FLAGS: bool = true;

  /// Reads the object as `CSector::LoadLTX` does, refusing a version before [`Self::MIN_VERSION`] or a sector with no
  /// item.
  fn read_from_object(object: &EditablePartObject<'_>) -> XrfResult<Self> {
    let section: &IniSection = object.section;
    let version: u32 = section.get_parsed::<u32>("version")?;
    let count: u32 = EditableLevelValue::read_u32(section, "items_count")?;

    if version < Self::MIN_VERSION || count == 0 {
      return Err(XrfError::invalid(format!(
        "Sector [{}] is of version {version} with {count} items, where the editor loads version {} or later with \
         one or more",
        section.get_name(),
        Self::MIN_VERSION
      )));
    }

    Ok(Self {
      object: EditableCustomObject::read_from_section(section)?,
      color: Self::read_color(section)?,
      is_default: EditableLevelValue::read_bool(section, "default")?,
      items: (0..count)
        .map(|index| {
          Ok(EditableSectorItem {
            object: section
              .get_required(&format!("item_object_name_{index:04}"))?
              .to_owned(),
            mesh: section.get_required(&format!("item_mesh_name_{index:04}"))?.to_owned(),
          })
        })
        .collect::<XrfResult<Vec<EditableSectorItem>>>()?,
      map_index: if version >= Self::VERSION {
        section.get_parsed::<u8>("change_map_to_idx")?
      } else {
        Self::NO_MAP
      },
    })
  }

  /// Writes the object as `CSector::SaveLTX` does, at [`Self::VERSION`].
  fn write_to_ini(&self, ini: &mut IniFile, section: &str) {
    let section: &mut IniSection = ini.section_mut(section);
    let [red, green, blue, alpha] = self.color;

    self.object.write_to_section(section);
    section.set("version", Self::VERSION.to_string());
    section.set("sector_color", format!("{red}, {green}, {blue}, {alpha}"));
    section.set("default", EditableLevelValue::format_bool(self.is_default));
    section.set("items_count", self.items.len().to_string());

    for (index, item) in self.items.iter().enumerate() {
      section.set(format!("item_object_name_{index:04}"), item.object.clone());
      section.set(format!("item_mesh_name_{index:04}"), item.mesh.clone());
    }

    section.set("change_map_to_idx", self.map_index.to_string());
  }
}
