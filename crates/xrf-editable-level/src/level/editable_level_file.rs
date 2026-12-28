use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::read_file;
use xrf_ini::IniFile;

use crate::level::editable_build_params::EditableBuildParams;
use crate::level::editable_level_camera::EditableLevelCamera;
use crate::level::editable_level_guid::EditableLevelGuid;
use crate::level::editable_level_options::EditableLevelOptions;
use crate::part::editable_ini_format::EDITABLE_INI_FORMAT;

/// Main file of a scene, the `.level` under `$maps$` (`EScene::SaveLTX`): GUID, version, level options, build
/// parameters, camera and owner tag.
///
/// It keeps the [`IniFile`] it was read as, so it writes back byte for byte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditableLevelFile {
  pub ini: IniFile,
}

impl EditableLevelFile {
  /// `CURRENT_FILE_VERSION`, the only version `EScene::LoadLTX` opens.
  pub const VERSION: u32 = 5;

  /// Extension of a scene's main file.
  pub const EXTENSION: &str = "level";

  /// Creates a main file with every section `EScene::SaveLTX` writes, reserved fields included.
  pub fn new(
    guid: &EditableLevelGuid,
    options: &EditableLevelOptions,
    build_params: &EditableBuildParams,
    camera: &EditableLevelCamera,
    owner: &str,
    create_time: u32,
  ) -> Self {
    let mut file: Self = Self::default();

    file.ini.section_mut("version").set("value", Self::VERSION.to_string());
    file.set_guid(guid);
    file.set_level_options(options);
    file.set_build_params(build_params);
    camera.write_to_section(file.ini.section_mut(EditableLevelCamera::SECTION));

    let section = file.ini.section_mut("level_tag");

    section.set("owner", owner);
    section.set("create_time", create_time.to_string());

    file
  }

  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or [`Self::read_from_bytes`] refuses it.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    let bytes: Vec<u8> = read_file(path, "Level scene was not read")?;

    Self::read_from_bytes(&bytes)
  }

  /// Reads a scene's main file and checks its version and GUID, as the editor does before opening it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a file [`EDITABLE_INI_FORMAT`] reads, the version is not
  /// [`Self::VERSION`], or the GUID is missing or malformed.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    let file: Self = Self {
      ini: IniFile::read_from_bytes_as(bytes, &EDITABLE_INI_FORMAT)?,
    };
    let version: u32 = file.get_version()?;

    if version != Self::VERSION {
      return Err(XrfError::invalid(format!(
        "Level scene version {version} is not {}, the only one the Level Editor opens",
        Self::VERSION
      )));
    }

    file.get_guid()?;

    Ok(file)
  }

  /// # Errors
  ///
  /// Returns an error when the file would not read back as itself (`IniFile::write_to_string_as`) or does not encode
  /// as Windows-1251.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    self.ini.write_to_bytes_as(&EDITABLE_INI_FORMAT)
  }

  /// # Errors
  ///
  /// Returns an error when `[version] value` is missing or not an unsigned integer.
  pub fn get_version(&self) -> XrfResult<u32> {
    self.ini.get_section_required("version")?.get_parsed::<u32>("value")
  }

  /// # Errors
  ///
  /// Returns an error when the `[guid]` section is missing or malformed.
  pub fn get_guid(&self) -> XrfResult<EditableLevelGuid> {
    EditableLevelGuid::read_from_section(self.ini.get_section_required(EditableLevelGuid::SECTION)?)
  }

  pub fn set_guid(&mut self, guid: &EditableLevelGuid) {
    guid.write_to_section(self.ini.section_mut(EditableLevelGuid::SECTION));
  }

  /// # Errors
  ///
  /// Returns an error when `[level_options]` is missing or a field of it is missing or malformed.
  pub fn get_level_options(&self) -> XrfResult<EditableLevelOptions> {
    EditableLevelOptions::read_from_section(self.ini.get_section_required(EditableLevelOptions::SECTION)?)
  }

  pub fn set_level_options(&mut self, options: &EditableLevelOptions) {
    options.write_to_section(self.ini.section_mut(EditableLevelOptions::SECTION));
  }

  /// # Errors
  ///
  /// Returns an error when `[build_params]` is missing or a field of it is missing or malformed.
  pub fn get_build_params(&self) -> XrfResult<EditableBuildParams> {
    EditableBuildParams::read_from_section(self.ini.get_section_required(EditableBuildParams::SECTION)?)
  }

  pub fn set_build_params(&mut self, params: &EditableBuildParams) {
    params.write_to_section(self.ini.section_mut(EditableBuildParams::SECTION));
  }

  /// Reads the editor's camera at the time the scene was saved.
  ///
  /// # Errors
  ///
  /// Returns an error when `[camera]` is missing, or its `pos` or `hpb` is not three floats.
  pub fn get_camera(&self) -> XrfResult<EditableLevelCamera> {
    EditableLevelCamera::read_from_section(self.ini.get_section_required(EditableLevelCamera::SECTION)?)
  }
}
