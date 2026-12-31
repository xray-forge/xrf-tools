use std::sync::Arc;

use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_definition::DefinitionValue;
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, BREAD, FLASK, RIFLE, TestInventory, actor, inventory, item};
use crate::usage::item_usage::ItemUsage;
use crate::usage::item_use::ItemUse;
use crate::usage::item_use_request::ItemUseRequest;
use crate::usage::item_uses::ItemUses;

fn holding(entity: &str) -> (ObjectRegistry, TestInventory, ObjectId, ObjectId) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  let held: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(entity))
    .expect("given");

  (registry, inventory, owner, held)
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

  assert_eq!(first.entity, EntityName::new(BREAD));
  assert_eq!(first.sound, sound("inv_food"));
  assert!(!first.is_spent);
  assert_eq!(inventory.get().get_uses_left(&registry, bread), 1);
  assert_eq!(registry.get_parent(bread), Some(owner), "half a bread is still held");

  let second: ItemUse = inventory
    .edit()
    .use_item(&mut registry, &InventoryHooks::default(), owner, bread)
    .expect("used");

  assert!(second.is_spent);
  assert!(registry.get_records().get(bread).is_none(), "eaten bread is released");
  assert!(inventory.get().list_ready(&registry, owner).is_empty());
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
  let rifle: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(RIFLE))
    .expect("given");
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
  let world: FixtureWorld = FixtureWorld { eye: None };
  let command: InventoryCommand = InventoryCommand::Use { item: bread.get_raw() };

  assert_eq!(
    inventory
      .edit()
      .apply(owner, command, fixtures::scene(&mut registry, &world)),
    Ok(Some(ItemUseRequest { owner, item: bread }))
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
