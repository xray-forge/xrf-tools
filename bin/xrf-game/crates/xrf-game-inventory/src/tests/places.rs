//! Places of slots: how many a creature has, what fills them, and what each slot's item does.

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::place::item_place::ItemPlace;
use crate::slot::slot_id::SlotId;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, ARTEFACT, BELT_SLOT, BOLT, BOLT_SLOT, BREAD, CLOSED_OUTFIT, HELMET, HELMET_SLOT, Naming, OUTFIT, OUTFIT_SLOT,
  PDA, PRIMARY_SLOT, RIFLE, SECOND_RIFLE, SIDEARM_SLOT, TestInventory, WRIST_SLOT, actor, inventory, inventory_named,
  item, slot, slot_place, stalker,
};

const WORLD: FixtureWorld = FixtureWorld { eye: None };

/// Creates an owner holding an item of each of `entities`, taken in turn.
fn hold(inventory: &mut TestInventory, entities: &[&str]) -> (ObjectRegistry, ObjectId, Vec<ObjectId>) {
  hold_by(actor, inventory, entities)
}

/// Creates an owner with `create`, holding an item of each of `entities`, taken in turn.
fn hold_by(
  create: fn(&mut ObjectRegistry) -> ObjectId,
  inventory: &mut TestInventory,
  entities: &[&str],
) -> (ObjectRegistry, ObjectId, Vec<ObjectId>) {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let owner: ObjectId = create(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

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

  let (mut registry, owner, rifles) = hold(&mut inventory, &[RIFLE, SECOND_RIFLE, RIFLE]);
  let primary: Option<ItemPlace> = Some(slot_place(PRIMARY_SLOT));

  assert_eq!(
    list_places(&inventory, &rifles),
    [primary, primary, Some(ItemPlace::Pack)]
  );
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(rifles[0]));

  inventory
    .edit()
    .move_to(&mut registry, owner, rifles[0], ItemPlace::Pack)
    .expect("moved");
  assert_eq!(
    inventory.get().get_active_item(&registry, owner),
    Some(rifles[1]),
    "the slot stays in hand while it holds an item"
  );

  inventory
    .edit()
    .move_to(&mut registry, owner, rifles[1], ItemPlace::Pack)
    .expect("moved");
  assert_eq!(inventory.get().get_active_slot(owner), None);
}

#[test]
fn worn_items_grant_places_on_top_of_a_creatures_own() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("actor", BELT_SLOT, 1);

  let (mut registry, owner, items) = hold(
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
      .move_to(&mut registry, owner, items[1], slot_place(BELT_SLOT)),
    Err(InventoryRefusal::SlotRefused)
  );
}

/// Holds two artefacts on the belt by `OUTFIT` and `CLOSED_OUTFIT` in the pack, which grants one place instead.
fn hold_belt(inventory: &mut TestInventory) -> (ObjectRegistry, ObjectId, Vec<ObjectId>) {
  inventory.edit_item(CLOSED_OUTFIT, |outfit| {
    outfit.grants = BTreeMap::from([(String::from(BELT_SLOT), 1)]).into();
  });

  hold(inventory, &[OUTFIT, ARTEFACT, ARTEFACT, CLOSED_OUTFIT])
}

#[test]
fn an_outfit_put_on_over_another_leaves_on_the_belt_what_it_has_room_for() {
  let mut inventory: TestInventory = inventory();
  let (mut registry, owner, items) = hold_belt(&mut inventory);
  let belt: Option<ItemPlace> = Some(slot_place(BELT_SLOT));
  let (worn, pack): (Option<ItemPlace>, Option<ItemPlace>) = (Some(slot_place(OUTFIT_SLOT)), Some(ItemPlace::Pack));

  assert_eq!(list_places(&inventory, &items), [worn, belt, belt, pack]);

  inventory
    .edit()
    .move_to(&mut registry, owner, items[3], slot_place(OUTFIT_SLOT))
    .expect("swapped");
  assert_eq!(
    list_places(&inventory, &items),
    [pack, belt, pack, worn],
    "the newest artefact goes"
  );

  inventory
    .edit()
    .move_to(&mut registry, owner, items[3], ItemPlace::Pack)
    .expect("taken off");
  assert_eq!(list_places(&inventory, &items), [pack; 4]);
  assert_eq!(inventory.get().get_max_weight(&registry, owner), 35.0);
}

