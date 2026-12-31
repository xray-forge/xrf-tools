#[derive(Clone, Copy)]
pub(crate) enum Access {
  Read,
  Write,
  ReadWrite,
}

impl Access {
  /// Words for a storage texture's access.
  pub(super) const WORDS: &[&str] = &["read", "write", "read_write"];

  /// Returns the access word of a WGSL storage texture type.
  pub(crate) fn get_wgsl_name(self) -> &'static str {
    match self {
      Self::Read => "read",
      Self::Write => "write",
      Self::ReadWrite => "read_write",
    }
  }
}
