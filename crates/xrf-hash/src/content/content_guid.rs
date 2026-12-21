use std::io::{Result, Write};

use crate::content::content_key_hasher::ContentKeyHasher;

/// The GUID a build gives content it made: the [`crate::ContentKey`] of everything written to it, so the same input
/// always takes the same identity and a rebuild changes nothing. It names content, never vouches for it: content can be
/// crafted to share a GUID, which no reader of one relies on.
///
/// One rule for every derived GUID the tools write (a level's AI map, the game graph, the spawn, a decompiled scene):
/// two copies of it drifting would make builds of the same input disagree. Write the content with its own GUID field
/// nil, as the engine compares that field and not the bytes behind it.
#[derive(Clone, Default)]
pub struct ContentGuid {
  hasher: ContentKeyHasher,
}

impl ContentGuid {
  pub fn new() -> Self {
    Self::default()
  }

  /// The GUID of `bytes` alone.
  pub fn of(bytes: &[u8]) -> [u8; 16] {
    let mut guid: Self = Self::new();

    guid.update(bytes);
    guid.finish()
  }

  pub fn update(&mut self, bytes: &[u8]) {
    self.hasher.update(bytes);
  }

  /// The 16 bytes of the GUID, the key's little-endian bytes.
  pub fn finish(self) -> [u8; 16] {
    self.hasher.finalize()
  }
}

/// A writer the content writes itself into, as a file would take it.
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
