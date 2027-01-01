use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_game_contract::CreatureType;
use xrf_game_death::{DeathLoot, DeathLootPlan, DeathLootScene, LootCountsDefinitions, LootMake};
use xrf_game_inventory::InventoryMut;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectItem, ObjectRecord, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::state::game_state::GameState;

impl GameState {
  const DEATH_LOOT_DOMAIN: u64 = RandomAddress::domain("death.loot");

  /// Handles each stalker killed this tick, as xrf-engine's managers handle `STALKER_DEATH`: leaves its loot
  /// ([`Self::leave_body_loot`]), then registers its corpse ([`Self::register_corpse`]). The player and other creatures
  /// are skipped, and so is a stalker that a script already brought back to life.
  pub(crate) fn step_deaths(&mut self, time: &LoopTime) {
    let bodies: Vec<ObjectId> = self
      .channels
      .deaths
      .get()
      .iter()
      .map(|death| death.creature)
      .filter(|body| {
        *body != self.world.player
          && !self.world.objects.is_alive(*body)
          && self.static_data.creature_types.find(&self.world.objects, *body) == Some(CreatureType::Stalker)
      })
      .collect();

    for body in bodies {
      self.leave_body_loot(body, time.tick);
      self.register_corpse(body, time);
    }
  }

  /// Gives the dead stalker `body` its loot, as xrf-engine's `DropManager` does: the rules plan it, the `death.loot`
  /// hook may change it, and the inventory applies it. Draws are keyed by the game seed, the body and `tick`.
  pub(crate) fn leave_body_loot(&mut self, body: ObjectId, tick: u64) {
    let plan: DeathLootPlan = self.plan_death_loot(body, tick);
    let plan: DeathLootPlan = (self.hooks.death.loot.get())(&self.world.objects, body, plan);

    self.apply_death_loot(body, &plan, tick);
  }

  /// Plans the loot of `body` from its community, level and custom data, by the counts that the game's difficulty
  /// names.
  fn plan_death_loot(&mut self, body: ObjectId, tick: u64) -> DeathLootPlan {
    let objects: &ObjectRegistry = &self.world.objects;
    let Some(record) = objects.get_records().get(body) else {
      return DeathLootPlan::default();
    };
    let community: Option<&str> = objects
      .get_traders()
      .get(body)
      .and_then(|trader| trader.character.as_deref())
      .and_then(|character| self.static_data.characters.find_character(character))
      .and_then(|character| character.get_community());
    let level: &str = self
      .static_data
      .graph
      .get_level_name(objects.get_level(body))
      .unwrap_or("");
    let custom_data: Option<Arc<ConfigFile>> = self.caches.get_custom_data(record);
    let mut random: RandomStream = self.world.random.next(Self::DEATH_LOOT_DOMAIN, body, tick);

    DeathLoot::plan(
      &DeathLootScene {
        objects,
        config: &self.static_data.death_loot,
        loot_counts: &self.static_data.loot_counts,
        counts_name: self
          .difficulty
          .death_loot
          .as_ref()
          .map_or(LootCountsDefinitions::DEFAULT, |counts| counts.get_name()),
        item_types: self.static_data.items.get_types(),
        body,
        community,
        level,
        custom_data: custom_data.as_deref(),
      },
      &mut random,
    )
  }

  /// Applies `plan` to the inventory of `body`: releases and wears only items it still carries, and creates items and
  /// ammo boxes. What does not apply is logged at debug level.
  fn apply_death_loot(&mut self, body: ObjectId, plan: &DeathLootPlan, tick: u64) {
    if plan.is_empty() {
      return;
    }

    let objects: &mut ObjectRegistry = &mut self.world.objects;
    let name: String = objects
      .get_records()
      .get(body)
      .map_or_else(String::new, |record: &ObjectRecord| record.name.clone());
    let mut inventory: InventoryMut<'_> = self
      .static_data
      .get_inventory_mut(&mut self.world.stores.inventory, tick);
    let mut made: usize = 0;

    for item in &plan.released {
      if objects.is_carrying(body, *item) {
        inventory.release_item(objects, *item);
      }
    }

    for wear in &plan.worn {
      if objects.is_carrying(body, wear.item) {
        objects.set_item(
          wear.item,
          ObjectItem {
            condition: wear.condition,
          },
        );
      }
    }

    for make in &plan.made {
      let given: Result<usize, String> = match make {
        LootMake::Items { entity, count } => (0..*count)
          .map(|_| inventory.give(objects, body, entity).map(|_| 1))
          .sum::<Result<usize, _>>()
          .map_err(|error| format!("{count} '{entity}': {error}")),
        LootMake::Rounds { entity, rounds } => inventory
          .give_rounds(objects, body, entity, *rounds)
          .map(|boxes| boxes.len())
          .map_err(|error| format!("{rounds} rounds of '{entity}': {error}")),
      };

      match given {
        Ok(count) => made += count,
        Err(error) => log::debug!("Death loot of '{name}' makes no {error}"),
      }
    }

    log::debug!(
      "Death loot of '{name}': {} items released, {} worn, {made} made",
      plan.released.len(),
      plan.worn.len()
    );
  }
}
