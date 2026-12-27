use std::fmt::{self, Display, Formatter};

use xrf_game_serialization::StateSerialize;

/// Build that wrote a save, as recorded by `xrf-build-info`.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct SaveBuild {
  /// Version of the game's crate.
  pub version: String,
  /// Full commit of the sources; `None` when the build could not find it.
  pub commit: Option<String>,
  /// Whether the checkout had uncommitted changes, so the commit does not identify the sources.
  pub is_dirty: bool,
}

impl SaveBuild {
  /// Returns whether `other` has the same version and commit. Two unknown commits count as equal.
  pub fn is_same_source(&self, other: &Self) -> bool {
    self.version == other.version && self.commit == other.commit
  }
}

impl Display for SaveBuild {
  /// Writes the version, then the short commit and whether it was dirty: `0.1.0 (1a2b3c4, dirty)`.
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
