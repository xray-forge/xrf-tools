use xrf_game_archive::Archived;

/// One part of a save's body, by the name its field carries, and the version of its meaning: raised only when a field
/// keeps its name but changes what it means, which a migration then converts. Added, removed and renamed fields need no
/// version, as reading tolerates them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SavePart {
  pub name: String,
  pub version: u32,
}
