use std::fmt::{self, Display, Formatter};

use crate::origin::save_build::SaveBuild;
use crate::origin::save_level::SaveLevel;

/// Difference between a save's origin and the loading game's.
///
/// A load warns about it and continues: entries naming a missing key are dropped, what changed is reconciled, and the
/// digest is not checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveDifference {
  /// Different version or commit.
  Build { saved: SaveBuild, current: SaveBuild },
  /// Different spawn that the game started from, or the same one built again, each with its GUID.
  Spawn { saved: String, current: String },
  /// Different level, or the same level built from other files.
  Level { saved: SaveLevel, current: SaveLevel },
  /// Changed key space: the save's keys that the game lacks, those whose entry says something else, and the number of
  /// keys the game added.
  KeySpace {
    name: String,
    missing: Vec<String>,
    changed: Vec<String>,
    added: usize,
  },
}

impl SaveDifference {
  /// Most keys of a sort a line names before it only counts the rest.
  const LISTED_KEYS: usize = 5;

  /// Describes `keys` that are `state`, naming the first: `2 gone (radiation, psy)`.
  fn describe_keys(keys: &[String], state: &str) -> String {
    let listed: Vec<&str> = keys.iter().take(Self::LISTED_KEYS).map(String::as_str).collect();
    let rest: String = match keys.len().saturating_sub(Self::LISTED_KEYS) {
      0 => String::new(),
      rest => format!(" and {rest} more"),
    };

    format!("{} {state} ({}{rest})", keys.len(), listed.join(", "))
  }
}

impl Display for SaveDifference {
  /// Writes one line of a load's warning.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Build { saved, current } => write!(formatter, "Saved by build {saved}, loaded by {current}"),
      Self::Spawn { saved, current } => write!(formatter, "Saved from spawn {saved}, loaded on {current}"),
      Self::Level { saved, current } => write!(formatter, "Saved on level {saved}, now {current}"),
      Self::KeySpace {
        name,
        missing,
        changed,
        added,
      } => {
        let mut parts: Vec<String> = Vec::new();

        if !missing.is_empty() {
          parts.push(format!(
            "{}, what named them dropped",
            Self::describe_keys(missing, "gone")
          ));
        }

        if !changed.is_empty() {
          parts.push(Self::describe_keys(changed, "changed"));
        }

        if *added > 0 {
          parts.push(format!("{added} added"));
        }

        write!(formatter, "The game's {name} changed: {}", parts.join("; "))
      }
    }
  }
}
