use xrf_game_contract::CreatureType;
use xrf_game_inventory::InventoryMut;
use xrf_game_objects::ObjectId;
use xrf_game_simulation::{SimulationCharacters, SimulationCreature};

use crate::spawn::game_supplies::GameSupplies;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns the type of creature `id`, or `None` for any other object. Most objects have no creature row, so it is
  /// asked for before the section's type.
  pub(crate) fn find_creature_type(&self, id: ObjectId) -> Option<CreatureType> {
    self.world.objects.get_creatures().get(id)?;
    self.static_data.creature_types.find(&self.world.objects, id)
  }

  /// Completes the created object `id` as a creature of the section `creature` was read from, as for every creature
  /// made in play.
  ///
  /// [`SimulationCreature::make`] sets its visual and picks a stalker's character from the game seed.
  /// [`GameSupplies`] then gives it a PDA and its supplies, as `CALifeSimulatorBase::spawn_item` calls
  /// `spawn_supplies`; they come online with it. Returns an issue for each character or supply that could not be made.
  pub(crate) fn make_creature(&mut self, id: ObjectId, creature: &SimulationCreature) -> Vec<String> {
    let Self {
      world,
      static_data,
      caches,
      hooks,
      progress,
      ..
    } = self;
    let seed: u64 = world.random.get_seed();
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &static_data.characters,
      hooks: &hooks.characters,
      creature_types: &static_data.creature_types,
      engine: static_data.engine,
      seed,
    };
    let mut issues: Vec<String> = creature
      .make(&mut world.objects, id, &picker)
      .err()
      .into_iter()
      .collect();
    let mut supplies: GameSupplies<'_> = GameSupplies {
      characters: &static_data.characters,
      custom_data: caches.custom_data_mut(),
      graph: &static_data.graph,
      seed,
    };
    let (_, supply_issues): (usize, Vec<String>) = supplies.give_one(
      &mut world.objects,
      InventoryMut {
        config: &static_data.inventory,
        items: &static_data.items,
        stores: &mut world.stores.inventory,
        tick: progress.time.get_tick(),
      },
      id,
    );

    issues.extend(supply_issues);
    issues
  }
}
