use std::sync::Arc;

use xrf_character::Characters;
use xrf_collections::{BTreeSet, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::WorldGraph;
use xrf_game_inventory::{InventoryMut, SupplyList, SupplyReport, SupplyRoll};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_supplies_report::GameSuppliesReport;

/// Items each object with an inventory is created with (`spawn_supplies` of `CSE_ALifeTraderAbstract` and
/// `CSE_ALifeObject`, `CSE_ALifeMonsterBase::on_spawn`).
///
/// One with a trader row gets a PDA, then its specific character's `<supplies>` unless its custom data skips them, then
/// the supplies of its custom data. Every object, a box as well, then gets the loadout its entity names. The
/// player gets its loadout alone, beside what is placed under it. Draws are keyed by the game seed and the owner's
/// id, so supplies are the same for a seed.
pub(crate) struct GameSupplies<'a> {
  pub(crate) characters: &'a Characters,
  /// Custom data of every object; an owner's text is parsed when it is first supplied.
  pub(crate) custom_data: &'a mut GameCustomData,
  pub(crate) graph: &'a WorldGraph,
  pub(crate) seed: u64,
}

impl GameSupplies<'_> {
  /// Entity of the PDA every trader gets (`device_pda` in `spawn_supplies`).
  const PDA: &'static str = "device_pda";

  const DOMAIN: u64 = RandomAddress::domain("inventory.supplies");

  /// Gives every object in `objects` its supplies, in id order, and `player` only `player_loadout`.
  pub(crate) fn give(
    &mut self,
    objects: &mut ObjectRegistry,
    mut inventory: InventoryMut<'_>,
    player: ObjectId,
    player_loadout: Option<&SupplyList>,
  ) -> GameSuppliesReport {
    let traders = objects.get_traders().iter().map(|(id, _)| id);
    let with_loadouts = objects
      .get_records()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| inventory.config.loadouts.find(objects, *id).is_some());
    let owners: BTreeSet<ObjectId> = traders.chain(with_loadouts).chain([player]).collect();
    let mut files: HashMap<String, SupplyList> = HashMap::new();
    let mut report: GameSuppliesReport = GameSuppliesReport::default();

    for owner in owners {
      if owner != player {
        self.supply(objects, &mut inventory, owner, &mut files, &mut report);
      } else if let Some(loadout) = player_loadout {
        self.with_roll(objects, owner, |_, objects, roll| {
          let supplied: SupplyReport = inventory.supply(objects, owner, loadout, roll);

          report.add(Self::get_name(objects, owner), supplied);
        });
      }
    }

    report
  }

  /// Gives `owner`, made in play or by the start's squads, its supplies by the same rule and draws as [`Self::give`].
  pub(crate) fn give_one(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    owner: ObjectId,
  ) -> GameSuppliesReport {
    let mut report: GameSuppliesReport = GameSuppliesReport::default();

    self.supply(objects, inventory, owner, &mut HashMap::new(), &mut report);

    report
  }

  /// Gives `owner` its supplies: with a trader row those of its character and custom data, then its loadout. An owner
  /// without an inventory gets nothing.
  fn supply(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    owner: ObjectId,
    files: &mut HashMap<String, SupplyList>,
    report: &mut GameSuppliesReport,
  ) {
    let is_trader: bool = objects.get_traders().contains(owner);
    let loadout: Option<Arc<SupplyList>> = inventory.config.loadouts.find(objects, owner);

    if inventory.config.creatures.find(objects, owner).is_none() || (!is_trader && loadout.is_none()) {
      return;
    }

    self.with_roll(objects, owner, |supplies, objects, roll| {
      if is_trader {
        supplies.supply_character(objects, inventory, owner, roll, files, report);
      }

      if let Some(loadout) = &loadout {
        let supplied: SupplyReport = inventory.supply(objects, owner, loadout, roll);

        report.add(Self::get_name(objects, owner), supplied);
      }
    });
  }

  /// Returns the name of `owner`, by which its issues are reported.
  fn get_name(objects: &ObjectRegistry, owner: ObjectId) -> &str {
    objects.get_records().get(owner).map_or("", |record| &record.name)
  }

  /// Runs `supply` with the draws of `owner`'s supplies, on its level.
  fn with_roll(
    &mut self,
    objects: &mut ObjectRegistry,
    owner: ObjectId,
    supply: impl FnOnce(&mut Self, &mut ObjectRegistry, &mut SupplyRoll<'_>),
  ) {
    let graph: &WorldGraph = self.graph;
    let mut random: RandomStream = RandomStream::new(
      self.seed,
      RandomAddress {
        domain: Self::DOMAIN,
        entity: owner.get_raw(),
        step: 0,
        ordinal: 0,
      },
    );
    let mut roll: SupplyRoll<'_> = SupplyRoll {
      level: graph.get_level_name(objects.get_level(owner)).unwrap_or(""),
      random: &mut random,
    };

    supply(self, objects, &mut roll);
  }

  /// Gives `owner` its PDA and the supplies of its character and custom data. Each entity's custom data file is read
  /// once into `files`.
  fn supply_character(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    owner: ObjectId,
    roll: &mut SupplyRoll<'_>,
    files: &mut HashMap<String, SupplyList>,
    report: &mut GameSuppliesReport,
  ) {
    let Some(record) = objects.get_records().get(owner).cloned() else {
      return;
    };
    let issues: &mut ConfigIssues = &mut report.issues;
    let own: SupplyList = match record
      .placement
      .as_ref()
      .and_then(|key| self.custom_data.get_placed(key))
    {
      Some(Ok(file)) => SupplyList::read(&file, issues),
      Some(Err(error)) => {
        issues.push_file(&record.name, format!("supplies nothing: {error}"));

        SupplyList::default()
      }
      None => self.read_entity_file(&record, files, issues),
    };
    let character: SupplyList = if own.is_character_skipped {
      SupplyList::default()
    } else {
      let supplies: Option<&str> = objects
        .get_traders()
        .get(owner)
        .and_then(|trader| trader.character.as_deref())
        .and_then(|id| self.characters.find_character(id))
        .and_then(|character| character.get_supplies());

      Self::read_text(&record.name, supplies, issues)
    };

    match inventory.give(objects, owner, &EntityName::new(Self::PDA)) {
      Ok(_) => report.made += 1,
      Err(error) => issues.push_file(&record.name, format!("is made with no PDA: {error}")),
    }

    for list in [&character, &own] {
      report.add(&record.name, inventory.supply(objects, owner, list, roll));
    }
  }

  /// Returns the supplies in the custom data file of `record`'s entity, read once per file; empty when there is no
  /// readable file.
  fn read_entity_file(
    &self,
    record: &ObjectRecord,
    files: &mut HashMap<String, SupplyList>,
    issues: &mut ConfigIssues,
  ) -> SupplyList {
    let Some(path) = self.custom_data.find_entity_path(&record.entity) else {
      return SupplyList::default();
    };

    files
      .entry(String::from(path))
      .or_insert_with(|| match self.custom_data.find_file(path) {
        Some(Ok(file)) => SupplyList::read(file, issues),
        Some(Err(error)) => {
          issues.push_file(path, format!("supplies no object of '{}': {error}", record.entity));

          SupplyList::default()
        }
        None => SupplyList::default(),
      })
      .clone()
  }

  /// Reads the supply `text` of the object `name`; empty without text.
  fn read_text(name: &str, text: Option<&str>, issues: &mut ConfigIssues) -> SupplyList {
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
      return SupplyList::default();
    };

    match ConfigFile::parse(name, text) {
      Ok(file) => SupplyList::read(&file, issues),
      Err(error) => {
        issues.push_file(name, format!("supplies nothing: {error}"));

        SupplyList::default()
      }
    }
  }
}