#[test]
fn whatever_takes_an_outfit_away_empties_the_belt_it_gave() {
  let take_off: [fn(&mut TestInventory, &mut ObjectRegistry, ObjectId, ObjectId); 3] = [
    |inventory, registry, owner, outfit| {
      inventory
        .edit()
        .apply(
          owner,
          InventoryCommand::Drop { item: outfit.get_raw() },
          fixtures::scene(registry, &WORLD),
        )
        .expect("dropped");
    },
    |inventory, registry, _, outfit| {
      registry.release(outfit);

      let lifecycle: ObjectLifecycle = registry.take_lifecycle();

      inventory.stores.forget(&lifecycle);
      inventory.edit().settle_released(registry, &lifecycle);
    },
    // As a load by definitions whose outfit grants nothing any more.
    |inventory, registry, _, _| {
      inventory.edit_item(OUTFIT, |outfit| outfit.grants = BTreeMap::new().into());
      assert_eq!(
        inventory.edit().reconcile(registry),
        ["2 held items go to the pack, as their slots have no place for them"]
      );
    },
  ];

  for take_off in take_off {
    let mut inventory: TestInventory = inventory();
    let (mut registry, owner, items) = hold_belt(&mut inventory);

    take_off(&mut inventory, &mut registry, owner, items[0]);
    assert_eq!(
      list_places(&inventory, &items[1..3]),
      [Some(ItemPlace::Pack), Some(ItemPlace::Pack)]
    );
  }
}

#[test]
fn a_load_puts_an_outfit_whose_slot_is_gone_back_on_before_it_counts_the_belt() {
  let mut inventory: TestInventory = inventory();
  let (registry, owner, items) = hold(&mut inventory, &[HELMET, OUTFIT, ARTEFACT, ARTEFACT]);
  let places: Vec<Option<ItemPlace>> = list_places(&inventory, &items);

  for item in &items[..2] {
    inventory.stores.places.remove(*item);
  }

  assert_eq!(
    inventory.edit().reconcile(&registry),
    ["2 held items are placed again, as nothing declares the slots they were in"]
  );
  assert_eq!(list_places(&inventory, &items), places);
  assert_eq!(inventory.get().get_max_weight(&registry, owner), 35.0 + 14.0);
}

#[test]
fn an_offline_owner_is_settled_as_it_comes_online() {
  let mut inventory: TestInventory = inventory();
  let (mut registry, owner, items) = hold(&mut inventory, &[OUTFIT, ARTEFACT, ARTEFACT]);

  registry.take_offline(owner);
  inventory.edit_item(OUTFIT, |outfit| {
    outfit.grants = BTreeMap::from([(String::from(BELT_SLOT), 1)]).into();
  });
  assert!(inventory.edit().reconcile(&registry).is_empty());

  registry.bring_online(owner, 8);

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  inventory.edit().place_online(&registry, &lifecycle);
  assert_eq!(
    list_places(&inventory, &items[1..]),
    [Some(slot_place(BELT_SLOT)), Some(ItemPlace::Pack)]
  );
}

#[test]
fn an_item_that_loses_its_place_takes_along_what_it_made_room_for() {
  let mut inventory: TestInventory = inventory();

  inventory.edit_item(ARTEFACT, |artefact| {
    artefact.grants = BTreeMap::from([(String::from(PRIMARY_SLOT), 1)]).into();
  });

  let (mut registry, owner, items) = hold(&mut inventory, &[OUTFIT, ARTEFACT, RIFLE, SECOND_RIFLE]);
  let primary: Option<ItemPlace> = Some(slot_place(PRIMARY_SLOT));

  assert_eq!(list_places(&inventory, &items[2..]), [primary, primary]);

  // The slot of the rifles comes before the belt, which is emptied first.
  inventory
    .edit()
    .move_to(&mut registry, owner, items[0], ItemPlace::Pack)
    .expect("taken off");
  assert_eq!(
    list_places(&inventory, &items[1..]),
    [Some(ItemPlace::Pack), primary, Some(ItemPlace::Pack)]
  );
}

