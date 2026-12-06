use std::collections::HashMap;

use xrf_character::Characters;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_inventory::{Inventory, SupplyList, SupplyRoll};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};
use xrf_spawn::{AlifeObject, SpawnPlacedObjects};

use crate::host::game_configs::GameConfigs;
use crate::visual::spawn_id_index::SpawnIdIndex;

/// What a new game makes each stalker and trader hold, as `CSE_ALifeTraderAbstract::spawn_supplies` and
/// `CSE_ALifeObject::spawn_supplies` do on registering: a PDA, the specific character's `<supplies>` unless the custom
/// data keeps them back, then the custom data's own. A spawn object's custom data is its packet's, a created one's the
/// file its section names (`custom_data`). The actor starts with only what the spawn parents to it. Draws come from the
/// game seed at a named domain and each owner's id, so supplies are stable per seed.
pub(crate) struct GameSupplies<'a> {
  pub(crate) configs: &'a GameConfigs,
  pub(crate) characters: &'a Characters,
  /// Spawn objects' custom data by spawn id ([`Self::index_custom_data`]).
  pub(crate) custom_data: &'a SpawnIdIndex<(u16, String)>,
  pub(crate) graph: &'a GameGraph,
  pub(crate) seed: u64,
}

impl GameSupplies<'_> {
  /// Section every trader is made with (`spawn_supplies`'s `device_pda`).
  const PDA: &'static str = "device_pda";

  /// Section key naming the custom data file of an object created from the section.
  const CUSTOM_DATA_KEY: &'static str = "custom_data";

  const DOMAIN: u64 = RandomAddress::domain("inventory.supplies");

  /// Indexes the custom data of `placed` spawn objects by spawn id, kept apart from the spawn A-Life takes over.
  pub(crate) fn index_custom_data(placed: &SpawnPlacedObjects) -> SpawnIdIndex<(u16, String)> {
    SpawnIdIndex::new(
      placed.objects.iter().filter_map(|placed| {
        let object: &AlifeObject = &placed.object;

        Some((object.header.spawn_id, object.inherited.get_custom_data()?.clone()))
      }),
      |(spawn_id, _)| *spawn_id,
    )
  }

  /// Gives every stalker and trader in `objects` but `player` its supplies, placed in `inventory`; answers how many
  /// items were made and an issue for each supply text that could not be read.
  pub(crate) fn give(
    &self,
    (objects, inventory): (&mut ObjectRegistry, &mut Inventory),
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
    let mut made: usize = 0;

    for owner in owners {
      let Some(record) = objects.get_records().get(owner).cloned() else {
        continue;
      };
      let own: SupplyList = match self.custom_data.find(record.spawn_id) {
        Some((_, text)) => Self::read_text(&record.name, Some(text.as_str()), &mut issues),
        None => self.read_section_file(&record, &mut files, &mut issues),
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

        Self::read_text(&record.name, supplies, &mut issues)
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
        tick: 0,
        random: &mut random,
      };

      match inventory.give(objects, (owner, Self::PDA), 0) {
        Ok(_) => made += 1,
        Err(refusal) => issues.push_file(&record.name, format!("is made with no PDA: {refusal}")),
      }

      made += inventory.supply(objects, (owner, &character), &mut roll);
      made += inventory.supply(objects, (owner, &own), &mut roll);
    }

    (made, issues.iter().map(ToString::to_string).collect())
  }

  /// Reads the supplies of the custom data file `record`'s section names, each file once; none for a section naming no
  /// file.
  fn read_section_file(
    &self,
    record: &ObjectRecord,
    files: &mut HashMap<String, SupplyList>,
    issues: &mut ConfigIssues,
  ) -> SupplyList {
    let Some(path) = self
      .configs
      .get_system()
      .get_ltx()
      .section(&record.section)
      .and_then(|section| section.get(Self::CUSTOM_DATA_KEY))
      .map(str::trim)
      .filter(|path| !path.is_empty())
    else {
      return SupplyList::default();
    };

    files
      .entry(path.to_owned())
      .or_insert_with(|| match self.configs.read_file(path) {
        Ok(file) => SupplyList::read(&file, issues),
        Err(error) => {
          issues.push_file(
            path,
            format!("supplies no one of section '{}': {error}", record.section),
          );

          SupplyList::default()
        }
      })
      .clone()
  }

  /// Reads the supply `text` of the object named `name`; none for no text.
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
