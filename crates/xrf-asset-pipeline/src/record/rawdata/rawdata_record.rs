use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use xrf_error::XrfResult;

use crate::record::rawdata::rawdata_file::RawdataFile;
use crate::record::rawdata::rawdata_record_head::RawdataRecordHead;
use crate::record::rawdata::rawdata_seed::RawdataSeed;
use crate::record::record_path::RecordPath;
use crate::record::tree_record::TreeRecord;

/// The record at a rawdata tree's root, `rawdata.xrf.json`: what was decompiled into it. Only a decompile writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataRecord {
  pub seed: RawdataSeed,
  pub files: BTreeMap<RecordPath, RawdataFile>,
}

impl RawdataRecord {
  pub const FILE_NAME: &'static str = "rawdata.xrf.json";

  const SCHEMA: u32 = 1;

  /// The record of the tree at `root`, or none where it holds none.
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
        &RawdataRecordHead {
          schema: Self::SCHEMA,
          seed: &self.seed,
        },
        "files",
        &self.files,
      )?,
    )
  }
}