#[test]
fn an_item_swaps_out_of_another_slot_of_its_owner_and_leaves_it_empty() {
  let mut inventory: TestInventory = inventory();

  for rifle in [RIFLE, SECOND_RIFLE] {
    inventory.edit_item(rifle, |rifle| {
      rifle
        .equip_types
        .push(DefinitionReference::parse(SIDEARM_SLOT).expect("a name"));
    });
  }

  let (mut registry, owner, rifles) = hold(&mut inventory, &[RIFLE, SECOND_RIFLE]);
  let filled: BTreeSet<Option<ItemPlace>> = list_places(&inventory, &rifles).into_iter().collect();
  let sidearm: ItemPlace = slot_place(SIDEARM_SLOT);

  assert_eq!(filled, BTreeSet::from([Some(slot_place(PRIMARY_SLOT)), Some(sidearm)]));

  let moved: usize = usize::from(inventory.get().get_place(rifles[0]) == Some(sidearm));

  inventory
    .edit()
    .move_to(&mut registry, owner, rifles[moved], sidearm)
    .expect("swapped");
  assert_eq!(inventory.get().get_place(rifles[moved]), Some(sidearm));
  assert_eq!(inventory.get().get_place(rifles[1 - moved]), Some(ItemPlace::Pack));
  assert_eq!(
    inventory.get().get_slot_item(&registry, owner, slot(PRIMARY_SLOT)),
    None
  );
  assert_ne!(inventory.get().get_active_slot(owner), Some(slot(PRIMARY_SLOT)));
}

#[test]
fn an_item_moved_to_a_full_slot_of_one_place_takes_it_and_the_hand() {
  let mut inventory: TestInventory = inventory();
  let (mut registry, owner, rifles) = hold(&mut inventory, &[RIFLE, SECOND_RIFLE]);

  inventory
    .edit()
    .move_to(&mut registry, owner, rifles[1], slot_place(PRIMARY_SLOT))
    .expect("swapped");

  assert_eq!(
    list_places(&inventory, &rifles),
    [Some(ItemPlace::Pack), Some(slot_place(PRIMARY_SLOT))]
  );
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(rifles[1]));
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
  let (mut registry, owner, items) = hold(&mut inventory, &[CLOSED_OUTFIT, HELMET]);
  let (outfit, helmet): (ObjectId, ObjectId) = (items[0], items[1]);

  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Pack));

  let put_on = |inventory: &mut TestInventory, registry: &mut ObjectRegistry| {
    inventory
      .edit()
      .move_to(registry, owner, helmet, slot_place(HELMET_SLOT))
  };

  assert_eq!(
    put_on(&mut inventory, &mut registry),
    Err(InventoryRefusal::SlotRefused)
  );
  inventory
    .edit()
    .move_to(&mut registry, owner, outfit, ItemPlace::Pack)
    .expect("taken off");
  assert_eq!(put_on(&mut inventory, &mut registry), Ok(()));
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

  let (mut registry, owner, items) = hold(&mut inventory, &[OUTFIT]);

  assert_eq!(
    inventory
      .edit()
      .move_to(&mut registry, owner, items[0], slot_place(BELT_SLOT)),
    Err(InventoryRefusal::SlotRefused)
  );
}

#[test]
fn an_item_is_worn_or_in_hand_only_where_its_slot_says_so() {
  let mut inventory: TestInventory = inventory();
  let (registry, owner, items) = hold(&mut inventory, &[RIFLE, BOLT, PDA, BREAD]);

  assert!(inventory.get().list_worn(&registry, owner).is_empty());
  assert_eq!(
    inventory.edit().activate(&registry, owner, &[slot(WRIST_SLOT)]),
    Err(InventoryRefusal::CannotActivate)
  );
  assert_eq!(
    inventory
      .get()
      .list_ready(&registry, owner)
      .iter()
      .map(|(item, _)| *item)
      .collect::<Vec<ObjectId>>(),
    items,
    "in the order of the slots"
  );
}

