use xrf_character::Characters;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_inventory::{InventoryMut, SupplyList, SupplyRoll};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::spawn::game_custom_data::GameCustomData;

/// Items each stalker and trader is created with (`spawn_supplies` of `CSE_ALifeTraderAbstract` and `CSE_ALifeObject`).
///
/// An owner gets a PDA, then its specific character's `<supplies>` unless its custom data skips them, then the supplies
/// of its custom data. The actor gets only the items the spawn puts under it. Draws are keyed by the game seed and the
/// owner's id, so supplies are the same for a seed.
pub(crate) struct GameSupplies<'a> {
  pub(crate) characters: &'a Characters,
  /// Custom data of every object; an owner's packet text is parsed when it is first supplied.
  pub(crate) custom_data: &'a mut GameCustomData,
  pub(crate) graph: &'a GameGraph,
  pub(crate) seed: u64,
}

impl GameSupplies<'_> {
  /// Section of the PDA every trader gets (`device_pda` in `spawn_supplies`).
  const PDA: &'static str = "device_pda";

  const DOMAIN: u64 = RandomAddress::domain("inventory.supplies");

  /// Gives every stalker and trader in `objects` except `player` its supplies, in id order.
  ///
  /// Returns the number of items made and an issue for each supply text that does not read.
  pub(crate) fn give(
    &mut self,
    objects: &mut ObjectRegistry,
    mut inventory: InventoryMut<'_>,
    player: ObjectId,
  ) -> (usize, Vec<String>) {
    let owners: Vec<ObjectId> = objects
      .get_traders()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| *id != player)
      .collect();
    let mut files: HashMap<String, SupplyList> = HashMap::new();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let made: usize = owners
      .into_iter()
      .map(|owner| self.supply(objects, &mut inventory, owner, &mut files, &mut issues))
      .sum();

    (made, issues.iter().map(ToString::to_string).collect())
  }

  /// Gives `owner` alone its supplies, by the same rule and draws as [`Self::give`]; nothing for an owner without a
  /// trader row.
  pub(crate) fn give_one(
    &mut self,
    objects: &mut ObjectRegistry,
    mut inventory: InventoryMut<'_>,
    owner: ObjectId,
  ) -> (usize, Vec<String>) {
    if objects.get_traders().get(owner).is_none() {
      return (0, Vec::new());
    }

    let mut issues: ConfigIssues = ConfigIssues::default();
    let made: usize = self.supply(objects, &mut inventory, owner, &mut HashMap::new(), &mut issues);

    (made, issues.iter().map(ToString::to_string).collect())
  }

  /// Gives `owner` its supplies and returns the number of items made. Each section's custom data file is read once into
  /// `files`.
  fn supply(
    &mut self,
    objects: &mut ObjectRegistry,
    inventory: &mut InventoryMut<'_>,
    owner: ObjectId,
    files: &mut HashMap<String, SupplyList>,
    issues: &mut ConfigIssues,
  ) -> usize {
    let Some(record) = objects.get_records().get(owner).cloned() else {
      return 0;
    };
    let own: SupplyList = match self.custom_data.get_spawned(record.spawn_id) {
      Some(Ok(file)) => SupplyList::read(&file, issues),
      Some(Err(error)) => {
        issues.push_file(&record.name, format!("supplies nothing: {error}"));

        SupplyList::default()
      }
      None => self.read_section_file(&record, files, issues),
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
    let level: &str = objects
      .get_level(owner)
      .and_then(|level| {
        self
          .graph
          .get_levels()
          .iter()
          .find(|known: &&GameGraphLevel| known.id == level)
      })
      .map_or("", |level| level.name.as_str());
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
      level,
      random: &mut random,
    };
    let pda: usize = match inventory.give(objects, owner, Self::PDA) {
      Ok(_) => 1,
      Err(refusal) => {
        issues.push_file(&record.name, format!("is made with no PDA: {refusal}"));

        0
      }
    };

    pda + inventory.supply(objects, owner, &character, &mut roll) + inventory.supply(objects, owner, &own, &mut roll)
  }

  /// Returns the supplies in the custom data file of `record`'s section, read once per file; empty when there is no
  /// readable file.
  fn read_section_file(
    &self,
    record: &ObjectRecord,
    files: &mut HashMap<String, SupplyList>,
    issues: &mut ConfigIssues,
  ) -> SupplyList {
    let Some(path) = self.custom_data.find_section_path(&record.section) else {
      return SupplyList::default();
    };

    files
      .entry(String::from(path))
      .or_insert_with(|| match self.custom_data.find_file(path) {
        Some(Ok(file)) => SupplyList::read(file, issues),
        Some(Err(error)) => {
          issues.push_file(
            path,
            format!("supplies no one of section '{}': {error}", record.section),
          );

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
