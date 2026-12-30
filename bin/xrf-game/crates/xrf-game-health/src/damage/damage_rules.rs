use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeId;

use crate::damage::damage_rule::DamageRule;
use crate::definition::damage_type_values::DamageTypeValues;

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

  /// Returns the rules that read what `values` give for the type `name`: its own, and those of the types that derive
  /// from it and have no value of their own there.
  pub(crate) fn list_readers<'a>(
    &'a self,
    name: &'a str,
    values: &'a DamageTypeValues,
  ) -> impl Iterator<Item = &'a DamageRule> {
    self.rules.iter().filter(move |rule| {
      rule.name == name || (rule.derives_from.as_deref() == Some(name) && values.get(&rule.name).is_none())
    })
  }

  /// Returns the attributes whose modifiers a hit takes together with those of `attribute`, which is the first: for an
  /// immunity or a protection of a type that derives from another, those of both. `None` for any other attribute.
  pub fn find_joined(&self, attribute: AttributeId) -> Option<&[AttributeId]> {
    self
      .rules
      .iter()
      .flat_map(|rule| [&rule.immunities, &rule.protections])
      .find(|joined| joined.first() == Some(&attribute))
      .map(Vec::as_slice)
  }

  /// Returns the rule of every type, in the order of their ids.
  pub fn iter(&self) -> impl Iterator<Item = &DamageRule> {
    self.rules.iter()
  }
}