#[test]
fn activate_goes_on_to_the_next_of_several_slots_that_holds_an_item() {
  let mut inventory: TestInventory = inventory();
  let (registry, owner, _) = hold(&mut inventory, &[RIFLE, BOLT]);
  let [sidearm, primary, bolt] = [SIDEARM_SLOT, PRIMARY_SLOT, BOLT_SLOT].map(slot);
  let mut activate = |slots: &[SlotId]| {
    inventory
      .edit()
      .activate(&registry, owner, slots)
      .expect("one holds an item")
  };

  activate(&[]);
  assert_eq!(
    activate(&[sidearm, primary, bolt]),
    Some(primary),
    "the first that is filled"
  );
  assert_eq!(activate(&[sidearm, primary, bolt]), Some(bolt));
  assert_eq!(activate(&[sidearm, primary, bolt]), Some(primary), "round again");
  assert_eq!(activate(&[primary, sidearm]), None, "no other holds one");
  activate(&[bolt]);
  assert_eq!(
    activate(&[primary, sidearm]),
    Some(primary),
    "from a slot of none of them"
  );
  activate(&[bolt]);
  assert_eq!(
    inventory.edit().activate(&registry, owner, &[sidearm]),
    Err(InventoryRefusal::CannotActivate)
  );
  assert_eq!(
    inventory.get().get_active_slot(owner),
    Some(bolt),
    "a refusal leaves the item in hand"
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
      slots: vec![String::from("primry")],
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
  let activate = |slot: Option<&str>| InventoryCommand::Activate {
    slots: slot.map(naming).into_iter().collect(),
  };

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

/// Creates a slot of bolts that is refilled, which artefacts fill too.
fn refilled() -> TestInventory {
  let mut inventory: TestInventory = inventory();

  inventory.edit_slot(BOLT_SLOT, |slot| slot.is_refilled = true);
  inventory.edit_item(ARTEFACT, |artefact| {
    artefact.equip_types = vec![DefinitionReference::parse(BOLT_SLOT).expect("a name")];
  });

  inventory
}

/// Has `owner` drop `item` where it stands.
fn drop(inventory: &mut TestInventory, registry: &mut ObjectRegistry, owner: ObjectId, item: ObjectId) {
  let place: ObjectPlace = registry.get_place(owner).expect("a place");

  inventory
    .edit()
    .drop_item(registry, owner, item, place)
    .expect("dropped");
}

#[test]
fn a_refilled_slot_takes_the_next_of_the_same_entity_then_any_that_fills_it_and_keeps_it_in_hand() {
  let mut inventory: TestInventory = refilled();
  let (mut registry, owner, items) = hold(&mut inventory, &[BOLT, ARTEFACT, BOLT, BREAD]);

  for next in [Some(items[2]), Some(items[1]), None] {
    let held: ObjectId = inventory.get().get_active_item(&registry, owner).expect("in hand");

    drop(&mut inventory, &mut registry, owner, held);
    assert_eq!(inventory.get().get_active_item(&registry, owner), next);
  }

  assert_eq!(inventory.get().get_active_slot(owner), None);
  assert_eq!(inventory.get().get_place(items[3]), Some(ItemPlace::Pack));
}

#[test]
fn a_refilled_slot_of_several_places_has_the_next_item_in_hand_before_the_others() {
  let mut inventory: TestInventory = refilled();

  inventory.set_places("actor", BOLT_SLOT, 2);

  let (mut registry, owner, items) = hold(&mut inventory, &[BOLT, ARTEFACT, BOLT]);
  let bolts: Option<ItemPlace> = Some(slot_place(BOLT_SLOT));

  assert_eq!(list_places(&inventory, &items), [bolts, bolts, Some(ItemPlace::Pack)]);
  drop(&mut inventory, &mut registry, owner, items[0]);
  assert_eq!(list_places(&inventory, &items[1..]), [bolts, bolts]);
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[2]));
}

#[test]
fn a_slot_is_refilled_as_its_item_is_used_up() {
  let mut inventory: TestInventory = inventory();

  inventory.edit_slot(WRIST_SLOT, |slot| slot.is_refilled = true);
  inventory.edit_item(BREAD, |bread| {
    bread.equip_types = vec![DefinitionReference::parse(WRIST_SLOT).expect("a name")];
  });

  let (mut registry, owner, breads) = hold(&mut inventory, &[BREAD, BREAD]);

  for _ in 0..2 {
    inventory
      .edit()
      .use_item(&mut registry, &fixtures::HOOKS, owner, breads[0])
      .expect("eaten");
  }

  assert_eq!(list_places(&inventory, &breads), [None, Some(slot_place(WRIST_SLOT))]);
}

