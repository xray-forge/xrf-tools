use xrf_game_health::{ArmorBullets, DamageRule, DamageRules, WornArmor};
use xrf_game_inventory::Inventory;
use xrf_game_objects::{EntityName, ObjectId};

/// Armour that an inspected creature wears.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectArmor {
  pub(crate) item: ObjectId,
  pub(crate) entity: EntityName,
  pub(crate) condition: f32,
  /// Name of the slot it is worn in.
  pub(crate) slot: String,
  pub(crate) bullets: ArmorBullets,
  /// Power taken off a hit of each damage type at full condition, by the type's name, for those it takes any off.
  pub(crate) protection: Vec<(String, f32)>,
  /// Condition lost to a hit of each damage type at power 1, by the type's name, for those that wear it.
  pub(crate) wear: Vec<(String, f32)>,
}

impl GameInspectArmor {
  /// Copies `armor`, with its slot from `inventory` and what it does against the type of each of `rules`; `None` for an
  /// item without a place.
  pub(crate) fn of(armor: &WornArmor<'_>, inventory: Inventory<'_>, rules: &DamageRules) -> Option<Self> {
    let list_values = |get: &dyn Fn(&DamageRule) -> f32| -> Vec<(String, f32)> {
      rules
        .iter()
        .map(|rule| (rule.name.clone(), get(rule)))
        .filter(|(_, value)| *value != 0.0)
        .collect()
    };

    Some(Self {
      item: armor.item,
      entity: armor.entity.clone(),
      condition: armor.condition,
      slot: String::from(inventory.get_place_name(armor.item)?),
      bullets: armor.definition.bullets.clone(),
      protection: list_values(&|rule| armor.definition.get_protection(rule)),
      wear: list_values(&|rule| armor.definition.get_wear(rule)),
    })
  }
}
