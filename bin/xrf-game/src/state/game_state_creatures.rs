use xrf_game_inventory::InventoryMut;
use xrf_game_objects::ObjectId;
use xrf_game_simulation::{SimulationCharacters, SimulationCreature};

use crate::session::game_supplies::GameSupplies;
use crate::state::game_state::GameState;

impl GameState {
  /// Makes created object `id` a creature of the section `creature` was read from, as every creature made in play is
  /// made: [`SimulationCreature::make`] dresses it and picks a stalker's or trader's character from the game seed, then
  /// [`GameSupplies`] gives it a PDA and its supplies, as `CALifeSimulatorBase::spawn_item` calls `spawn_supplies` on
  /// what it creates. What it is given follows it online. Answers an issue for each character or supply not made.
  pub(crate) fn make_creature(&mut self, id: ObjectId, creature: &SimulationCreature) -> Vec<String> {
    let Self {
      world,
      static_data,
      hooks,
      progress,
      ..
    } = self;
    let seed: u64 = world.random.get_seed();
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &static_data.characters,
      hooks: &hooks.characters,
      engine: static_data.engine,
      seed,
    };
    let mut issues: Vec<String> = creature
      .make(&mut world.objects, id, &picker)
      .err()
      .into_iter()
      .collect();

    if world.objects.get_traders().get(id).is_some() {
      let supplies: GameSupplies<'_> = GameSupplies {
        characters: &static_data.characters,
        custom_data: &static_data.custom_data,
        graph: &static_data.alife.data.graph,
        seed,
      };
      let (_, supply_issues): (usize, Vec<String>) = supplies.give_one(
        (
          &mut world.objects,
          InventoryMut {
            config: &static_data.inventory,
            items: &static_data.items,
            stores: &mut world.stores.inventory,
            tick: progress.time.get_tick(),
          },
        ),
        id,
      );

      issues.extend(supply_issues);
    }

    issues
  }
}