#[test]
fn an_item_used_up_in_hand_is_followed_by_the_next_of_its_slot_then_by_what_was_held_before() {
  let mut inventory: TestInventory = refilled();
  let (mut registry, owner, items) = hold(&mut inventory, &[RIFLE, BOLT, BOLT]);

  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[0]));
  inventory
    .edit()
    .activate(&registry, owner, &[slot(BOLT_SLOT)])
    .expect("taken in hand");

  let get_held =
    |inventory: &TestInventory, registry: &ObjectRegistry| inventory.get().get_active_item(registry, owner);

  assert_eq!(get_held(&inventory, &registry), Some(items[1]));
  inventory.edit().use_up(&mut registry, items[1]);
  assert_eq!(get_held(&inventory, &registry), Some(items[2]), "the next bolt");
  inventory.edit().use_up(&mut registry, items[2]);
  assert_eq!(get_held(&inventory, &registry), Some(items[0]), "the rifle held before");
  assert_eq!(registry.get_children(owner), [items[0]]);
}

#[test]
fn an_item_used_up_brings_back_what_was_put_away_last_though_the_hand_was_empty_between() {
  let mut inventory: TestInventory = refilled();
  let (mut registry, owner, items) = hold(&mut inventory, &[RIFLE, BOLT]);

  for slots in [&[slot(BOLT_SLOT)][..], &[slot(PRIMARY_SLOT)], &[], &[slot(BOLT_SLOT)]] {
    inventory.edit().activate(&registry, owner, slots).expect("activated");
  }

  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[1]));
  inventory.edit().use_up(&mut registry, items[1]);
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[0]));
}

#[test]
fn a_slot_is_not_refilled_as_its_item_is_moved_away_nor_when_its_owner_is_dead() {
  let mut inventory: TestInventory = refilled();
  let (mut registry, owner, items) = hold_by(stalker, &mut inventory, &[BOLT, BOLT, BOLT]);

  inventory
    .edit()
    .move_to(&mut registry, owner, items[0], ItemPlace::Pack)
    .expect("put away");
  assert_eq!(list_places(&inventory, &items), [Some(ItemPlace::Pack); 3]);

  drop(&mut inventory, &mut registry, owner, items[0]);
  assert_eq!(list_places(&inventory, &items[1..]), [Some(ItemPlace::Pack); 2]);

  inventory
    .edit()
    .move_to(&mut registry, owner, items[1], slot_place(BOLT_SLOT))
    .expect("moved back");
  registry.set_creature(owner, ObjectCreature { health: 0.0 });
  drop(&mut inventory, &mut registry, owner, items[1]);
  assert_eq!(inventory.get().get_place(items[2]), Some(ItemPlace::Pack));
}

#[test]
fn equipping_an_item_puts_it_in_its_slot_and_in_hand() {
  let mut inventory: TestInventory = inventory();
  let (mut registry, owner, items) = hold_by(stalker, &mut inventory, &[RIFLE, SECOND_RIFLE, BOLT, BREAD]);
  let pack: Option<ItemPlace> = Some(ItemPlace::Pack);
  let primary: Option<ItemPlace> = Some(slot_place(PRIMARY_SLOT));

  assert_eq!(
    inventory.get().get_active_slot(owner),
    None,
    "a stalker draws nothing by itself"
  );

  // One in its slot, one that takes the place of another, and the same again, which stays in hand.
  for (equipped, places) in [
    (items[0], [primary, pack]),
    (items[1], [pack, primary]),
    (items[1], [pack, primary]),
    (items[2], [pack, primary]),
  ] {
    inventory.edit().equip(&registry, owner, equipped).expect("equipped");
    assert_eq!(inventory.get().get_active_item(&registry, owner), Some(equipped));
    assert_eq!(list_places(&inventory, &items[..2]), places);
  }

  let lying: ObjectId = item(&mut registry, RIFLE);

  assert_eq!(
    inventory.edit().equip(&registry, owner, items[3]),
    Err(InventoryRefusal::SlotRefused)
  );
  assert_eq!(
    inventory.edit().equip(&registry, owner, lying),
    Err(InventoryRefusal::NotHeld)
  );
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[2]));
}

#[test]
fn equipping_one_of_several_items_of_a_slot_puts_that_one_in_hand() {
  let mut inventory: TestInventory = inventory();

  inventory.set_places("stalker", PRIMARY_SLOT, 2);

  let (registry, owner, rifles) = hold_by(stalker, &mut inventory, &[RIFLE, SECOND_RIFLE]);

  for rifle in [rifles[1], rifles[0]] {
    inventory.edit().equip(&registry, owner, rifle).expect("equipped");
    assert_eq!(inventory.get().get_active_item(&registry, owner), Some(rifle));
    assert_eq!(list_places(&inventory, &rifles), [Some(slot_place(PRIMARY_SLOT)); 2]);
  }
}
