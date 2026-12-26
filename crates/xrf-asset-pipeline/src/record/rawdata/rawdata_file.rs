use serde::{Deserialize, Serialize};

use crate::record::file_digest::FileDigest;

/// File of a rawdata tree that a decompile wrote. A file without an entry is authored, and one with another digest was
/// edited since.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawdataFile {
  /// Digest of the file as the decompile wrote it.
  pub seeded: FileDigest,
}
