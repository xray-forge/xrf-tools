use std::io::{Result, Write};

use crate::content::content_key::ContentKey;
use crate::content::content_key_hasher::ContentKeyHasher;

/// GUID derived from written content, its [`ContentKey`], so a rebuild of the same input keeps the same GUID.
///
/// Every derived GUID the tools write uses it. Write the content with its own GUID field nil: the engine compares that
/// field, not the bytes behind it. Content can be crafted to share a GUID, so a GUID never proves what it names.
#[derive(Clone, Default)]
pub struct ContentGuid {
  hasher: ContentKeyHasher,
}

impl ContentGuid {
  pub fn new() -> Self {
    Self::default()
  }

  /// Returns the GUID of `bytes`.
  pub fn of(bytes: &[u8]) -> [u8; 16] {
    ContentKey::of(bytes)
  }

  pub fn update(&mut self, bytes: &[u8]) {
    self.hasher.update(bytes);
  }

  /// Returns the 16 bytes of the GUID, the key in little-endian order.
  pub fn finish(self) -> [u8; 16] {
    self.hasher.finalize()
  }
}

/// Hashes content as a writer streams it.
impl Write for ContentGuid {
  fn write(&mut self, bytes: &[u8]) -> Result<usize> {
    self.update(bytes);

    Ok(bytes.len())
  }

  fn flush(&mut self) -> Result<()> {
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::Write;

  use super::ContentGuid;
  use crate::ContentKey;

  #[test]
  fn takes_the_content_key_of_what_it_was_given() {
    assert_eq!(ContentGuid::of(b"abc"), ContentKey::of(b"abc"));
  }

  #[test]
  fn gives_the_same_guid_however_the_content_arrives() {
    let mut written: ContentGuid = ContentGuid::new();

    written.write_all(b"a").unwrap();
    written.update(b"bc");

    assert_eq!(written.finish(), ContentGuid::of(b"abc"));
  }
}
