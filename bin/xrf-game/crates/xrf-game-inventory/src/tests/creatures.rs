//! Creature inventories and loadouts as their definitions give them.

use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_config::Severity;
use xrf_game_contract::{ItemType, ItemTypes};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReferenceMap};
use xrf_game_objects::EntityName;

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::item::item_definition::ItemDefinition;
use crate::loadout::loadout_choice::LoadoutChoice;
use crate::loadout::loadout_definition::LoadoutDefinition;
use crate::loadout::loadout_item::LoadoutItem;
use crate::loadout::loadouts::Loadouts;
use crate::supply::supply_item::SupplyItem;
use crate::supply::supply_list::SupplyList;

fn load(definitions: &str) -> DefinitionLoader {
  DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<ItemDefinition>()
      .with::<CreatureInventoryDefinition>()
      .with::<LoadoutDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("inventories.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
}

/// Creates the types of `entities`, each a small thing.
fn create_types(entities: &[&str]) -> ItemTypes {
  ItemTypes::new(
    entities
      .iter()
      .map(|entity| (EntityName::new(entity), ItemType::Miscellaneous)),
  )
}

/// Returns the text of each failure. The entities' own kind is not among those read, which is warned of.
fn list_failures(loader: DefinitionLoader) -> Vec<String> {
  loader
    .finish()
    .iter()
    .filter(|issue| issue.severity == Severity::Failure)
    .map(ToString::to_string)
    .collect()
}

#[test]
fn reads_how_a_creature_carries_with_the_defaults_of_what_is_left_out() {
  let mut loader: DefinitionLoader = load("[creature_inventory.boar]\nmax_weight = 50\nrefused_slots = 7, 8\n");
  let inventories: BTreeMap<String, Arc<CreatureInventoryDefinition>> = loader.read_shared();

  assert_eq!(list_failures(loader), Vec::<String>::new());
  assert_eq!(
    *inventories["boar"],
    CreatureInventoryDefinition {
      max_weight: 50.0,
      is_weight_limited: true,
      has_belt: false,
      is_auto_wield: false,
      refused_slots: vec![7, 8],
      slots: DefinitionReferenceMap::new(),
    }
  );
}

#[test]
fn resolves_a_loadout_by_its_name_or_from_a_list_of_its_own() {
  let mut loader: DefinitionLoader = load(
    "[entity.mutant_leg]\n\
     [loadout.boar]\nitems.leg = { item = mutant_leg, count = 2, chance = 0.3 }\n",
  );
  let loadouts: Loadouts = Loadouts::new(Loadouts::read_all(&mut loader, &create_types(&["mutant_leg"])), []);
  let of_item = |entity: &str, count: u32, probability: f32| {
    Some(Arc::new(SupplyList::of_items(vec![SupplyItem {
      entity: EntityName::new(entity),
      count,
      probability,
    }])))
  };

  assert_eq!(list_failures(loader), Vec::<String>::new());
  assert_eq!(
    loadouts.resolve(&LoadoutChoice::Named(String::from("boar"))),
    of_item("mutant_leg", 2, 0.3)
  );
  assert_eq!(loadouts.resolve(&LoadoutChoice::Named(String::from("bear"))), None);
  assert_eq!(
    loadouts.resolve(&LoadoutChoice::Items(vec![LoadoutItem {
      entity: EntityName::new("bread"),
      count: 3,
    }])),
    of_item("bread", 3, 1.0)
  );
}

#[test]
fn fails_a_loadout_with_an_undeclared_entity_and_with_one_that_is_no_item() {
  let read = |text: &str| -> Vec<String> {
    let mut loader: DefinitionLoader = load(text);

    Loadouts::read_all(&mut loader, &create_types(&[]));

    list_failures(loader)
  };

  assert_eq!(
    read("[loadout.boar]\nitems.leg.item = mutant_leg\n"),
    ["inventories.ltx:2: failure: [loadout.boar] items.leg.item: nothing declares [entity.mutant_leg]"]
  );
  assert_eq!(
    read("[loadout.boar]\nitems.leg.item = physic_door\n[entity.physic_door]\n"),
    ["inventories.ltx:2: failure: [loadout.boar] items.leg.item: names 'physic_door', an entity that is no item"]
  );
}
