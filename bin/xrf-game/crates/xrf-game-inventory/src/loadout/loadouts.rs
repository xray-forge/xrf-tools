use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loadout::loadout_choice::LoadoutChoice;
use crate::loadout::loadout_definition::LoadoutDefinition;
use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_list::SupplyList;

/// Loadouts of a tree's definitions, and the one each creature section starts with.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Loadouts {
  named: BTreeMap<String, Arc<SupplyList>>,
  /// Name of the loadout of each creature section that has one.
  creatures: BTreeMap<String, String>,
}

impl Loadouts {
  /// Creates the loadouts `named` by their definitions, with the names that `creatures` start with, by section.
  pub fn new(
    named: impl IntoIterator<Item = (String, Arc<SupplyList>)>,
    creatures: impl IntoIterator<Item = (String, String)>,
  ) -> Self {
    Self {
      named: named.into_iter().collect(),
      creatures: creatures.into_iter().collect(),
    }
  }

  /// Reads every loadout of `loader` by its name, with its items under their `sections`.
  pub fn read_all(loader: &mut DefinitionLoader, sections: &SectionNames) -> BTreeMap<String, Arc<SupplyList>> {
    loader
      .read::<LoadoutDefinition>()
      .into_iter()
      .map(|(name, definition)| {
        let items: Vec<SupplyItem> = definition
          .items
          .values()
          .map(|line| SupplyItem {
            section: String::from(sections.get_section(line.item.get_name())),
            count: line.count,
            probability: line.chance,
          })
          .collect();

        (name, Arc::new(SupplyList::of_items(items)))
      })
      .collect()
  }

  /// Returns the items of `choice`, or `None` for a name that no definition declares.
  pub fn resolve(&self, choice: &LoadoutChoice) -> Option<Arc<SupplyList>> {
    match choice {
      LoadoutChoice::Named(name) => self.named.get(name).cloned(),
      LoadoutChoice::Items(items) => Some(Arc::new(SupplyList::of_items(
        items
          .iter()
          .map(|item| SupplyItem {
            section: item.section.clone(),
            count: item.count,
            probability: 1.0,
          })
          .collect(),
      ))),
    }
  }

  /// Returns the loadout that creature `id` starts with by its section, if it has one.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<Arc<SupplyList>> {
    let section: &str = &objects.get_records().get(id)?.section;

    self.named.get(self.creatures.get(section)?).cloned()
  }

  /// Returns the number of creature sections that start with a loadout.
  pub fn count_creatures(&self) -> usize {
    self.creatures.len()
  }
}
