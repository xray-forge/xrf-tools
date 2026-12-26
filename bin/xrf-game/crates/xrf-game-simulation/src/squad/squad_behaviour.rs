use xrf_collections::BTreeMap;
use xrf_game_config::ConfigReader;

/// Weights of a squad behaviour, multiplied with the props of a target, such as `resource = 2` and `lair = 0`
/// (`squad_behaviours.ltx` under `misc` or `managers\simulation`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SquadBehaviour {
  pub weights: BTreeMap<String, f32>,
}

impl SquadBehaviour {
  /// Reads the weights of `section`. One that is not a number is an issue and is skipped.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      weights: section.read_all(&[]),
    }
  }
}
