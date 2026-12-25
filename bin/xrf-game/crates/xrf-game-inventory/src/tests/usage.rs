use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource, DefinitionValue};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_configs::ItemConfigs;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_usage::ItemUsage;
use crate::item::item_use::ItemUse;
use crate::item::item_use_ask::ItemUseAsk;
use crate::item::item_uses::ItemUses;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, BREAD, FLASK, RIFLE, TestInventory, actor, inventory, item};

const SYSTEM: &str = "\
[conserva]
class = II_FOOD

[tea_1.5]
class = II_FOOD

[stone]
class = II_FOOD
max_uses = 3

[wpn_ak74]
class = WP_AK74
";

const DEFINITIONS: &str = "\
[item.conserva.usage]
uses = 3
is_removed_when_spent = false
sound = interface\\inv_food
effects = conserva

[item.tea_1_5.usage]
uses = 2

[item.wpn_ak74]

[effect.conserva]
";

/// A living actor holding a new item of `section`.
fn holding(section: &str) -> (ObjectRegistry, TestInventory, ObjectId, ObjectId) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  let held: ObjectId = inventory.edit().give(&mut registry, owner, section).expect("given");

  (registry, inventory, owner, held)
}

#[test]
fn takes_an_item_s_use_from_the_definition_of_its_section() {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("items.ltx"),
      bytes: DEFINITIONS.as_bytes().to_vec(),
    }],
  }]);
  let definitions: BTreeMap<String, ItemDefinition> = loader.read();
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let items: ItemConfigs = ItemConfigs::read(&system, &definitions);
  let usage = |section: &str| items.get(section).and_then(|config| config.usage.clone());
  let conserva: ItemUsage = usage("conserva").expect("conserva is eaten");
  let tea: ItemUsage = usage("tea_1.5").expect("a dot is an underscore in a definition's name");

  assert_eq!(loader.finish().count_failures(), 0);
  assert_eq!(conserva.uses, ItemUses::Limited(3));
  assert!(!conserva.is_removed_when_spent);
  assert_eq!(conserva.sound.as_deref(), Some("interface\\inv_food"));
  assert_eq!(conserva.effects.len(), 1);
  assert_eq!(conserva.effects[0].get_name(), "conserva");
  assert!(tea.uses == ItemUses::Limited(2) && tea.is_removed_when_spent, "{tea:?}");
  assert_eq!(items.check_usages(&system), None);
  assert!(
    ItemConfigs::read(&system, &BTreeMap::new())
      .check_usages(&system)
      .is_some_and(|issue| issue.message.starts_with("none of its 3 food and medicine sections"))
  );
  assert_eq!(usage("stone"), None, "a config alone says nothing of a use");
  assert_eq!(usage("wpn_ak74"), None, "a definition with no usage is not for using");
}

#[test]
fn reads_uses_as_a_number_above_0_or_unlimited() {
  let parse = |text: &str| <ItemUses as DefinitionValue>::parse(text);

  assert_eq!(parse("3"), Ok(ItemUses::Limited(3)));
  assert_eq!(parse("unlimited"), Ok(ItemUses::Unlimited));

  for text in ["0", "256", "-1", "all"] {
    assert!(parse(text).is_err(), "{text}");
  }
}

#[test]
fn warns_of_a_definition_no_section_makes_an_item_of() {
  let system: ConfigFile =
    ConfigFile::parse("system.ltx", "[medkit]\nclass = II_FOOD\n[stalker]\nclass = AI_STL_S\n").expect("parsed");
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("items.ltx"),
      bytes: b"[item.medkit]\n[item.medkti]\n[item.stalker]\n".to_vec(),
    }],
  }]);
  let definitions: BTreeMap<String, ItemDefinition> = loader.read();

  ItemConfigs::check_definitions(&system, &definitions, &mut loader);

  assert_eq!(
    loader.finish().iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "items.ltx:2: warning: [item.medkti]: no config section makes an item of this name; did you mean 'medkit'?",
      "items.ltx:3: warning: [item.stalker]: no config section makes an item of this name",
    ]
  );
}

