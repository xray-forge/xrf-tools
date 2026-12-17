use xrf_character::Characters;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_inventory::{InventoryMut, SupplyList, SupplyRoll};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::spawn::game_custom_data::GameCustomData;

/// What each stalker and trader is made holding, at a new game or created in play, as
/// `CSE_ALifeTraderAbstract::spawn_supplies` and `CSE_ALifeObject::spawn_supplies` do on registering or creating one: a
/// PDA, the specific character's `<supplies>` unless the custom data keeps them back, then the custom data's own. A
/// spawn object's custom data is its packet's, a created one's the file its section names (`custom_data`). The actor
/// starts with only what the spawn parents to it. Draws come from the game seed at a named domain and each owner's id,
/// so supplies are stable per seed.
pub(crate) struct GameSupplies<'a> {
  pub(crate) characters: &'a Characters,
  /// Every object's custom data, each owner's packet text parsed as it is first supplied.
  pub(crate) custom_data: &'a mut GameCustomData,
  pub(crate) graph: &'a GameGraph,
  pub(crate) seed: u64,
}

impl GameSupplies<'_> {
  /// Section every trader is made with (`spawn_supplies`'s `device_pda`).
  const PDA: &'static str = "device_pda";

  const DOMAIN: u64 = RandomAddress::domain("inventory.supplies");

  /// Gives every stalker and trader in `objects` but `player` its supplies, placed in `inventory`, in id order as a new
  /// game registers the spawn's; answers how many items were made and an issue for each supply text that could not be
  /// read.
  pub(crate) fn give(
    &mut self,
    (objects, mut inventory): (&mut ObjectRegistry, InventoryMut<'_>),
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
      .map(|owner| self.supply((objects, &mut inventory), owner, (&mut files, &mut issues)))
      .sum();

    (made, issues.iter().map(ToString::to_string).collect())
  }

  /// Gives `owner` alone its supplies as it is created, a start squad's member or a creature made in play, by the same
  /// rule and draws as [`Self::give`]; nothing for an owner that is no stalker or trader. Answers as [`Self::give`]
  /// does.
  pub(crate) fn give_one(
    &mut self,
    (objects, mut inventory): (&mut ObjectRegistry, InventoryMut<'_>),
    owner: ObjectId,
  ) -> (usize, Vec<String>) {
    if objects.get_traders().get(owner).is_none() {
      return (0, Vec::new());
    }

    let mut issues: ConfigIssues = ConfigIssues::default();
    let made: usize = self.supply((objects, &mut inventory), owner, (&mut HashMap::new(), &mut issues));

    (made, issues.iter().map(ToString::to_string).collect())
  }

  /// Gives `owner` its PDA, its character's supplies unless its custom data keeps them back, then its custom data's,
  /// reading each section's custom data file once into `files`; answers how many items were made.
  fn supply(
    &mut self,
    (objects, inventory): (&mut ObjectRegistry, &mut InventoryMut<'_>),
    owner: ObjectId,
    (files, issues): (&mut HashMap<String, SupplyList>, &mut ConfigIssues),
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
    let pda: usize = match inventory.give(objects, (owner, Self::PDA)) {
      Ok(_) => 1,
      Err(refusal) => {
        issues.push_file(&record.name, format!("is made with no PDA: {refusal}"));

        0
      }
    };

    pda
      + inventory.supply(objects, (owner, &character), &mut roll)
      + inventory.supply(objects, (owner, &own), &mut roll)
  }

  /// Reads the supplies of the custom data file `record`'s section names, each file once; none for a section naming no
  /// file or one that did not read.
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
