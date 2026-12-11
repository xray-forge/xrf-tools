use serde::{Deserialize, Serialize};

use crate::record::file_digest::FileDigest;

/// One file of a rawdata tree a decompile wrote. A file with no entry is authored; one whose content differs was edited
/// since.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataFile {
  /// Its content as the decompile wrote it.
  pub seeded: FileDigest,
}