#[test]
fn counts_the_uses_left_by_condition() {
  let usage: ItemUsage = ItemUsage {
    uses: ItemUses::Limited(3),
    is_removed_when_spent: true,
    sound: None,
    effects: Vec::new(),
  };

  assert_eq!(usage.get_left(1.0), 3);
  assert_eq!(usage.get_left(2.0 / 3.0), 2, "a float step loses no use");
  assert_eq!(usage.get_left(0.1), 1, "a part of a use counts whole");
  assert_eq!(usage.get_left(0.0), 0);
  assert!((usage.get_condition(1) - 1.0 / 3.0).abs() < 1e-6);

  let unlimited: ItemUsage = ItemUsage {
    uses: ItemUses::Unlimited,
    ..usage
  };

  assert_eq!(unlimited.take_use(unlimited.get_left(0.0)), 1, "never spent");
}

#[test]
fn a_use_takes_one_and_releases_an_item_spent() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let first: ItemUse = inventory
    .edit()
    .use_item(&mut registry, &InventoryHooks::default(), owner, bread)
    .expect("used");

  assert_eq!(first.section, BREAD);
  assert_eq!(first.sound.as_deref(), Some("interface\\inv_food"));
  assert!(!first.is_spent);
  assert_eq!(inventory.get().get_uses_left(&registry, bread), 1);
  assert_eq!(registry.get_parent(bread), Some(owner), "half a bread is still held");

  let second: ItemUse = inventory
    .edit()
    .use_item(&mut registry, &InventoryHooks::default(), owner, bread)
    .expect("used");

  assert!(second.is_spent);
  assert!(registry.get_records().get(bread).is_none(), "eaten bread is released");
  assert!(inventory.get().list(&registry, owner).is_empty());
}

#[test]
fn a_spent_item_kept_refuses_another_use() {
  let (mut registry, mut inventory, owner, flask) = holding(FLASK);

  assert!(
    inventory
      .edit()
      .use_item(&mut registry, &InventoryHooks::default(), owner, flask)
      .expect("used")
      .is_spent
  );
  assert_eq!(registry.get_parent(flask), Some(owner), "an empty flask is kept");
  assert_eq!(
    inventory
      .edit()
      .use_item(&mut registry, &InventoryHooks::default(), owner, flask),
    Err(InventoryRefusal::CannotUse)
  );
}

#[test]
fn refuses_an_item_not_held_not_eatable_or_a_dead_owner() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let rifle: ObjectId = inventory.edit().give(&mut registry, owner, RIFLE).expect("given");
  let loose: ObjectId = item(&mut registry, BREAD);

  assert_eq!(
    inventory.get().check_use(&registry, owner, loose),
    Err(InventoryRefusal::NotHeld)
  );
  assert_eq!(
    inventory.get().check_use(&registry, owner, rifle),
    Err(InventoryRefusal::CannotUse)
  );

  registry.set_creature(owner, ObjectCreature { health: 0.0 });

  assert_eq!(
    inventory.get().check_use(&registry, owner, bread),
    Err(InventoryRefusal::CannotUse)
  );
}

#[test]
fn a_use_command_is_only_checked() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let world: FixtureWorld = FixtureWorld {
    eye: None,
    ground: None,
  };
  let command: InventoryCommand = InventoryCommand::Use { item: bread.get_raw() };

  assert_eq!(
    inventory
      .edit()
      .apply(owner, command, fixtures::scene(&mut registry, &world)),
    Ok(Some(ItemUseAsk { owner, item: bread }))
  );
  assert_eq!(
    inventory.get().get_uses_left(&registry, bread),
    2,
    "the game makes the use"
  );
}

#[test]
fn a_use_the_guard_refuses_leaves_the_item_as_it_was() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let mut hooks: InventoryHooks = InventoryHooks::default();

  hooks
    .before_use
    .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId, _: ObjectId| false));

  assert_eq!(
    inventory.edit().use_item(&mut registry, &hooks, owner, bread),
    Err(InventoryRefusal::UseRefused)
  );
  assert_eq!(inventory.get().get_uses_left(&registry, bread), 2);
}
