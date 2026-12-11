use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use xrf_error::XrfResult;

use crate::compile::GamedataProfile;
use crate::record::build::build_record_head::BuildRecordHead;
use crate::record::build::build_unit::BuildUnit;
use crate::record::tree_record::TreeRecord;

/// The record at a compiled gamedata's root, `build.xrf.json`: what every file in it was built from. Only a compile
/// writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildRecord {
  /// The version of the tools that built the gamedata; empty where the caller named none.
  pub tool: String,
  /// How finely the gamedata was compiled.
  #[serde(default)]
  pub profile: GamedataProfile,
  /// Each unit by its rule and what it is built from, `<rule>:<path>`.
  pub units: BTreeMap<String, BuildUnit>,
}

impl BuildRecord {
  pub const FILE_NAME: &'static str = "build.xrf.json";

  const SCHEMA: u32 = 1;

  /// The record of the gamedata at `root`, or none where it holds none.
  ///
  /// # Errors
  ///
  /// Returns an error when the record cannot be read, or is of a schema this version does not know.
  pub fn read(root: &Path) -> XrfResult<Option<Self>> {
    TreeRecord::read(root, Self::FILE_NAME, Self::SCHEMA)
  }

  pub(crate) fn write(&self, root: &Path) -> XrfResult {
    TreeRecord::write(
      root,
      Self::FILE_NAME,
      &TreeRecord::format(
        &BuildRecordHead {
          schema: Self::SCHEMA,
          tool: &self.tool,
          profile: self.profile,
        },
        "units",
        &self.units,
      )?,
    )
  }
}
