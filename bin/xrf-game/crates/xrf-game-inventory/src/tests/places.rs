//! Places of slots: how many a creature has, what fills them, and what each slot's item does.

use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, ARTEFACT, BELT_SLOT, BOLT, BOLT_SLOT, BREAD, CLOSED_OUTFIT, HELMET, HELMET_SLOT, Naming, OUTFIT, OUTFIT_SLOT,
  PDA, PRIMARY_SLOT, RIFLE, SECOND_RIFLE, TestInventory, WRIST_SLOT, actor, inventory, inventory_named, item, slot,
  slot_place, stalker,
};

const WORLD: FixtureWorld = FixtureWorld {
  eye: None,
  ground: None,
};

/// Creates an owner holding an item of each of `entities`, taken in turn.
fn hold(inventory: &mut TestInventory, entities: &[&str]) -> (ObjectRegistry, ObjectId, Vec<ObjectId>) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let owner: ObjectId = actor(&mut registry);
  let items: Vec<ObjectId> = entities
    .iter()
    .map(|entity| {
      let taken: ObjectId = item(&mut registry, entity);

      inventory.edit().take(&mut registry, owner, taken).expect("taken");

      taken
    })
    .collect();

  (registry, owner, items)
}

fn list_places(inventory: &TestInventory, items: &[ObjectId]) -> Vec<Option<ItemPlace>> {
  items.iter().map(|item| inventory.get().get_place(*item)).collect()
}

#[test]
fn a_slot_of_two_places_holds_two_items_and_gives_the_first_then_the_next_to_the_hand() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("actor", PRIMARY_SLOT, 2);

  let (registry, owner, rifles) = hold(&mut inventory, &[RIFLE, SECOND_RIFLE, RIFLE]);
  let primary: Option<ItemPlace> = Some(slot_place(PRIMARY_SLOT));

  assert_eq!(
    list_places(&inventory, &rifles),
    [primary, primary, Some(ItemPlace::Pack)]
  );
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(rifles[0]));

  inventory
    .edit()
    .move_to(&registry, owner, rifles[0], ItemPlace::Pack)
    .expect("moved");
  assert_eq!(
    inventory.get().get_active_item(&registry, owner),
    Some(rifles[1]),
    "the slot stays in hand while it holds an item"
  );

  inventory
    .edit()
    .move_to(&registry, owner, rifles[1], ItemPlace::Pack)
    .expect("moved");
  assert_eq!(inventory.get().get_active_slot(owner), None);
}

#[test]
fn worn_items_grant_places_on_top_of_a_creatures_own() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("actor", BELT_SLOT, 1);

  let (registry, owner, items) = hold(
    &mut inventory,
    &[ARTEFACT, ARTEFACT, OUTFIT, ARTEFACT, ARTEFACT, ARTEFACT],
  );
  let belt: Option<ItemPlace> = Some(slot_place(BELT_SLOT));
  let pack: Option<ItemPlace> = Some(ItemPlace::Pack);

  assert_eq!(
    list_places(&inventory, &items),
    [belt, pack, Some(slot_place(OUTFIT_SLOT)), belt, belt, pack]
  );
  assert_eq!(
    inventory
      .edit()
      .move_to(&registry, owner, items[1], slot_place(BELT_SLOT)),
    Err(InventoryRefusal::SlotRefused)
  );
}

#[test]
fn more_places_than_can_be_counted_are_as_many_as_can() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("actor", BELT_SLOT, u32::MAX);

  let (_, _, items) = hold(&mut inventory, &[OUTFIT, ARTEFACT]);

  assert_eq!(inventory.get().get_place(items[1]), Some(slot_place(BELT_SLOT)));
}

#[test]
fn a_creature_without_a_slot_gets_none_from_what_it_wears() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);

  inventory.set_places("stalker", OUTFIT_SLOT, 1);

  for (entity, place) in [(OUTFIT, slot_place(OUTFIT_SLOT)), (ARTEFACT, ItemPlace::Pack)] {
    let taken: ObjectId = item(&mut registry, entity);

    assert_eq!(inventory.edit().take(&mut registry, owner, taken), Ok(Some(place)));
  }
}

#[test]
fn a_worn_item_keeps_the_slots_it_closes_empty_until_it_is_taken_off() {
  let mut inventory: TestInventory = inventory();
  let (registry, owner, items) = hold(&mut inventory, &[CLOSED_OUTFIT, HELMET]);
  let (outfit, helmet): (ObjectId, ObjectId) = (items[0], items[1]);

  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Pack));

  let put_on = |inventory: &mut TestInventory| {
    inventory
      .edit()
      .move_to(&registry, owner, helmet, slot_place(HELMET_SLOT))
  };

  assert_eq!(put_on(&mut inventory), Err(InventoryRefusal::SlotRefused));
  inventory
    .edit()
    .move_to(&registry, owner, outfit, ItemPlace::Pack)
    .expect("taken off");
  assert_eq!(put_on(&mut inventory), Ok(()));
}

#[test]
fn a_slot_closed_while_in_hand_empties_the_hand() {
  let mut inventory: TestInventory = inventory();

  inventory.edit_item(CLOSED_OUTFIT, |outfit| {
    outfit.closes = vec![DefinitionReference::parse(PRIMARY_SLOT).expect("a name")];
  });

  let (registry, owner, items) = hold(&mut inventory, &[RIFLE, CLOSED_OUTFIT]);

  assert_eq!(
    list_places(&inventory, &items),
    [Some(ItemPlace::Pack), Some(slot_place(OUTFIT_SLOT))]
  );
  assert_eq!(inventory.get().get_active_slot(owner), None);
  assert_eq!(inventory.get().get_active_item(&registry, owner), None);
}

