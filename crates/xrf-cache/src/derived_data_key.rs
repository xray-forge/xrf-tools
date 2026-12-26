use std::fmt::{Display, Formatter, Result};

use xrf_hash::{ContentKey, DigestHex};

/// Key of data in a [`crate::DerivedDataCache`], written `<bucket>-<digest>`.
///
/// The bucket names the kind of data. The digest covers every input, the revision of the deriving code included, so a
/// changed input never reads stale data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DerivedDataKey {
  bucket: &'static str,
  digest: [u8; 16],
}

impl DerivedDataKey {
  /// Creates a key in `bucket` from a digest of the inputs.
  pub fn new(bucket: &'static str, digest: [u8; 16]) -> Self {
    Self { bucket, digest }
  }

  /// Creates a key in `bucket` by hashing `inputs` together with [`ContentKey::of_parts`].
  pub fn of(bucket: &'static str, inputs: &[&[u8]]) -> Self {
    Self::new(bucket, ContentKey::of_parts(inputs))
  }

  pub fn get_bucket(&self) -> &'static str {
    self.bucket
  }

  pub fn get_digest(&self) -> &[u8; 16] {
    &self.digest
  }

  /// Returns the entry's file name, `<bucket>-<digest>.bin`.
  pub(crate) fn format_entry(&self) -> String {
    format!("{self}.bin")
  }
}

impl Display for DerivedDataKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    write!(formatter, "{}-{}", self.bucket, DigestHex(&self.digest))
  }
}
