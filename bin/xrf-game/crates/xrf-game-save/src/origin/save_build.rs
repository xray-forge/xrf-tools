use std::fmt::{self, Display, Formatter};

use xrf_game_archive::Archived;

/// The build that wrote a save, as `xrf-build-info` records a binary.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveBuild {
  /// The game's crate version.
  pub version: String,
  /// The full commit its sources were at, `None` where the build could not tell.
  pub commit: Option<String>,
  /// Whether the checkout had uncommitted changes, so the commit alone does not name its sources.
  pub is_dirty: bool,
}

impl SaveBuild {
  /// Whether `other` was built from the same version and commit. Neither knowing its commit counts as the same source
  /// only at the same version.
  pub fn is_same_source(&self, other: &Self) -> bool {
    self.version == other.version && self.commit == other.commit
  }
}

impl Display for SaveBuild {
  /// Formats the version, then the short commit and whether it was dirty, as `0.1.0 (1a2b3c4, dirty)`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", self.version)?;

    match (&self.commit, self.is_dirty) {
      (Some(commit), is_dirty) => {
        let short: &str = commit
          .char_indices()
          .nth(7)
          .map_or(commit.as_str(), |(end, _)| &commit[..end]);

        write!(formatter, " ({short}{})", if is_dirty { ", dirty" } else { "" })
      }
      (None, true) => write!(formatter, " (dirty)"),
      (None, false) => Ok(()),
    }
  }
}
