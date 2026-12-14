use xrf_game_config::ConfigFile;
use xrf_game_death::{DeathLoot, DeathLootPlan, DeathLootScene, LootMake};
use xrf_game_graph::GameGraphLevel;
use xrf_game_inventory::InventoryMut;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectItem, ObjectRecord, ObjectRegistry};
use xrf_game_weapons::{WeaponDifficulty, WeaponHolder};
use xrf_random::{RandomAddress, RandomStream};
use xrf_spawn::ClsId;

use crate::state::game_state::GameState;

impl GameState {
  const DEATH_LOOT_DOMAIN: u64 = RandomAddress::domain("death.loot");

  /// Custom data section keeping a dead stalker's inventory as it was (`keep_items`).
  const KEEPS_INVENTORY_SECTION: &'static str = "keep_items";

  /// Custom data section dropping nothing beside a dead stalker (`dont_spawn_loot`).
  const DROPS_NOTHING_SECTION: &'static str = "dont_spawn_loot";

  /// Steps what each stalker the tick killed leaves, as xrf-engine's managers take `STALKER_DEATH` in turn: its loot
  /// ([`Self::leave_body_loot`]), then its body registered as a corpse and the farthest over the cap released
  /// ([`Self::register_corpse`]). The player and other creatures are left as they died.
  pub(crate) fn step_deaths(&mut self, time: &LoopTime) {
    let bodies: Vec<ObjectId> = self
      .channels
      .deaths
      .get()
      .iter()
      .map(|death| death.creature)
      .filter(|body| {
        *body != self.world.player
          && self
            .world
            .objects
            .get_records()
            .get(*body)
            .is_some_and(|record| record.class == ClsId::AiStlS)
      })
      .collect();

    for body in bodies {
      self.leave_body_loot(body, time.tick);
      self.register_corpse(body, time);
    }
  }

  /// Leaves dead stalker `body` its loot, as xrf-engine's `DropManager` does on a stalker's death: the rules plan it,
  /// the `death.loot` hook may change it, and the body's inventory takes it. Draws come from the game seed at the body
  /// and `tick`.
  pub(crate) fn leave_body_loot(&mut self, body: ObjectId, tick: u64) {
    let plan: DeathLootPlan = self.plan_death_loot(body, tick);
    let plan: DeathLootPlan = (self.hooks.death.loot.get())(&self.world.objects, body, plan);

    self.apply_death_loot(body, &plan, tick);
  }

  /// Plans `body`'s loot from its community, level and custom data, at the player's difficulty.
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
    let level: &str = objects
      .get_level(body)
      .and_then(|level| {
        self
          .static_data
          .alife
          .data
          .graph
          .get_levels()
          .iter()
          .find(|known: &&GameGraphLevel| known.id == level)
      })
      .map_or("", |level| level.name.as_str());
    // todo: read the game-wide difficulty once the game owns one; the player's firearm holder stands in for it.
    let difficulty: WeaponDifficulty = self
      .world
      .stores
      .weapons
      .holders
      .get(self.world.player)
      .map_or_else(WeaponDifficulty::default, |holder: &WeaponHolder| holder.difficulty);
    let custom_data: Option<ConfigFile> = self.static_data.custom_data.read(record);
    let mut random: RandomStream = self.world.random.next(Self::DEATH_LOOT_DOMAIN, body, tick);

    DeathLoot::plan(
      &DeathLootScene {
        objects,
        config: &self.static_data.death_loot,
        body,
        community,
        level,
        difficulty: difficulty as usize,
        keeps_inventory: custom_data
          .as_ref()
          .is_some_and(|file| file.has_section(Self::KEEPS_INVENTORY_SECTION)),
        drops_nothing: custom_data
          .as_ref()
          .is_some_and(|file| file.has_section(Self::DROPS_NOTHING_SECTION)),
      },
      &mut random,
    )
  }

  /// Applies `plan` to `body`'s inventory: releases and wears only what the body still holds, and makes the items, ammo
  /// boxed by its section; whatever does not apply is said at debug level.
  fn apply_death_loot(&mut self, body: ObjectId, plan: &DeathLootPlan, tick: u64) {
    if plan.is_empty() {
      return;
    }

    let objects: &mut ObjectRegistry = &mut self.world.objects;
    let name: String = objects
      .get_records()
      .get(body)
      .map_or_else(String::new, |record: &ObjectRecord| record.name.clone());
    let mut inventory: InventoryMut<'_> = InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: &mut self.world.stores.inventory,
      tick,
    };
    let mut made: usize = 0;

    for item in &plan.released {
      if objects.get_parent(*item) == Some(body) {
        objects.release(*item);
      }
    }

    for wear in &plan.worn {
      if objects.get_parent(wear.item) == Some(body) {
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
        LootMake::Items { section, count } => (0..*count)
          .map(|_| inventory.give(objects, (body, section)).map(|_| 1))
          .sum::<Result<usize, _>>()
          .map_err(|refusal| format!("{count} '{section}': {refusal}")),
        LootMake::Rounds { section, rounds } => inventory
          .give_rounds(objects, (body, section), *rounds)
          .map(|boxes| boxes.len())
          .map_err(|refusal| format!("{rounds} rounds of '{section}': {refusal}")),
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
