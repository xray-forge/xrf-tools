use xrf_error::XrfResult;
use xrf_ini::IniSection;

use crate::level::editable_level_value::EditableLevelValue;

/// Header of an object tool's text part, `[main]`: the object count of `ESceneCustomOTool::SaveLTX`, and the tool's
/// version and flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditablePartHeader {
  /// Version of the tool, under `version` or the glow tool's `glow_tool_version`.
  pub version: u32,
  /// Number of `[object_N]` sections, numbered from 0.
  pub objects_count: u32,
  /// Flags of the tool. Scene objects, lights, sectors, portals, spawns and glows write them; particles, sounds,
  /// shapes, ways and fog volumes do not.
  pub flags: Option<u32>,
}

impl EditablePartHeader {
  pub const SECTION: &str = "main";

  /// Key of the version for most tools.
  pub const VERSION_KEY: &str = "version";

  /// Key of the object count.
  pub const OBJECTS_COUNT_KEY: &str = "objects_count";

  /// Key of the flags.
  pub const FLAGS_KEY: &str = "flags";

  /// Reads the header of a tool that stores its version under `version_key`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the field that is missing or not an unsigned integer.
  pub fn read_from_section(section: &IniSection, version_key: &str) -> XrfResult<Self> {
    Ok(Self {
      version: section.get_parsed::<u32>(version_key)?,
      objects_count: section.get_parsed::<u32>(Self::OBJECTS_COUNT_KEY)?,
      flags: section
        .get(Self::FLAGS_KEY)
        .map(|_| EditableLevelValue::read_u32(section, Self::FLAGS_KEY))
        .transpose()?,
    })
  }

  /// Writes the header of a tool that stores its version under `version_key`.
  pub fn write_to_section(&self, section: &mut IniSection, version_key: &str) {
    section.set(version_key, self.version.to_string());
    section.set(Self::OBJECTS_COUNT_KEY, self.objects_count.to_string());

    if let Some(flags) = self.flags {
      section.set(Self::FLAGS_KEY, EditableLevelValue::format_u32(flags));
    }
  }
}
