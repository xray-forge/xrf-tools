//! Creature inventories and loadouts as their definitions give them.

use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_definition::{DefinitionKinds, DefinitionLayer, DefinitionLoader, DefinitionSource};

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

fn list_issues(loader: DefinitionLoader) -> Vec<String> {
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn reads_how_a_creature_carries_with_the_defaults_of_what_is_left_out() {
  let mut loader: DefinitionLoader = load("[creature_inventory.boar]\nmax_weight = 50\nrefused_slots = 7, 8\n");
  let inventories: BTreeMap<String, Arc<CreatureInventoryDefinition>> = loader.read_shared();

  assert_eq!(list_issues(loader), Vec::<String>::new());
  assert_eq!(
    *inventories["boar"],
    CreatureInventoryDefinition {
      max_weight: 50.0,
      is_weight_limited: true,
      has_belt: false,
      has_gear_bonus: false,
      is_auto_wield: false,
      refused_slots: vec![7, 8],
    }
  );
}

#[test]
fn resolves_a_loadout_by_its_name_or_from_a_list_of_its_own() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", "[mutant.leg]\nclass = II_ATTCH\n").expect("parsed");
  let mut loader: DefinitionLoader = load(
    "[item.mutant_leg]\ntype = miscellaneous\nweight = 1\ncost = 1\n\
     [loadout.boar]\nitems.leg = { item = mutant_leg, count = 2, chance = 0.3 }\n",
  );
  let loadouts: Loadouts = Loadouts::new(
    Loadouts::read_all(&mut loader, &SectionNames::of_system(Some(&system))),
    [],
  );
  let of_item = |section: &str, count: u32, probability: f32| {
    Some(Arc::new(SupplyList::of_items(vec![SupplyItem {
      section: String::from(section),
      count,
      probability,
    }])))
  };

  assert_eq!(list_issues(loader), Vec::<String>::new());
  assert_eq!(
    loadouts.resolve(&LoadoutChoice::Named(String::from("boar"))),
    of_item("mutant.leg", 2, 0.3)
  );
  assert_eq!(loadouts.resolve(&LoadoutChoice::Named(String::from("bear"))), None);
  assert_eq!(
    loadouts.resolve(&LoadoutChoice::Items(vec![LoadoutItem {
      section: String::from("bread"),
      count: 3,
    }])),
    of_item("bread", 3, 1.0)
  );
}

#[test]
fn fails_a_loadout_with_an_item_nothing_declares() {
  let mut loader: DefinitionLoader = load("[loadout.boar]\nitems.leg.item = mutant_leg\n");

  Loadouts::read_all(&mut loader, &SectionNames::default());

  let issues: Vec<String> = list_issues(loader);

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("mutant_leg"), "{issues:?}");
}
