use xrf_error::XrfResult;
use xrf_ini::IniFile;

use crate::part::editable_part_header::EditablePartHeader;
use crate::part::editable_part_object::EditablePartObject;

/// Object of one of the Level Editor's object tools, stored in its `[object_N]` section and the sections named after
/// it. The constants describe the tool's part.
pub trait EditableToolObject: Sized {
  /// `ObjClassID` of the tool's objects, written as their `clsid`.
  const CLASS_ID: i32;

  /// `ClassName` of the tool, which names its part file `<name>.part` (`EScene::LevelPartName`).
  const TOOL_NAME: &'static str;

  /// `*_TOOLS_VERSION`, the only `[main]` version the tool's `LoadLTX` reads; 0 for every object tool of the CoP SDK.
  const TOOL_VERSION: u32 = 0;

  /// Key of the version in `[main]`: `version`, or `glow_tool_version` for the glow tool (`ESceneGlowToolsIO.cpp`).
  const TOOL_VERSION_KEY: &'static str = EditablePartHeader::VERSION_KEY;

  /// Whether the tool keeps `flags` in `[main]`, which its `LoadLTX` then requires.
  const KEEPS_FLAGS: bool = false;

  /// # Errors
  ///
  /// Returns an error when a field the object needs is missing or malformed.
  fn read_from_object(object: &EditablePartObject<'_>) -> XrfResult<Self>;

  /// Writes the object's fields except `clsid` under `section`, and any section named after it.
  fn write_to_ini(&self, ini: &mut IniFile, section: &str);

  /// Writes the data a new tool saves beyond its header, which its `LoadLTX` requires; nothing for most tools.
  fn write_new_tool_data(_tool_data: &mut IniFile) {}
}
