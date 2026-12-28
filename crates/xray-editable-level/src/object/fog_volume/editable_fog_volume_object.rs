use xrf_error::{XrfError, XrfResult};
use xrf_ini::{IniFile, IniSection};

use crate::level::editable_level_value::EditableLevelValue;
use crate::object::editable_custom_object::EditableCustomObject;
use crate::object::editable_tool_object::EditableToolObject;
use crate::object::fog_volume::editable_fog_volume_kind::EditableFogVolumeKind;
use crate::object::shape::editable_shape::EditableShape;
use crate::part::editable_part_object::EditablePartObject;

/// Volume of fog, `EFogVolume` in `fog_volume.part`. Only its transform places the unit box the renderer simulates in.
/// The build exports each group, one emitter and its occlusion volumes, into `level.fog_vol`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableFogVolumeObject {
  pub object: EditableCustomObject,
  pub shape: EditableShape,
  pub kind: EditableFogVolumeKind,
  /// `group_id` of the volumes exported together; [`Self::UNGROUPED`] for one never grouped.
  pub group: u32,
}

impl EditableFogVolumeObject {
  /// `FOG_VOL_VERSION`, written over the shape's `version`.
  pub const VERSION: u32 = 2;

  /// `fvEmitter` and `fvOcclusion`, the values of the key the editor spells `folume_type`.
  pub const EMITTER: u8 = 0;
  pub const OCCLUSION: u8 = 1;

  /// Group of an ungrouped volume, `u32(-1)`.
  pub const UNGROUPED: u32 = u32::MAX;

  /// Profile of a new emitter.
  pub const DEFAULT_PROFILE: &'static str = "environment\\fog\\default.ltx";

  /// Returns the emitter's profile, or `None` for an occlusion volume.
  pub fn get_profile(&self) -> Option<&str> {
    match &self.kind {
      EditableFogVolumeKind::Emitter { profile } => Some(profile),
      EditableFogVolumeKind::Occlusion => None,
    }
  }
}

impl EditableToolObject for EditableFogVolumeObject {
  /// `OBJCLASS_FOG_VOL`.
  const CLASS_ID: i32 = 15;
  const TOOL_NAME: &'static str = "fog_volume";

  /// Reads the object as `EFogVolume::LoadLTX` does: the type and group from version 1, an emitter's profile from
  /// version 2, and defaults before that.
  fn read_from_object(object: &EditablePartObject<'_>) -> XrfResult<Self> {
    let section: &IniSection = object.section;
    let version: u32 = EditableLevelValue::read_u32(section, "version")?;
    let (kind, group): (u8, u32) = if version > 0 {
      (
        section.get_parsed::<u8>("folume_type")?,
        EditableLevelValue::read_u32(section, "group_id")?,
      )
    } else {
      (Self::EMITTER, Self::UNGROUPED)
    };

    Ok(Self {
      object: EditableCustomObject::read_from_section(section)?,
      shape: EditableShape::read_from_section(section)?,
      kind: match kind {
        Self::EMITTER => EditableFogVolumeKind::Emitter {
          profile: if version > 1 {
            section.get_required("profile")?.to_owned()
          } else {
            Self::DEFAULT_PROFILE.to_owned()
          },
        },
        Self::OCCLUSION => EditableFogVolumeKind::Occlusion,
        kind => {
          return Err(XrfError::invalid(format!(
            "Fog volume [{}] is of type {kind}, neither an emitter nor an occlusion",
            section.get_name()
          )));
        }
      },
      group,
    })
  }

  /// Writes the object as `EFogVolume::SaveLTX` does, at [`Self::VERSION`]; only an emitter has a profile.
  fn write_to_ini(&self, ini: &mut IniFile, section: &str) {
    let section: &mut IniSection = ini.section_mut(section);

    self.object.write_to_section(section);
    self.shape.write_to_section(section);
    section.set("version", Self::VERSION.to_string());
    section.set(
      "folume_type",
      match self.kind {
        EditableFogVolumeKind::Emitter { .. } => Self::EMITTER,
        EditableFogVolumeKind::Occlusion => Self::OCCLUSION,
      }
      .to_string(),
    );
    section.set("group_id", EditableLevelValue::format_u32(self.group));

    if let Some(profile) = self.get_profile() {
      section.set("profile", profile.to_owned());
    }
  }
}
