use sha2::{Digest, Sha256};

/// The SHA-256 of content, which a build names its sources by.
pub struct ContentHash;

impl ContentHash {
  /// The 32 bytes of the SHA-256 of `bytes`, in the order the hash gives them.
  pub fn of(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
  }
}

#[cfg(test)]
mod tests {
  use super::ContentHash;
  use crate::content::content_guid::ContentGuid;

  #[test]
  fn opens_with_the_guid_of_the_same_content() {
    let hash: [u8; 32] = ContentHash::of(b"abc");

    assert_eq!(hash[..16], ContentGuid::of(b"abc"));
    // The end of the standard's first example: ... b410ff61 f20015ad.
    assert_eq!(hash[24..], [0xB4, 0x10, 0xFF, 0x61, 0xF2, 0x00, 0x15, 0xAD]);
  }
}
