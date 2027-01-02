use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::ItemTypes;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::loadout::loadout_choice::LoadoutChoice;
use crate::loadout::loadout_definition::LoadoutDefinition;
use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_list::SupplyList;

/// Loadouts of a tree's definitions, and the one the objects of each entity start with.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Loadouts {
  named: BTreeMap<String, Arc<SupplyList>>,
  /// Loadout of each entity that has one.
  entities: BTreeMap<EntityName, Arc<SupplyList>>,
}

impl Loadouts {
  /// Creates the loadouts `named` by their definitions, with those that the objects of `entities` start with.
  pub fn new(
    named: impl IntoIterator<Item = (String, Arc<SupplyList>)>,
    entities: impl IntoIterator<Item = (EntityName, Arc<SupplyList>)>,
  ) -> Self {
    Self {
      named: named.into_iter().collect(),
      entities: entities.into_iter().collect(),
    }
  }

  /// Reads every loadout of `loader` by its name. It is a failure to list an entity that is no item by `types`.
  pub fn read_all(loader: &mut DefinitionLoader, types: &ItemTypes) -> BTreeMap<String, Arc<SupplyList>> {
    let definitions: BTreeMap<String, LoadoutDefinition> = loader.read();
    let mut loadouts: BTreeMap<String, Arc<SupplyList>> = BTreeMap::new();

    for (name, definition) in definitions {
      let mut items: Vec<SupplyItem> = Vec::new();

      for (key, line) in &definition.items {
        let entity: EntityName = EntityName::new(line.item.get_name());

        if loader.is_declared(&line.item) && types.get(&entity).is_none() {
          loader.push_failure::<LoadoutDefinition>(
            &name,
            &format!("items.{key}.item"),
            format!("names '{entity}', an entity that is no item"),
          );
        }

        items.push(SupplyItem {
          entity,
          count: line.count,
          probability: line.chance,
        });
      }

      loadouts.insert(
        name,
        Arc::new(SupplyList {
          money: definition.money,
          ..SupplyList::of_items(items)
        }),
      );
    }

    loadouts
  }

  /// Returns the items of `choice`, or `None` for a name that no definition declares.
  pub fn resolve(&self, choice: &LoadoutChoice) -> Option<Arc<SupplyList>> {
    match choice {
      LoadoutChoice::Named(name) => self.named.get(name).cloned(),
      LoadoutChoice::Items(items) => Some(Arc::new(SupplyList::of_items(
        items
          .iter()
          .map(|item| SupplyItem {
            entity: item.entity.clone(),
            count: item.count,
            probability: 1.0,
          })
          .collect(),
      ))),
    }
  }

  /// Returns the loadout that object `id` starts with by its entity, if it has one.
  pub fn find(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<Arc<SupplyList>> {
    self.entities.get(objects.get_entity(id)?).cloned()
  }

  /// Returns the number of entities whose objects start with a loadout.
  pub fn count_entities(&self) -> usize {
    self.entities.len()
  }
}
