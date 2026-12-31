use xrf_collections::BTreeMap;
use xrf_game_state::GameStateDigests;

/// What the first play of a scenario leaves for the second.
#[derive(Default)]
pub(crate) struct GameScenarioPlayed {
  /// Save of the first tick that can be saved.
  pub(crate) save: Vec<u8>,
  /// Digests at each compared tick.
  pub(crate) digests: BTreeMap<u32, GameStateDigests>,
}
