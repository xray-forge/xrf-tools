use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_fs::HostFileName;

use crate::pack::config::{ArchivePackDirectory, ArchiveVolumeSettings};

/// Configuration of one packed volume set.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePackConfig {
  /// Root the archived names are relative to, normally a `gamedata` directory.
  pub source: PathBuf,
  pub destination: PathBuf,
  /// Base name of the volumes: `<name>.db` for one, `<name>.db0`, `<name>.db1` and so on for several, with the
  /// configured extension.
  pub name: String,
  pub include_files: Vec<String>,
  pub include_directories: Vec<ArchivePackDirectory>,
  pub exclude_directories: Vec<ArchivePackDirectory>,
  /// Extension patterns from `[options] exclude_exts`, matched against the extension with its dot.
  pub exclude_extensions: Vec<String>,
  /// Whether to apply the skip rules xrCompress hard-codes for editor and source leftovers.
  pub is_with_skip_list: bool,
  /// Settings of the written volumes.
  #[serde(flatten)]
  pub volume_settings: ArchiveVolumeSettings,
}

impl ArchivePackConfig {
  pub fn new<S: AsRef<Path>, D: AsRef<Path>>(source: S, destination: D, name: &str) -> Self {
    Self {
      source: source.as_ref().into(),
      destination: destination.as_ref().into(),
      name: name.into(),
      include_files: Vec::new(),
      include_directories: Vec::new(),
      exclude_directories: Vec::new(),
      exclude_extensions: Vec::new(),
      is_with_skip_list: true,
      volume_settings: ArchiveVolumeSettings::default(),
    }
  }

  /// Refuses volume settings no engine-mountable archive can have, and a name that is not a plain file name and could
  /// publish outside the destination.
  pub(crate) fn validate_for_packing(&self) -> XrfResult {
    HostFileName::new(&self.name, "Archive name")?;

    self.volume_settings.validate()
  }

  /// Returns the name of one volume of a set, `<name>.<extension><index>`.
  pub fn volume_name(&self, index: usize) -> String {
    format!(
      "{}.{}{index}",
      self.name,
      self.volume_settings.volume_extension.as_str()
    )
  }

  /// Returns the name of a set of one volume, `<name>.<extension>`.
  pub fn single_volume_name(&self) -> String {
    format!("{}.{}", self.name, self.volume_settings.volume_extension.as_str())
  }
}

#[cfg(test)]
mod tests {
  use super::{ArchivePackConfig, ArchiveVolumeSettings};
  use crate::pack::config::ArchiveVolumeExtension;

  #[test]
  fn defaults_match_the_engine() {
    let config: ArchivePackConfig = ArchivePackConfig::new("gamedata", "db", "configs");

    assert!(config.is_with_skip_list, "the vanilla skip list is on by default");
    assert!(config.validate_for_packing().is_ok(), "a fresh configuration packs");
  }

  #[test]
  fn names_volumes_the_way_the_engine_mounts_them() {
    let mut config: ArchivePackConfig = ArchivePackConfig::new("gamedata", "db", "levels");

    assert_eq!(config.volume_name(0), "levels.db0");
    assert_eq!(config.volume_name(12), "levels.db12");

    config.volume_settings.volume_extension = ArchiveVolumeExtension::Xdb;

    assert_eq!(config.volume_name(0), "levels.xdb0");

    config.volume_settings.volume_extension = ArchiveVolumeExtension::Xrfdb;

    assert_eq!(config.volume_name(1), "levels.xrfdb1");
    assert_eq!(config.single_volume_name(), "levels.xrfdb");
  }

  #[test]
  fn refuses_a_volume_size_no_set_can_be_written_at() {
    let mut config: ArchivePackConfig = ArchivePackConfig::new("gamedata", "db", "configs");

    config.volume_settings.max_volume_size = Some(ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX + 1);

    assert!(
      config.validate_for_packing().is_err(),
      "the volume settings are part of the gate"
    );
  }

  #[test]
  fn reads_a_configuration_written_before_the_oversized_flag_existed() {
    // An older file without the newer fields must still load with safe defaults.
    let config: ArchivePackConfig = serde_json::from_str(
      r#"{"source":"gamedata","destination":"db","name":"configs","includeFiles":[],"includeDirectories":[],
          "excludeDirectories":[],"excludeExtensions":[],"isWithSkipList":true,"header":null,"mode":"Compress",
          "maxVolumeSize":1024,"volumeExtension":"Db"}"#,
    )
    .expect("a configuration without the field parses");

    assert!(!config.volume_settings.is_with_oversized_volumes);
    assert_eq!(config.volume_settings.max_volume_size, Some(1024));
    assert_eq!(config.volume_settings.header, None);
  }

  #[test]
  fn writes_the_volume_settings_beside_its_own_fields() {
    // The volume settings are flattened, so `maxVolumeSize` is a top-level field.
    let mut config: ArchivePackConfig = ArchivePackConfig::new("gamedata", "db", "configs");

    config.volume_settings.max_volume_size = Some(1024);

    let json: serde_json::Value = serde_json::to_value(config).expect("a configuration serializes");

    assert_eq!(json["maxVolumeSize"], 1024);
    assert_eq!(json["mode"], "Compress");
    assert!(json.get("volumeSettings").is_none(), "{json}");
  }
}
