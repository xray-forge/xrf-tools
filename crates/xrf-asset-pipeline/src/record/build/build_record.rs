use std::path::Path;

use serde::Deserialize;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compile::GamedataProfile;
use crate::record::RecordPath;
use crate::record::build::build_record_head::BuildRecordHead;
use crate::record::build::build_unit::BuildUnit;
use crate::record::tree_record::TreeRecord;

/// Record at the root of a compiled gamedata, `build.xrf.json`: what each file was built from. Only a compile writes
/// it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildRecord {
  /// Version of the tools that built the gamedata; empty when the caller named none.
  pub tool: String,
  /// Profile the gamedata was compiled with.
  #[serde(default)]
  pub profile: GamedataProfile,
  /// Units by key: `<rule>:<path>`, or `<part>:<level>` for a part of a level.
  pub units: BTreeMap<String, BuildUnit>,
}

impl BuildRecord {
  pub const FILE_NAME: &'static str = "build.xrf.json";

  /// Directory beside the record where a `dev` compile keeps the files that units hand on, by record path, so a later
  /// compile can rebuild one part of a level alone.
  ///
  /// It is only a cache. A file is used only with the digest in the record; otherwise the part that made it is built
  /// again.
  pub const STORE_DIRECTORY: &'static str = ".xrf-build";

  const SCHEMA: u32 = 1;

  /// Reads the record of the gamedata at `root`; `None` when it has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the record cannot be read, or has a schema this version does not know.
  pub fn read(root: &Path) -> XrfResult<Option<Self>> {
    TreeRecord::read(root, Self::FILE_NAME, Self::SCHEMA)
  }

  /// Returns the path in the store of the file handed on at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the store path is not a valid engine path.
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
