use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_contract::CreatureIntent;
use xrf_game_inventory::{
  Inventory, InventoryCommand, InventoryConfig, InventoryMut, InventoryRefusal, InventorySceneMut, ItemUseAsk,
};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::{StaminaLoad, WornPowerLoss};
use xrf_game_world::{GameWorld, Online, Store};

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

  /// Applies `owner`'s inventory `command` at the current tick, owners' eyes their movers' cameras, the ground the level's
  /// AI map and the guards the game's inventory hooks. A use the inventory finds usable now, a quick slot's resolved
  /// to its item, so a refusal is told at once, is queued on its owner's intent for the next tick to make
  /// (`queue_use`).
  pub(crate) fn apply_inventory(&mut self, owner: ObjectId, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    let GameWorld { objects, stores, .. } = &mut self.world;
    let GameStores { movers, inventory, .. } = stores;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      movers,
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
      self.queue_use((owner, item));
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
    .give(objects, (owner, section))
    .map(|_| ())
  }

  /// Queues `owner`'s use of `item` on its intent, which the tick checks again and makes; a creature no controller drives
  /// yet gets an intent, as the attack controller gives its attackers one, so any creature may use an item.
  fn queue_use(&mut self, (owner, item): (ObjectId, ObjectId)) {
    let tick: u64 = self.progress.time.get_tick();
    let intents: &mut Store<CreatureIntent, Online> = &mut self.world.stores.intents;

    if !intents.contains(owner) {
      intents.insert(owner, CreatureIntent::default(), tick);
    }

    if let Some(mut intent) = intents.get_mut(owner, tick) {
      intent.uses.push(item);
    }
  }

  /// Returns what `owner` carries and wears as stamina weighs it, its attribute modifiers as they stand: the carry limits
  /// every read reports.
  pub fn get_load(&self, owner: ObjectId) -> StaminaLoad {
    let values: AttributeValues<'_> =
      AttributeValues::new(&self.static_data.attributes, self.world.stores.attributes.get(owner));

    Self::find_load((self.get_inventory(), &self.world.objects), (owner, values))
  }

  /// Returns what `owner` carries and wears by `inventory`, which stamina weighs before the owner moves, its carry
  /// weight boost raising both limits as `CActorCondition::BoostMaxWeight` raises the inventory's and the walk weight.
  pub(crate) fn find_load(
    (inventory, objects): (Inventory<'_>, &ObjectRegistry),
    (owner, values): (ObjectId, AttributeValues<'_>),
  ) -> StaminaLoad {
    let worn = |slot: u8| -> Option<f32> { inventory.find_worn(objects, (owner, slot))?.power_loss };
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
