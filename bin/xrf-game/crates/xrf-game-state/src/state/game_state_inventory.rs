use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_inventory::{Inventory, InventoryCommand, InventoryMut, InventoryRefusal, InventorySceneMut, ItemUseAsk};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_vitals::{StaminaLoad, WornPowerLoss};
use xrf_game_world::GameWorld;

use crate::state::game_inventory_world::GameInventoryWorld;
use crate::state::game_loadout_command::GameLoadoutCommand;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Returns a view of every owner's inventory.
  pub fn get_inventory(&self) -> Inventory<'_> {
    Inventory {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &self.world.stores.inventory,
    }
  }

  /// Applies the inventory `command` of `owner` at the current tick, with bodies' cameras as eyes, the level's solid
  /// faces as the ground and the game's inventory hooks as guards.
  ///
  /// A use is checked now, so a refusal is reported at once, and a quick slot is resolved to its item. It then joins
  /// the owner's requests, and the next tick checks it again and makes it, with or without a controller.
  ///
  /// A projectile, such as a grenade about to explode, is not taken.
  pub(crate) fn apply_inventory(&mut self, owner: ObjectId, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    if let InventoryCommand::Take { item } = command
      && ObjectId::of_raw(item).is_some_and(|item| self.world.stores.projectiles.contains(item))
    {
      return Err(InventoryRefusal::CannotTake);
    }

    let GameWorld { objects, stores, .. } = &mut self.world;
    let GameStores {
      character_bodies,
      inventory,
      ..
    } = stores;
    let world: GameInventoryWorld<'_> = GameInventoryWorld {
      bodies: character_bodies,
      level: &self.level,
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

  /// Creates a new item of `entity` held by `owner`, a raw id, as [`InventoryMut::give`] does.
  ///
  /// # Errors
  ///
  /// Returns an error for an id without an object and for what `give` refuses.
  pub(crate) fn give(&mut self, owner: u64, entity: &EntityName) -> Result<(), InventoryRefusal> {
    let owner: ObjectId = ObjectId::of_raw(owner).ok_or(InventoryRefusal::NoItem)?;
    let GameWorld { objects, stores, .. } = &mut self.world;

    InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &mut stores.inventory,
      tick: self.progress.time.get_tick(),
    }
    .give(objects, owner, entity)
    .map(|_| ())
  }

  /// Gives a creature a loadout, as [`InventoryMut::give_loadout`] does.
  ///
  /// # Errors
  ///
  /// Returns an error for an id without an object and for what `give_loadout` refuses.
  pub(crate) fn give_loadout(&mut self, command: &GameLoadoutCommand) -> Result<(), InventoryRefusal> {
    let owner: ObjectId = ObjectId::of_raw(command.owner).ok_or(InventoryRefusal::NoOwner)?;
    let tick: u64 = self.progress.time.get_tick();
    let GameWorld {
      objects,
      stores,
      random,
      ..
    } = &mut self.world;

    InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &mut stores.inventory,
      tick,
    }
    .give_loadout(objects, owner, &command.loadout, command.is_replacing, random)
    .map(drop)
  }

  /// Returns the load of `owner` as stamina weighs it, with its attribute modifiers: the carry limits every read
  /// reports.
  pub fn get_load(&self, owner: ObjectId) -> StaminaLoad {
    self.read_attributes(owner, |values| {
      Self::find_load(self.get_inventory(), &self.world.objects, owner, &values)
    })
  }

  /// Returns the load of `owner` in `inventory`, which stamina weighs before the owner moves.
  ///
  /// What modifies the carry weight raises both limits, as `CActor::get_additional_weight` and
  /// `CActorCondition::BoostMaxWeight` raise the inventory's limit and the walk limit.
  pub(crate) fn find_load(
    inventory: Inventory<'_>,
    objects: &ObjectRegistry,
    owner: ObjectId,
    values: &AttributeValues<'_>,
  ) -> StaminaLoad {
    let losses = inventory
      .list_worn(objects, owner)
      .into_iter()
      .filter_map(|worn| inventory.find_definition(objects, worn.item)?.gear.power_loss);
    let max_weight: f32 = inventory
      .find_inventory(objects, owner)
      .map_or(0.0, |inventory| inventory.max_weight);

    StaminaLoad {
      carried: inventory.get_weight(objects, owner),
      max_carry: values.get_current(AttributeId::CARRY_WEIGHT, max_weight),
      extra: values.get_current(AttributeId::CARRY_WEIGHT, 0.0),
      worn: WornPowerLoss::of(losses),
    }
  }
}
