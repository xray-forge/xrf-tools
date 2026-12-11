use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compile::GamedataProfile;
use crate::record::RecordPath;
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
  /// Each unit, `<rule>:<path>` or a level's part `<part>:<level>`, and what it is built from.
  pub units: BTreeMap<String, BuildUnit>,
}

impl BuildRecord {
  pub const FILE_NAME: &'static str = "build.xrf.json";

  /// The directory beside the record a `dev` compile keeps what units hand on to later ones in, by their paths on
  /// record, so a later compile can rebuild one part of a level and not those before it. Only a cache: a file is taken
  /// where its digest is the one the record names, and the part that made it is built again where it is not.
  pub const STORE_DIRECTORY: &'static str = ".xrf-build";

  const SCHEMA: u32 = 1;

  /// The record of the gamedata at `root`, or none where it holds none.
  ///
  /// # Errors
  ///
  /// Returns an error when the record cannot be read, or is of a schema this version does not know.
  pub fn read(root: &Path) -> XrfResult<Option<Self>> {
    TreeRecord::read(root, Self::FILE_NAME, Self::SCHEMA)
  }

  /// Where the store holds the file handed on at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the store's path of it is no path the engine can name.
  pub(crate) fn get_stored(path: &RecordPath) -> XrfResult<XrayLogicalPath> {
    XrayLogicalPath::new(Self::STORE_DIRECTORY)?.join(path.as_str())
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
