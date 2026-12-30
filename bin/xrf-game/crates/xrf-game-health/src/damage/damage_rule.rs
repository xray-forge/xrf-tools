use serde::Serialize;
use xrf_game_attributes::AttributeId;
use xrf_game_contract::DamageTypeId;

use crate::definition::armor_rule::ArmorRule;
use crate::definition::damage_type_values::DamageTypeValues;

/// Damage type as health takes its hits: what weakens one, and what it does.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DamageRule {
  /// Id of the type, which is its place in the table.
  #[serde(skip)]
  pub id: DamageTypeId,
  /// Name of the type, by which immunities and armour give their values.
  pub name: String,
  /// Name of the type it derives from, whose values stand for those it is not given.
  pub derives_from: Option<String>,
  /// Rule by which armour answers it.
  pub armor: ArmorRule,
  /// Share of its protection that armour with the rule `flat` takes from the power.
  pub armor_share: f32,
  /// Whether its power takes health.
  pub takes_health: bool,
  /// Whether its power takes stamina.
  pub takes_stamina: bool,
  /// Attribute that its power adds to.
  #[serde(skip)]
  pub fills: Option<AttributeId>,
  /// Whether the bone hit scales the health it takes.
  pub is_bone_scaled: bool,
  /// Whether it opens a wound, unless the hide stops it.
  pub opens_wound: bool,
  /// Attributes whose modifiers change a creature's immunity to it: its own, then that of the type it derives from.
  #[serde(skip)]
  pub immunities: Vec<AttributeId>,
  /// Attributes whose modifiers take power off it, before the immunity: its own, then that of the type it derives
  /// from.
  #[serde(skip)]
  pub protections: Vec<AttributeId>,
}

impl DamageRule {
  /// Returns the number for the type among `values`: its own, else that of the type it derives from.
  pub(crate) fn find_value(&self, values: &DamageTypeValues) -> Option<f32> {
    self.find_by(|name| values.get(name).copied())
  }

  /// Returns what `find` has for the name of the type, else for the name of the type it derives from.
  pub(crate) fn find_by<T>(&self, find: impl Fn(&str) -> Option<T>) -> Option<T> {
    find(&self.name).or_else(|| find(self.derives_from.as_deref()?))
  }
}
