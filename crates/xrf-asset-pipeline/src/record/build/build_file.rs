use serde::{Deserialize, Serialize};

use crate::record::file_digest::FileDigest;
use crate::record::record_path::RecordPath;

/// One file a unit of a build read or wrote, and its content then.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildFile {
  pub path: RecordPath,
  pub sha256: FileDigest,
}
