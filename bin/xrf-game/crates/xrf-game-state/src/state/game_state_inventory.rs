use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_inventory::{
  Inventory, InventoryCommand, InventoryConfig, InventoryMut, InventoryRefusal, InventorySceneMut, ItemUseAsk,
};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::{StaminaLoad, WornPowerLoss};
use xrf_game_world::GameWorld;

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// A read of every owner's inventory as it stands.
  pub fn get_inventory(&self) -> Inventory<'_> {
    Inventory {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &self.world.stores.inventory,
    }
  }

  /// Applies `owner`'s inventory `command` at the current tick, owners' eyes their bodies' cameras, the ground the
  /// level's AI map and the guards the game's inventory hooks. A use the inventory finds usable now, a quick slot's
  /// resolved to its item, so a refusal is told at once, joins its owner's requests for the next tick to check again
  /// and make, whether or not a controller drives the owner.
  pub(crate) fn apply_inventory(&mut self, owner: ObjectId, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    let GameWorld { objects, stores, .. } = &mut self.world;
    let GameStores {
      character_bodies,
      inventory,
      ..
    } = stores;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      bodies: character_bodies,
      grid: self.level.navigation_grid.as_ref(),
    };
    let asked: Option<ItemUseAsk> = InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: inventory,
      tick: self.progress.time.get_tick(),
    }
    .apply(
      owner,
      command,
      InventorySceneMut {
        registry: objects,
        world: &world,
        hooks: &self.hooks.inventory,
      },
    )?;

    if let Some(ItemUseAsk { owner, item }) = asked {
      let tick: u64 = self.progress.time.get_tick();

      self
        .world
        .stores
        .requests
        .get_mut_or_default(owner, tick)
        .items
        .push(item);
    }

    Ok(())
  }

  /// Makes a new item of `section` in `owner`'s hands, by raw id, as [`InventoryMut::give`] does.
  ///
  /// # Errors
  ///
  /// Refuses an id naming no object and what `give` refuses.
  pub(crate) fn give(&mut self, owner: u64, section: &str) -> Result<(), InventoryRefusal> {
    let owner: ObjectId = ObjectId::of_raw(owner).ok_or(InventoryRefusal::NoItem)?;
    let GameWorld { objects, stores, .. } = &mut self.world;

    InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &mut stores.inventory,
      tick: self.progress.time.get_tick(),
    }
    .give(objects, owner, section)
    .map(|_| ())
  }

  /// Returns what `owner` carries and wears as stamina weighs it, its attribute modifiers as they stand: the carry
  /// limits every read reports.
  pub fn get_load(&self, owner: ObjectId) -> StaminaLoad {
    let values: AttributeValues<'_> =
      AttributeValues::new(&self.static_data.attributes, self.world.stores.attributes.get(owner));

    Self::find_load(self.get_inventory(), &self.world.objects, owner, values)
  }

  /// Returns what `owner` carries and wears by `inventory`, which stamina weighs before the owner moves, its carry
  /// weight boost raising both limits as `CActorCondition::BoostMaxWeight` raises the inventory's and the walk weight.
  pub(crate) fn find_load(
    inventory: Inventory<'_>,
    objects: &ObjectRegistry,
    owner: ObjectId,
    values: AttributeValues<'_>,
  ) -> StaminaLoad {
    let worn = |slot: u8| -> Option<f32> { inventory.find_worn(objects, owner, slot)?.power_loss };
    let boost: f32 = values.get_current(AttributeId::CARRY_WEIGHT, 0.0);

    StaminaLoad {
      carried: inventory.get_weight(objects, owner),
      max_carry: inventory.get_max_weight(objects, owner) + boost,
      extra: inventory.get_extra_weight(objects, owner) + boost,
      worn: WornPowerLoss {
        outfit: worn(InventoryConfig::OUTFIT_SLOT),
        helmet: worn(InventoryConfig::HELMET_SLOT),
        backpack: worn(InventoryConfig::BACKPACK_SLOT),
      },
    }
  }
}