#[test]
fn a_dropped_item_leaves_the_hand_to_the_next_of_its_slot() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("actor", PRIMARY_SLOT, 2);

  let (mut registry, owner, rifles) = hold(&mut inventory, &[RIFLE, SECOND_RIFLE]);

  for left in [Some(rifles[1]), None] {
    inventory
      .edit()
      .apply(
        owner,
        InventoryCommand::DropActive,
        fixtures::scene(&mut registry, &WORLD),
      )
      .expect("dropped");
    assert_eq!(inventory.get().get_active_item(&registry, owner), left);
  }
}

#[test]
fn an_item_never_moves_by_a_place_it_grants_itself() {
  let mut inventory: TestInventory = inventory();

  inventory.edit_item(OUTFIT, |outfit| {
    outfit
      .equip_types
      .push(DefinitionReference::parse(BELT_SLOT).expect("a name"));
  });

  let (registry, owner, items) = hold(&mut inventory, &[OUTFIT]);

  assert_eq!(
    inventory
      .edit()
      .move_to(&registry, owner, items[0], slot_place(BELT_SLOT)),
    Err(InventoryRefusal::SlotRefused)
  );
}

#[test]
fn an_item_is_worn_or_in_hand_only_where_its_slot_says_so() {
  let mut inventory: TestInventory = inventory();
  let (registry, owner, items) = hold(&mut inventory, &[RIFLE, BOLT, PDA, BREAD]);

  assert!(inventory.get().list_worn(&registry, owner).is_empty());
  assert_eq!(
    inventory.edit().activate(&registry, owner, Some(slot(WRIST_SLOT))),
    Err(InventoryRefusal::CannotActivate)
  );
  assert_eq!(
    inventory
      .get()
      .list(&registry, owner)
      .iter()
      .map(|(item, _)| *item)
      .collect::<Vec<ObjectId>>(),
    items,
    "in the order of the slots"
  );
}

#[test]
fn refuses_a_command_for_a_slot_that_nothing_declares() {
  let mut inventory: TestInventory = inventory();
  let (mut registry, owner, rifles) = hold(&mut inventory, &[RIFLE]);

  for command in [
    InventoryCommand::Move {
      item: rifles[0].get_raw(),
      slot: Some(String::from("primry")),
    },
    InventoryCommand::Activate {
      slot: Some(String::from("primry")),
    },
  ] {
    assert_eq!(
      inventory
        .edit()
        .apply(owner, command, fixtures::scene(&mut registry, &WORLD)),
      Err(InventoryRefusal::NoSlot)
    );
  }
}

/// Plays the same moves in a game whose slots `naming` names, and returns the place of every item and the slot in hand
/// after each, by name.
fn play(naming: Naming) -> Vec<(Vec<String>, Option<String>)> {
  let mut inventory: TestInventory = inventory_named(naming);
  let (mut registry, owner, items) = hold(
    &mut inventory,
    &[HELMET, RIFLE, OUTFIT, ARTEFACT, CLOSED_OUTFIT, BOLT, SECOND_RIFLE, PDA],
  );
  let move_item = |index: usize, slot: Option<&str>| InventoryCommand::Move {
    item: items[index].get_raw(),
    slot: slot.map(naming),
  };
  let activate = |slot: Option<&str>| InventoryCommand::Activate { slot: slot.map(naming) };

  [
    activate(Some(BOLT_SLOT)),
    move_item(2, None),
    move_item(4, Some(OUTFIT_SLOT)),
    move_item(1, None),
    move_item(6, Some(PRIMARY_SLOT)),
    activate(None),
    activate(Some(PRIMARY_SLOT)),
    move_item(6, None),
  ]
  .into_iter()
  .map(|command| {
    inventory
      .edit()
      .apply(owner, command, fixtures::scene(&mut registry, &WORLD))
      .expect("applied");

    let read: Inventory<'_> = inventory.get();

    (
      items
        .iter()
        .filter_map(|item| read.get_place_name(*item).map(String::from))
        .collect(),
      read.get_active_slot_name(owner).map(String::from),
    )
  })
  .collect()
}

#[test]
fn slots_of_any_other_names_work_alike() {
  let rename: Naming = |name| format!("mod_{name}_2");
  let played: Vec<(Vec<String>, Option<String>)> = play(str::to_owned);
  let renamed: Vec<(Vec<String>, Option<String>)> = played
    .iter()
    .map(|(places, hand)| {
      let places: Vec<String> = places
        .iter()
        .map(|place| {
          if place == ItemPlace::PACK {
            place.clone()
          } else {
            rename(place)
          }
        })
        .collect();

      (places, hand.as_deref().map(rename))
    })
    .collect();

  assert_eq!(play(rename), renamed);
  assert_eq!(
    played
      .iter()
      .map(|(_, hand)| hand.as_deref())
      .collect::<Vec<Option<&str>>>(),
    [
      Some(BOLT_SLOT),
      Some(BOLT_SLOT),
      Some(BOLT_SLOT),
      Some(BOLT_SLOT),
      Some(BOLT_SLOT),
      None,
      Some(PRIMARY_SLOT),
      None
    ]
  );
  assert_eq!(
    (played[0].0[0].as_str(), played[2].0[0].as_str()),
    (HELMET_SLOT, ItemPlace::PACK),
    "the second outfit closes the helmet's slot"
  );
}
