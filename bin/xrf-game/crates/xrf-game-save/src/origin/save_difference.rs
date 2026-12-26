use std::fmt::{self, Display, Formatter};

use crate::origin::save_build::SaveBuild;
use crate::origin::save_level::SaveLevel;

/// Difference between a save's origin and the loading game's.
///
/// A load warns about it and continues: entries naming a missing key are dropped, and the digest is not checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveDifference {
  /// Different version or commit.
  Build { saved: SaveBuild, current: SaveBuild },
  /// Different spawn that the game started from.
  Spawn { saved: String, current: String },
  /// Different level, or the same level built from other files.
  Level { saved: SaveLevel, current: SaveLevel },
  /// Changed key space: the save's keys that the game lacks, and the number of keys the game added.
  KeySpace {
    name: String,
    missing: Vec<String>,
    added: usize,
  },
}

impl SaveDifference {
  /// Most missing keys a line names before it only counts the rest.
  const LISTED_KEYS: usize = 5;
}

impl Display for SaveDifference {
  /// Writes one line of a load's warning.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Build { saved, current } => write!(formatter, "Saved by build {saved}, loaded by {current}"),
      Self::Spawn { saved, current } => write!(formatter, "Saved from spawn '{saved}', loaded on '{current}'"),
      Self::Level { saved, current } => write!(formatter, "Saved on level {saved}, now {current}"),
      Self::KeySpace { name, missing, added } => {
        write!(formatter, "The game's {name} changed: ")?;

        if !missing.is_empty() {
          let listed: Vec<&str> = missing.iter().take(Self::LISTED_KEYS).map(String::as_str).collect();

          write!(formatter, "{} gone ({}", missing.len(), listed.join(", "))?;

          if missing.len() > Self::LISTED_KEYS {
            write!(formatter, " and {} more", missing.len() - Self::LISTED_KEYS)?;
          }

          write!(formatter, "), what named them dropped")?;

          if *added > 0 {
            write!(formatter, "; ")?;
          }
        }

        if *added > 0 {
          write!(formatter, "{added} added")?;
        }

        Ok(())
      }
    }
  }
}
