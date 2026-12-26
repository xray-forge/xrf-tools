use std::fmt::{Display, Formatter, Result as FormatResult};

/// Side of a comparison. [`ArchivePatchSide`](crate::ArchivePatchSide) is what one side holds for one entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchivePatchRole {
  /// Release being patched, which the player already has.
  Base,
  /// New build that the patch delivers.
  Target,
}

impl ArchivePatchRole {
  /// Returns the lower-case name of the side, for use inside a sentence.
  pub(crate) const fn as_str(self) -> &'static str {
    match self {
      Self::Base => "base",
      Self::Target => "target",
    }
  }

  /// Returns the label of the side in printed lines.
  pub(crate) const fn as_label(self) -> &'static str {
    match self {
      Self::Base => "Base",
      Self::Target => "Target",
    }
  }
}

impl Display for ArchivePatchRole {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    formatter.write_str(self.as_str())
  }
}
