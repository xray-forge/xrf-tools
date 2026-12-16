use xrf_game_archive::Archived;

/// What a save keeps of the level: its place on the game graph and how many levels the game entered before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct GameSavedLevel {
  pub graph_level: Option<u8>,
  pub(crate) entered: u32,
}
