use std::collections::BTreeMap;

use xrf_game_config::ConfigReader;

/// Squad behaviour target weights (`misc\squad_behaviours.ltx`), multiplied with target props, such as `resource = 2`,
/// `lair = 0`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SquadBehaviour {
  pub weights: BTreeMap<String, f32>,
}

impl SquadBehaviour {
  /// Reads `section`'s weights; non-numeric ones are issues and skipped.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      weights: section.read_all(&[]),
    }
  }
}
