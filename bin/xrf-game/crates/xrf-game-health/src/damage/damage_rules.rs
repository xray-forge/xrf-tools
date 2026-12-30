use serde::Serialize;
use xrf_game_contract::DamageTypeId;

use crate::damage::damage_rule::DamageRule;

/// Rules of every damage type that a game declares, in the order of their ids.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct DamageRules {
  rules: Vec<DamageRule>,
}

impl DamageRules {
  /// Creates the table of `rules`, in the order of their ids.
  pub fn new(rules: impl IntoIterator<Item = DamageRule>) -> Self {
    Self {
      rules: rules.into_iter().collect(),
    }
  }

  /// Returns the rule of the type `id`, or `None` for the id of another game.
  pub fn get(&self, id: DamageTypeId) -> Option<&DamageRule> {
    self.rules.get(id.get_index())
  }

  /// Returns the rule of the type `name`, or `None` for a name that no definition declares.
  pub fn find(&self, name: &str) -> Option<&DamageRule> {
    self.rules.iter().find(|rule| rule.name == name)
  }

  /// Returns the rule of every type, in the order of their ids.
  pub fn iter(&self) -> impl Iterator<Item = &DamageRule> {
    self.rules.iter()
  }
}
