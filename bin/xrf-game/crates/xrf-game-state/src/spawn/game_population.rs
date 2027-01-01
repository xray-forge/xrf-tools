use std::sync::Arc;
use std::time::Instant;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigIssueLog;
use xrf_game_facts::FactValues;
use xrf_game_graph::{GamePatrols, GraphLevel, LevelId, WorldGraph};
use xrf_game_inventory::{Inventory, InventoryConfig, InventoryMut, InventoryStores, LoadoutChoice, SupplyList};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_simulation::{SimulationCharacters, SimulationConfig, SimulationStart, SimulationStartReport};

use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_supplies::GameSupplies;
use crate::spawn::game_supplies_report::GameSuppliesReport;
use crate::spawn::level::level_contents::LevelContents;

/// Objects of a new game while its start completes them, with what they carry.
///
/// Every object made takes the next free id, so the order of the steps is a part of their result.
pub(crate) struct GamePopulation<'a> {
  pub(crate) definitions: &'a GameDefinitions,
  pub(crate) inventory: &'a InventoryConfig,
  pub(crate) graph: &'a WorldGraph,
  /// Level the game opens on.
  pub(crate) level: &'a GraphLevel,
  /// Choice of each trader's character, with the seed of every draw.
  pub(crate) characters: SimulationCharacters<'a>,
  pub(crate) objects: ObjectRegistry,
  pub(crate) inventory_stores: InventoryStores,
  pub(crate) custom_data: GameCustomData,
}

impl GamePopulation<'_> {
  /// Returns the items the `player` starts with: those of `choice`, or without one those of the loadout that its
  /// creature names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a choice the player cannot have.
  pub(crate) fn find_player_loadout(
    &self,
    player: ObjectId,
    choice: Option<&LoadoutChoice>,
  ) -> XrfResult<Option<Arc<SupplyList>>> {
    let Some(choice) = choice else {
      return Ok(self.inventory.loadouts.find(&self.objects, player));
    };

    Inventory {
      config: self.inventory,
      items: &self.definitions.items,
      stores: &self.inventory_stores,
    }
    .check_loadout(&self.objects, player, choice)
    .map(Some)
    .map_err(|error| XrfError::invalid(format!("the player cannot start with the {choice}: {error}")))
  }

  /// Picks the character of each placed trader and supplies every placed object, the `player` with `loadout` alone, as
  /// `CALifeSimulatorBase::create` calls `spawn_supplies` on each spawn object.
  pub(crate) fn supply_placed(&mut self, player: ObjectId, loadout: Option<&SupplyList>) {
    let started: Instant = Instant::now();
    let issues: Vec<String> = self.characters.pick_all(&mut self.objects);
    let supplied: GameSuppliesReport = GameSupplies {
      characters: self.characters.characters,
      custom_data: &mut self.custom_data,
      graph: self.graph,
      seed: self.characters.seed,
    }
    .give(
      &mut self.objects,
      InventoryMut {
        config: self.inventory,
        items: &self.definitions.items,
        stores: &mut self.inventory_stores,
        tick: 0,
      },
      player,
      loadout,
    );

    log::info!(
      "The {} placed traders picked their specific characters and were made with {} items, {} issues, in {:.1?}",
      self.objects.get_traders().len(),
      supplied.made,
      issues.len() + supplied.issues.len(),
      started.elapsed()
    );
    ConfigIssueLog {
      target: module_path!(),
      subject: "Characters",
    }
    .warn(issues.iter());
    ConfigIssueLog {
      target: module_path!(),
      subject: "Supplies",
    }
    .warn(supplied.issues.iter());
  }

  /// Creates the start squads of `simulation` by the values of `facts`, on the patrols in the `contents` of the levels.
  /// Each member is supplied as it is created, so its items take the ids after it, as in `create_npc`.
  pub(crate) fn create_squads(
    &mut self,
    simulation: &SimulationConfig,
    facts: FactValues<'_>,
    contents: &BTreeMap<LevelId, LevelContents>,
  ) {
    let started: Instant = Instant::now();
    let patrols: BTreeMap<LevelId, Arc<GamePatrols>> = contents
      .iter()
      .map(|(level, contents)| (*level, Arc::clone(&contents.patrols)))
      .collect();
    let mut supplies: GameSupplies<'_> = GameSupplies {
      characters: self.characters.characters,
      custom_data: &mut self.custom_data,
      graph: self.graph,
      seed: self.characters.seed,
    };
    let mut made: usize = 0;
    let report: SimulationStartReport = SimulationStart {
      config: simulation,
      graph: self.graph,
      patrols: &patrols,
      facts,
      characters: &self.characters,
      smart_terrains: self.definitions.entities.get_smart_terrains(),
      seed: self.characters.seed,
    }
    .create(
      &mut self.objects,
      &mut |objects: &mut ObjectRegistry, member: ObjectId| {
        let supplied: GameSuppliesReport = supplies.give_one(
          objects,
          &mut InventoryMut {
            config: self.inventory,
            items: &self.definitions.items,
            stores: &mut self.inventory_stores,
            tick: 0,
          },
          member,
        );

        made += supplied.made;
        supplied.list_issues()
      },
    );

    let on_level: usize = self
      .objects
      .get_groups()
      .iter()
      .filter(|(id, _)| self.objects.get_level(*id) == Some(self.level.id))
      .count();

    log::info!(
      "New game starts {} squads of {} members made with {made} items, {on_level} squads on '{}', {} issues, in {:.1?}",
      report.squads,
      report.members,
      self.level.name,
      report.issues.len(),
      started.elapsed()
    );
    ConfigIssueLog {
      target: module_path!(),
      subject: "Start",
    }
    .warn(report.issues.iter());
  }

  /// Gives every object what its entity says of it, then the story ids that entities and custom data name.
  pub(crate) fn complete(&mut self) {
    let created: Vec<ObjectId> = self.objects.get_records().iter().map(|(id, _)| id).collect();

    self.definitions.entities.fill_made(&mut self.objects, &created);

    let named: usize = self.custom_data.give_story_ids(&mut self.objects, &created);

    log::info!("The entities give {named} of the new game's objects their story ids, beside those placed with one");
  }
}
