use serde::{Deserialize, Serialize};

use crate::record::file_digest::FileDigest;
use crate::record::record_path::RecordPath;

/// File that a unit of a build read or wrote, with its digest at that time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildFile {
  pub path: RecordPath,
  pub digest: FileDigest,
}
