use std::path::PathBuf;

/// Entries of one archive volume the engine registers outside the gamedata directory, so no lookup reaches them: the
/// tools search what `$game_data$` aliases reach, as the game does.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayOutsideEntries {
  /// The volume file holding them.
  pub volume: PathBuf,
  /// How many files of the volume register outside, copies a later volume replaced included.
  pub count: usize,
  /// The first component of each one's engine path relative to `$fs_root$`, deduplicated and sorted: `levels` or `bin`,
  /// enough for a person to tell where the volume puts them.
  pub directories: Vec<String>,
}
