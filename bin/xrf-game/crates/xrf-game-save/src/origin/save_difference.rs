use std::fmt::{self, Display, Formatter};

use crate::origin::save_build::SaveBuild;
use crate::origin::save_level::SaveLevel;

/// One way a save's origin differs from the loading game's, which a load warns of and loads through: rows naming a
/// key the game no longer has are dropped, and the digest is not proven.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveDifference {
  /// Another version or commit wrote it.
  Build { saved: SaveBuild, current: SaveBuild },
  /// Its game started from another spawn.
  Spawn { saved: String, current: String },
  /// It stood on another level, or the same level built from other files.
  Level { saved: SaveLevel, current: SaveLevel },
  /// A key space's keys changed: those the save names that the game lacks, and how many the game added.
  KeySpace {
    name: String,
    missing: Vec<String>,
    added: usize,
  },
}

impl SaveDifference {
  /// How many missing keys a line names before it counts the rest.
  const LISTED_KEYS: usize = 5;
}

impl Display for SaveDifference {
  /// Formats one line of a load's warning.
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
