use xrf_game_archive::Archived;

/// Part of a save's body, by its field's name, with the version of its meaning.
///
/// The version rises only when a field keeps its name but changes its meaning, which a migration then converts. Added,
/// removed and renamed fields need no new version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SavePart {
  pub name: String,
  pub version: u32,
}
