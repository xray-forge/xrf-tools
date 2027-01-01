use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::place::item_entry::ItemEntry;
use crate::place::item_place::ItemPlace;

/// Read access to every owner's inventory, as the queries of X-Ray's `CInventory`: item places, the item in hand, and
/// carried and allowed weight. [`InventoryMut`](crate::InventoryMut) changes the rows by the same rules.
#[derive(Clone, Copy, Debug)]
pub struct Inventory<'a> {
  pub config: &'a InventoryConfig,
  pub items: &'a ItemDefinitions,
  pub stores: &'a InventoryStores,
}

impl<'a> Inventory<'a> {
  /// Returns the inventory of `owner` by its entity, or `None` for an object that keeps none.
  pub fn find_inventory(self, registry: &ObjectRegistry, owner: ObjectId) -> Option<&'a CreatureInventoryDefinition> {
    self.config.creatures.find(registry, owner)
  }

  /// Returns the inventory of `owner`, which must have one.
  ///
  /// # Errors
  ///
  /// Refuses an object that keeps none.
  pub(crate) fn require_inventory(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
  ) -> Result<&'a CreatureInventoryDefinition, InventoryError> {
    self.find_inventory(registry, owner).ok_or(InventoryError::NoOwner)
  }

  /// Returns the definition for the entity of `item`, or `None` for an object that is no item.
  pub fn find_definition(self, registry: &ObjectRegistry, item: ObjectId) -> Option<&'a ItemDefinition> {
    self.items.get(registry.get_entity(item)?)
  }

  /// Returns the definition for the entity of `item`, which must be an item.
  ///
  /// # Errors
  ///
  /// Refuses an object that is gone or no item.
  pub(crate) fn require_definition(
    self,
    registry: &ObjectRegistry,
    item: ObjectId,
  ) -> Result<&'a ItemDefinition, InventoryError> {
    let entity: &EntityName = registry.get_entity(item).ok_or(InventoryError::NoObject)?;

    self.items.get(entity).ok_or(InventoryError::NoItem)
  }

  /// Returns the items `holder` holds itself, placed or not, in the registry's order: a bag, and not what is in it. A
  /// search of the holder shows and takes these. Objects that are no item are left out.
  pub fn iter_held(self, registry: &ObjectRegistry, holder: ObjectId) -> impl Iterator<Item = ObjectId> {
    registry
      .get_children(holder)
      .iter()
      .copied()
      .filter(move |child| self.find_definition(registry, *child).is_some())
  }

  /// Returns what is fitted in `item`: the items in its slots, then those in the slots of each. What lies loose in one
  /// of them is not fitted.
  pub fn list_fitted(self, registry: &ObjectRegistry, item: ObjectId) -> Vec<ObjectId> {
    let list_slotted = |holder: ObjectId| {
      registry
        .get_children(holder)
        .iter()
        .copied()
        .filter(move |child| matches!(self.get_place(*child), Some(ItemPlace::Slot(_))))
    };
    let mut fitted: Vec<ObjectId> = list_slotted(item).collect();
    let mut next: usize = 0;

    // The list grows by what is fitted in each item on it.
    while let Some(holder) = fitted.get(next).copied() {
      fitted.extend(list_slotted(holder));
      next += 1;
    }

    fitted
  }

  /// Returns the items `owner` has ready to use: those in the slots, in the order of the slots, then those in the pack,
  /// each place in the order it was filled. What a ready item has in a slot of its own that `is_quick_access` is ready
  /// too. What else is in a bag is not, as the bag must be opened first.
  pub fn list_ready(self, registry: &ObjectRegistry, owner: ObjectId) -> Vec<(ObjectId, ItemPlace)> {
    let mut items: Vec<(ObjectId, ItemEntry)> = registry
      .get_children(owner)
      .iter()
      .filter_map(|child| Some((*child, *self.stores.places.get(*child)?)))
      .collect();
    let mut next: usize = 0;

    // The list grows by what each item on it has at hand.
    while let Some((holder, _)) = items.get(next).copied() {
      items.extend(registry.get_children(holder).iter().filter_map(|child| {
        let entry: ItemEntry = *self.stores.places.get(*child)?;
        let ItemPlace::Slot(slot) = entry.place else {
          return None;
        };

        self.config.slots.get(slot)?.is_quick_access.then_some((*child, entry))
      }));
      next += 1;
    }

    items.sort_by_key(|(_, entry)| (entry.place, entry.order));

    items.into_iter().map(|(item, entry)| (item, entry.place)).collect()
  }

  /// Returns whether the game's rule keeps `item` with its owner, as a quest item (`CInventoryItem::IsQuestItem`) or
  /// something that carries one.
  ///
  /// Such an item is neither dropped nor put into a box or a body by command. No guard runs, so a window may use this
  /// to decide what to offer.
  pub fn is_kept(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    std::iter::once(item)
      .chain(registry.iter_carried(item))
      .any(|item| self.is_quest_item(registry, item))
  }

  /// Returns whether `item` is a quest item itself.
  pub(crate) fn is_quest_item(self, registry: &ObjectRegistry, item: ObjectId) -> bool {
    self
      .find_definition(registry, item)
      .is_some_and(|definition| definition.is_quest)
  }

  /// Checks that `owner` may take `item` (`CInventory::CanTakeItem`). The entity of the item, and of each that it
  /// carries, must allow the take, and an owner limited by weight must stay within it. What the owner carries already
  /// is its own, and may always be taken.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an object that is no item, an item that its entity forbids taking or that
  /// carries such a one, and one too heavy for an owner limited by weight.
  pub(crate) fn check_take(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
  ) -> Result<(), InventoryError> {
    let inventory: &CreatureInventoryDefinition = self.require_inventory(registry, owner)?;

    self.require_definition(registry, item)?;

    if registry.is_carrying(owner, item) {
      return Ok(());
    }

    let is_fixed: bool = std::iter::once(item)
      .chain(registry.iter_carried(item))
      .filter_map(|item| self.find_definition(registry, item))
      .any(|definition| !definition.can_take);

    if is_fixed {
      return Err(InventoryError::CannotTake);
    }

    let weight: f32 = self.get_weight(registry, owner) + self.get_item_weight(registry, item);

    if inventory.is_weight_limited && Self::is_too_heavy(weight, self.get_max_weight(registry, owner)) {
      return Err(InventoryError::TooHeavy);
    }

    Ok(())
  }
}
