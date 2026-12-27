use xrf_game_serialization::StateSerialize;

/// Saved part of the level: its place on the game graph and the number of levels entered before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct GameSavedLevel {
  pub graph_level: Option<u8>,
  pub(crate) entered: u32,
}
