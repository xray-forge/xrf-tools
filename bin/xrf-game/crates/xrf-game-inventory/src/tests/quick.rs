//! Quick slots: a section named in a slot, used through the first item of it with a use left on the belt or in the
//! ruck, as `CInventory::GetAny` finds it.

use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_use_ask::ItemUseAsk;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, FLASK, RIFLE, TestInventory, actor, inventory, item};

const WORLD: FixtureWorld = FixtureWorld {
  eye: None,
  ground: None,
};

/// A living actor holding two flasks in its ruck, each of one use and kept once drunk.
fn holding_two_flasks() -> (ObjectRegistry, TestInventory, ObjectId, [ObjectId; 2]) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  let mut take = || {
    let flask: ObjectId = item(&mut registry, FLASK);

    inventory.edit().take(&mut registry, owner, flask).expect("taken");

    flask
  };
  let flasks: [ObjectId; 2] = [take(), take()];

  (registry, inventory, owner, flasks)
}

fn set(owner: ObjectId, slot: u8, section: Option<&str>) -> InventoryCommand {
  InventoryCommand::SetQuick {
    owner: owner.get_raw(),
    slot,
    section: section.map(String::from),
  }
}

fn use_quick(owner: ObjectId, slot: u8) -> InventoryCommand {
  InventoryCommand::UseQuick {
    owner: owner.get_raw(),
    slot,
  }
}

#[test]
fn a_quick_slot_uses_the_first_of_its_section_with_a_use_left_until_none_is() {
  let (mut registry, mut inventory, owner, [first, second]) = holding_two_flasks();
  let apply = |inventory: &mut TestInventory, registry: &mut ObjectRegistry, command: InventoryCommand| {
    inventory.edit().apply(command, fixtures::scene(registry, &WORLD))
  };

  assert_eq!(
    apply(&mut inventory, &mut registry, set(owner, 2, Some(FLASK))),
    Ok(None)
  );

  for flask in [first, second] {
    assert_eq!(
      apply(&mut inventory, &mut registry, use_quick(owner, 2)),
      Ok(Some(ItemUseAsk { owner, item: flask }))
    );
    inventory
      .edit()
      .use_item((&mut registry, &InventoryHooks::default()), (owner, flask))
      .expect("drunk");
  }

  assert_eq!(
    apply(&mut inventory, &mut registry, use_quick(owner, 2)),
    Err(InventoryRefusal::NoneCarried)
  );
  assert_eq!(
    inventory.get().count_section(&registry, owner, FLASK),
    2,
    "kept once drunk"
  );
}

#[test]
fn refuses_a_slot_past_the_last_an_unknown_or_uneatable_section_an_empty_slot_and_a_non_owner() {
  let (mut registry, mut inventory, owner, [flask, _]) = holding_two_flasks();
  let mut apply = |command: InventoryCommand| inventory.edit().apply(command, fixtures::scene(&mut registry, &WORLD));

  assert_eq!(apply(set(owner, 5, Some(FLASK))), Err(InventoryRefusal::NoQuickSlot));
  assert_eq!(apply(set(owner, 1, Some(RIFLE))), Err(InventoryRefusal::CannotUse));
  assert_eq!(
    apply(set(owner, 1, Some("medkt"))),
    Err(InventoryRefusal::NoItem),
    "a misspelt section"
  );
  assert_eq!(
    apply(use_quick(flask, 1)),
    Err(InventoryRefusal::NoOwner),
    "a flask keeps no inventory"
  );
  assert_eq!(apply(use_quick(owner, 1)), Err(InventoryRefusal::QuickSlotEmpty));
  assert_eq!(
    apply(use_quick(owner, 0)),
    Err(InventoryRefusal::NoQuickSlot),
    "numbered from 1"
  );
  assert_eq!(apply(set(owner, 4, Some(FLASK))), Ok(None), "the last");
  assert_eq!(apply(set(owner, 4, None)), Ok(None));
  assert_eq!(
    apply(use_quick(owner, 4)),
    Err(InventoryRefusal::QuickSlotEmpty),
    "emptied"
  );
}
