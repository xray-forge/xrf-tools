use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_configs::ItemConfigs;
use crate::item::item_usage::ItemUsage;
use crate::item::item_use::ItemUse;
use crate::item::item_use_ask::ItemUseAsk;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, BREAD, FLASK, RIFLE, TestInventory, actor, inventory, item};

const SYSTEM: &str = "\
[conserva]
class = II_FOOD
inv_weight = 0.4
cost = 100
slot = -1
max_uses = 3
remove_after_use = false
use_sound = interface\\inv_food

[bread]
class = II_FOOD
inv_weight = 0.3
cost = 50
slot = -1
eat_portions_num = 2

[medkit]
class = II_MEDKI
inv_weight = 0.1
cost = 300
slot = -1

[wpn_ak74]
class = WP_AK74
inv_weight = 3.2
cost = 9000
slot = 2
default_to_ruck = false
";

/// A living actor holding a new item of `section`.
fn holding(section: &str) -> (ObjectRegistry, TestInventory, ObjectId, ObjectId) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  let held: ObjectId = inventory.edit().give(&mut registry, (owner, section)).expect("given");

  (registry, inventory, owner, held)
}

#[test]
fn reads_uses_by_max_uses_then_portions_for_eatables_alone() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let items: ItemConfigs = ItemConfigs::read(&system);
  let usage = |section: &str| items.get(section).and_then(|config| config.usage.clone());

  assert_eq!(
    usage("conserva"),
    Some(ItemUsage {
      uses: 3,
      is_removed_when_spent: false,
      sound: Some(String::from("interface\\inv_food")),
    })
  );
  assert_eq!(
    usage("bread").map(|usage| usage.uses),
    Some(2),
    "Shadow of Chernobyl's portions"
  );
  assert_eq!(
    usage("medkit").map(|usage| usage.uses),
    Some(1),
    "one use where neither key is given"
  );
  assert_eq!(usage("wpn_ak74"), None, "a firearm is not eaten");
}

#[test]
fn counts_the_uses_left_by_condition() {
  let usage: ItemUsage = ItemUsage {
    uses: 3,
    is_removed_when_spent: true,
    sound: None,
  };

  assert_eq!(usage.get_left(1.0), 3);
  assert_eq!(usage.get_left(2.0 / 3.0), 2, "a float step loses no use");
  assert_eq!(usage.get_left(0.1), 1, "a part of a use counts whole");
  assert_eq!(usage.get_left(0.0), 0);
  assert!((usage.get_condition(1) - 1.0 / 3.0).abs() < 1e-6);

  let unlimited: ItemUsage = ItemUsage {
    uses: ItemUsage::UNLIMITED,
    ..usage
  };

  assert_eq!(unlimited.get_left(0.0), ItemUsage::UNLIMITED);
}

#[test]
fn a_use_takes_one_and_releases_an_item_spent() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let first: ItemUse = inventory
    .edit()
    .use_item((&mut registry, &InventoryHooks::default()), (owner, bread))
    .expect("used");

  assert_eq!(first.section, BREAD);
  assert_eq!(first.sound.as_deref(), Some("interface\\inv_food"));
  assert!(!first.is_spent);
  assert_eq!(inventory.get().get_uses_left(&registry, bread), 1);
  assert_eq!(registry.get_parent(bread), Some(owner), "half a bread is still held");

  let second: ItemUse = inventory
    .edit()
    .use_item((&mut registry, &InventoryHooks::default()), (owner, bread))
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
      .use_item((&mut registry, &InventoryHooks::default()), (owner, flask))
      .expect("used")
      .is_spent
  );
  assert_eq!(registry.get_parent(flask), Some(owner), "an empty flask is kept");
  assert_eq!(
    inventory
      .edit()
      .use_item((&mut registry, &InventoryHooks::default()), (owner, flask)),
    Err(InventoryRefusal::CannotUse)
  );
}

#[test]
fn refuses_an_item_not_held_not_eatable_or_a_dead_owner() {
  let (mut registry, mut inventory, owner, bread) = holding(BREAD);
  let rifle: ObjectId = inventory.edit().give(&mut registry, (owner, RIFLE)).expect("given");
  let loose: ObjectId = item(&mut registry, BREAD);

  assert_eq!(
    inventory.get().check_use(&registry, (owner, loose)),
    Err(InventoryRefusal::NotHeld)
  );
  assert_eq!(
    inventory.get().check_use(&registry, (owner, rifle)),
    Err(InventoryRefusal::CannotUse)
  );

  registry.set_creature(owner, ObjectCreature { health: 0.0 });

  assert_eq!(
    inventory.get().check_use(&registry, (owner, bread)),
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
  let command: InventoryCommand = InventoryCommand::Use {
    owner: owner.get_raw(),
    item: bread.get_raw(),
  };

  assert_eq!(
    inventory.edit().apply(command, fixtures::scene(&mut registry, &world)),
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
    inventory.edit().use_item((&mut registry, &hooks), (owner, bread)),
    Err(InventoryRefusal::UseRefused)
  );
  assert_eq!(inventory.get().get_uses_left(&registry, bread), 2);
}
