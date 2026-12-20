use std::fmt::{Display, Formatter, Result};

use xrf_hash::{ContentKey, DigestHex};

/// What names data derived from game files in a [`crate::DerivedDataCache`]: the kind of data, its bucket, and one
/// digest of every input it was derived from, the revision of the code deriving it among them. A change to any input
/// names other data, so nothing derived from older inputs or older code is read. Written `<bucket>-<digest>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DerivedDataKey {
  bucket: &'static str,
  digest: [u8; 16],
}

impl DerivedDataKey {
  /// The key of data of `bucket` whose inputs are already hashed into `digest`.
  pub fn new(bucket: &'static str, digest: [u8; 16]) -> Self {
    Self { bucket, digest }
  }

  /// The key of data of `bucket` derived from `inputs`, taken together as [`ContentKey::of_parts`] takes them.
  pub fn of(bucket: &'static str, inputs: &[&[u8]]) -> Self {
    Self::new(bucket, ContentKey::of_parts(inputs))
  }

  pub fn get_bucket(&self) -> &'static str {
    self.bucket
  }

  pub fn get_digest(&self) -> &[u8; 16] {
    &self.digest
  }

  /// The name of the file a directory of derived data keeps it in, `<bucket>-<digest>.bin`.
  pub(crate) fn format_entry(&self) -> String {
    format!("{self}.bin")
  }
}

impl Display for DerivedDataKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    write!(formatter, "{}-{}", self.bucket, DigestHex(&self.digest))
  }
}
