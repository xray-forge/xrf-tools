use std::fmt;

/// Id that a linker gives to a module and its symbols: a GUID with an age on Windows, a UUID on macOS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModuleId {
  /// Bytes in the order they are written out.
  guid: [u8; 16],
  /// Number of times an incremental link reused the GUID; 0 on macOS.
  age: u32,
}

impl ModuleId {
  pub(crate) const fn new(guid: [u8; 16], age: u32) -> Self {
    Self { guid, age }
  }

  /// Creates the id of a Windows module, whose files hold the GUID's first three fields little-endian.
  pub(crate) fn of_windows(mut guid: [u8; 16], age: u32) -> Self {
    guid[..4].reverse();
    guid[4..6].reverse();
    guid[6..8].reverse();

    Self::new(guid, age)
  }

  /// Returns whether `guid` is this id's. A `.pdb` counts its age apart from its executable, so only the GUID tells.
  pub(crate) fn is_of_guid(self, guid: [u8; 16]) -> bool {
    self.guid == guid
  }
}

impl fmt::Display for ModuleId {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    for byte in self.guid {
      write!(formatter, "{byte:02X}")?;
    }

    write!(formatter, "{:x}", self.age)
  }
}
