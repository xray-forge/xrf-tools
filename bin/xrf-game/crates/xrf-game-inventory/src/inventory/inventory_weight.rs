use xrf_game_attributes::{AttributeId, AttributeSource};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::item::item_definition::ItemDefinition;

impl Inventory<'_> {
  /// Returns the weight of all that `holder` carries, in kilograms (`CInventory::CalcTotalWeight`), what is in its bags
  /// included. An ammo box counts by its rounds left.
  pub fn get_weight(self, registry: &ObjectRegistry, holder: ObjectId) -> f32 {
    registry
      .iter_carried(holder)
      .map(|item| self.get_own_weight(registry, item))
      .fold(0.0, |total, weight| total + weight)
  }

  /// Returns the weight of `item` with all it carries, in kilograms.
  pub fn get_item_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
    self.get_own_weight(registry, item) + self.get_weight(registry, item)
  }

  /// Returns the weight of `item` alone in kilograms (`CInventoryItem::Weight`, `CWeaponAmmo::Weight`), or 0 for an
  /// object that is no item.
  fn get_own_weight(self, registry: &ObjectRegistry, item: ObjectId) -> f32 {
    let Some(definition): Option<&ItemDefinition> = self.find_definition(registry, item) else {
      return 0.0;
    };

    match definition.box_size {
      Some(0) => 0.0,
      Some(size) => {
        let rounds: u16 = registry.get_ammo().get(item).map_or(size, |ammo| ammo.rounds);

        definition.weight * f32::from(rounds) / f32::from(size)
      }
      None => definition.weight,
    }
  }

  /// Returns the weight `owner` may carry, in kilograms (`MaxCarryWeight`): that of its inventory, with what it wears
  /// and without the effects on it. It is 0 for an owner without an inventory.
  pub fn get_max_weight(self, registry: &ObjectRegistry, owner: ObjectId) -> f32 {
    self.find_inventory(registry, owner).map_or(0.0, |inventory| {
      self
        .sum_modifiers(registry, owner, AttributeId::CARRY_WEIGHT)
        .apply(inventory.max_weight)
    })
  }

  /// Returns whether `weight` passes `limit`, both in kilograms. A gram over it does not, as a sum of many weights is
  /// that inexact: twenty items of 0.1 kg fit 2 kg.
  pub(crate) fn is_too_heavy(weight: f32, limit: f32) -> bool {
    weight > limit + 0.001
  }
}
