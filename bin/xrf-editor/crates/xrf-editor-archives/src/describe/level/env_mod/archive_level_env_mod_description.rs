use serde::Serialize;
use xray_level::LevelEnvModFile;
use xrf_error::XrfResult;

use crate::describe::level::env_mod::ArchiveLevelEnvModifier;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's local weather overrides.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelEnvModDescription {
  pub version: u32,
  pub modifiers: Vec<ArchiveLevelEnvModifier>,
}

impl ArchiveLevelEnvModDescription {
  /// Reads the weather overrides of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a list of weather overrides.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelEnvModFile = LevelEnvModFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      modifiers: ArchiveLevelEnvModifier::of_all(&file.modifiers),
    })
  }
}
