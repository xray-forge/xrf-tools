//! Items with room for others: a bag with a pouch and a container, and a plate carrier with a slot alone.

use std::sync::{Arc, Mutex};

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, ModifierOperation};
use xrf_game_objects::{EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_container::ItemContainer;
use crate::item::item_place::ItemPlace;
use crate::quick::quick_slot_change::QuickSlotChange;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, AMMO, ARTEFACT, BACKPACK, BELT_SLOT, BREAD, FLASK, HELMET, OUTFIT, OUTFIT_SLOT, PLATE_SLOT, POUCH_SLOT, RIFLE,
  STATUE, TestInventory, WRIST_SLOT, actor, create, inventory, item, refer, slot, slot_place, stalker,
};

const BLIND: FixtureWorld = FixtureWorld {
  eye: None,
  ground: None,
};

/// An owner and the inventories of a game where the backpack is a bag: a pouch of one place for bread or a flask, and
/// room for 2 kg. The outfit has a slot for a plate, which the helmet fits.
struct Holders {
  registry: ObjectRegistry,
  inventory: TestInventory,
  owner: ObjectId,
}

impl Holders {
  fn new() -> Self {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let owner: ObjectId = actor(&mut registry);

    registry.set_creature(owner, ObjectCreature { health: 1.0 });
    inventory.edit_item(BACKPACK, |bag| {
      bag.slots = BTreeMap::from([(String::from(POUCH_SLOT), 1)]).into();
      bag.container = Some(ItemContainer { max_weight: 2.0 });
    });
    inventory.edit_item(OUTFIT, |outfit| {
      outfit.slots = BTreeMap::from([(String::from(PLATE_SLOT), 1)]).into();
    });

    for entity in [BREAD, FLASK] {
      inventory.edit_item(entity, |food| food.equip_types = refer(POUCH_SLOT));
    }

    inventory.edit_item(HELMET, |plate| {
      plate.equip_types = refer(PLATE_SLOT);
      plate.gear.modifiers = vec![AttributeModifierDefinition {
        attribute: AttributeName::new("carry_weight"),
        operation: ModifierOperation::Add,
        magnitude: 7.0,
      }];
    });

    Self {
      registry,
      inventory,
      owner,
    }
  }

  /// Creates an item of `entity` that the owner takes.
  fn take(&mut self, entity: &str) -> ObjectId {
    let taken: ObjectId = item(&mut self.registry, entity);

    self
      .inventory
      .edit()
      .take(&mut self.registry, self.owner, taken)
      .expect("taken");

    taken
  }

  fn put(&mut self, holder: ObjectId, item: ObjectId) -> Result<(), InventoryRefusal> {
    self.apply(InventoryCommand::Put {
      holder: holder.get_raw(),
      item: item.get_raw(),
    })
  }

  fn apply(&mut self, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    self
      .inventory
      .edit()
      .apply(self.owner, command, fixtures::scene(&mut self.registry, &BLIND))
      .map(|_| ())
  }

  fn check(&self, holder: ObjectId, world: &FixtureWorld) -> Result<SearchedHolder, InventoryRefusal> {
    self.read().check_search(
      &self.registry,
      world,
      HolderSearch {
        owner: self.owner,
        holder,
      },
    )
  }

  fn read(&self) -> Inventory<'_> {
    self.inventory.get()
  }

  fn list_ready(&self) -> Vec<(ObjectId, ItemPlace)> {
    self.read().list_ready(&self.registry, self.owner)
  }

  fn get_max_weight(&self) -> f32 {
    self.read().get_max_weight(&self.registry, self.owner)
  }

  fn create_box(&mut self, row: ObjectBox) -> ObjectId {
    let holder: ObjectId = create(&mut self.registry, "inventory_box");

    self.registry.set_box(holder, row);
    self.registry.bring_online(holder, 0);

    holder
  }
}

#[test]
fn a_bag_fills_its_pouch_first_and_what_is_there_is_ready_while_the_rest_is_not() {
  let mut game: Holders = Holders::new();
  let [bag, first, second, ammo] = [BACKPACK, BREAD, BREAD, AMMO].map(|entity| game.take(entity));

  for item in [first, second, ammo] {
    assert_eq!(game.put(bag, item), Ok(()));
  }

  assert_eq!(game.registry.get_children(bag), [first, second, ammo]);
  assert_eq!(game.read().get_place(first), Some(slot_place(POUCH_SLOT)));
  assert_eq!(game.read().get_place(second), None, "loose, as the pouch is full");
  assert_eq!(game.put(bag, first), Err(InventoryRefusal::AlreadyThere));
  assert_eq!(
    game.list_ready(),
    [
      (bag, slot_place(fixtures::BACKPACK_SLOT)),
      (first, slot_place(POUCH_SLOT))
    ]
  );

  // The quick slot finds the bread of the pouch, and counts it alone.
  let bread: EntityName = EntityName::new(BREAD);

  game
    .inventory
    .edit()
    .set_quick(
      &game.registry,
      game.owner,
      QuickSlotChange {
        slot: 1,
        entity: Some(bread.clone()),
      },
    )
    .expect("set");
  assert_eq!(game.read().find_quick_item(&game.registry, game.owner, 1), Ok(first));
  assert_eq!(game.read().count_items(&game.registry, game.owner, &bread), 1);

  // The bag keeps it all as it is dropped, and "take all" of the bag takes out both.
  game
    .apply(InventoryCommand::Drop { item: bag.get_raw() })
    .expect("dropped");
  assert_eq!(game.read().get_place(first), Some(slot_place(POUCH_SLOT)));
  assert_eq!(game.apply(InventoryCommand::TakeAll { holder: bag.get_raw() }), Ok(()));
  assert_eq!(game.registry.get_children(game.owner), [first, second, ammo]);
  assert_eq!(game.read().get_place(first), Some(ItemPlace::Pack));
}

#[test]
fn a_bag_refuses_what_is_too_heavy_for_it_or_for_the_one_it_is_in_and_itself() {
  let mut game: Holders = Holders::new();
  let [outer, inner, outfit, rifle, flask, bread, ammo, plate] =
    [BACKPACK, BACKPACK, OUTFIT, RIFLE, FLASK, BREAD, AMMO, HELMET].map(|entity| game.take(entity));

  assert_eq!(game.put(outer, rifle), Err(InventoryRefusal::TooHeavy));
  assert_eq!(game.put(outer, outer), Err(InventoryRefusal::InsideItself));
  assert_eq!(
    game.put(outfit, ammo),
    Err(InventoryRefusal::SlotRefused),
    "it has a slot for a plate alone"
  );
  assert_eq!(
    game.put(rifle, ammo),
    Err(InventoryRefusal::NotSearchable),
    "it holds nothing"
  );

  // The inner bag weighs 1 kg, so 1 kg is left in the outer one, whatever the inner has room for.
  assert_eq!(game.put(outer, inner), Ok(()));
  assert_eq!(game.put(inner, outer), Err(InventoryRefusal::InsideItself));
  assert_eq!(game.put(inner, flask), Ok(()));
  assert_eq!(game.put(inner, bread), Ok(()));
  assert_eq!(game.put(inner, ammo), Err(InventoryRefusal::TooHeavy));
  assert_eq!(game.put(inner, plate), Err(InventoryRefusal::TooHeavy));

  // A move from the inner bag to the outer adds nothing to the outer, and its pouch is free.
  assert_eq!(game.put(outer, bread), Ok(()));
  assert_eq!(game.read().get_place(bread), Some(slot_place(POUCH_SLOT)));
  assert!((game.read().get_loose_weight(&game.registry, outer) - 1.5).abs() < 1e-6);
  assert_eq!(game.put(inner, ammo), Ok(()), "0.2 kg are left of the outer one");
}

#[test]
fn a_bag_holds_as_many_of_a_weight_as_its_limit_says() {
  let mut game: Holders = Holders::new();

  game.inventory.edit_item(AMMO, |ammo| ammo.weight = 0.1);

  let bag: ObjectId = game.take(BACKPACK);
  let boxes: [ObjectId; 21] = [(); 21].map(|()| game.take(AMMO));
  let put: Vec<Result<(), InventoryRefusal>> = boxes.map(|item| game.put(bag, item)).to_vec();

  assert_eq!(put[..20], [Ok(()); 20], "twenty of 0.1 kg in 2 kg");
  assert_eq!(put[20], Err(InventoryRefusal::TooHeavy));
}

#[test]
fn what_is_in_an_item_that_lost_its_room_can_still_be_taken_out() {
  let mut game: Holders = Holders::new();
  let [bag, bread, ammo] = [BACKPACK, BREAD, AMMO].map(|entity| game.take(entity));

  assert_eq!(game.put(bag, bread), Ok(()));
  game.inventory.edit_item(BACKPACK, |bag| {
    bag.slots = BTreeMap::new().into();
    bag.container = None;
  });

  assert_eq!(game.put(bag, ammo), Err(InventoryRefusal::SlotRefused));
  assert_eq!(game.apply(InventoryCommand::TakeAll { holder: bag.get_raw() }), Ok(()));
  assert_eq!(game.registry.get_parent(bread), Some(game.owner));
  assert_eq!(
    game.check(bag, &BLIND),
    Err(InventoryRefusal::NotSearchable),
    "empty, it holds nothing any more"
  );
}

#[test]
fn a_bag_with_an_item_that_nobody_may_take_is_not_taken_either() {
  let mut game: Holders = Holders::new();
  let [bag, fixed] = [BACKPACK, STATUE].map(|entity| item(&mut game.registry, entity));

  assert!(game.registry.transfer(fixed, Some(bag), 0));
  assert_eq!(
    game.apply(InventoryCommand::Take { item: bag.get_raw() }),
    Err(InventoryRefusal::CannotTake)
  );
}

#[test]
fn a_move_out_of_a_carrier_that_costs_the_place_it_goes_to_ends_in_the_pack() {
  let mut game: Holders = Holders::new();

  // The plate gives the belt's only place, and the artefact there the place that the plate goes to.
  game
    .inventory
    .edit_item(OUTFIT, |outfit| outfit.grants = BTreeMap::new().into());
  game.inventory.edit_item(HELMET, |plate| {
    plate.equip_types = [PLATE_SLOT, WRIST_SLOT].into_iter().flat_map(refer).collect();
    plate.grants = BTreeMap::from([(String::from(BELT_SLOT), 1)]).into();
  });
  game.inventory.edit_item(ARTEFACT, |artefact| {
    artefact.grants = BTreeMap::from([(String::from(WRIST_SLOT), 1)]).into();
  });
  game.inventory.set_places("actor", WRIST_SLOT, 0);

  let [outfit, plate, artefact] = [OUTFIT, HELMET, ARTEFACT].map(|entity| game.take(entity));

  assert_eq!(game.put(outfit, plate), Ok(()));
  assert_eq!(
    game.apply(InventoryCommand::Move {
      item: artefact.get_raw(),
      slot: Some(String::from(BELT_SLOT)),
    }),
    Ok(())
  );
  assert_eq!(
    game.apply(InventoryCommand::Move {
      item: plate.get_raw(),
      slot: Some(String::from(WRIST_SLOT)),
    }),
    Ok(())
  );
  assert_eq!(
    [plate, artefact].map(|item| game.read().get_place(item)),
    [Some(ItemPlace::Pack); 2],
    "neither is left without a place"
  );
}

#[test]
fn what_is_fitted_in_an_item_is_in_its_slots_and_in_theirs() {
  let mut game: Holders = Holders::new();

  game.inventory.edit_item(HELMET, |plate| {
    plate.slots = BTreeMap::from([(String::from(BELT_SLOT), 1)]).into();
  });

  let [outfit, plate, artefact] = [OUTFIT, HELMET, ARTEFACT].map(|entity| game.take(entity));

  assert_eq!(game.put(plate, artefact), Ok(()));
  assert_eq!(game.put(outfit, plate), Ok(()));
  assert_eq!(game.read().list_fitted(&game.registry, outfit), [plate, artefact]);
  assert_eq!(game.read().list_fitted(&game.registry, artefact), []);
}

#[test]
fn a_plate_is_worn_with_its_carrier_and_what_it_grants_goes_with_it() {
  let mut game: Holders = Holders::new();

  game.inventory.edit_item(HELMET, |plate| {
    plate.grants = BTreeMap::from([(String::from(BELT_SLOT), 1)]).into();
  });
  game.inventory.edit_item(OUTFIT, |outfit| {
    outfit.grants = BTreeMap::new().into();
  });

  let [outfit, plate, artefact] = [OUTFIT, HELMET, ARTEFACT].map(|entity| game.take(entity));

  // 35 kg of its own and 10 of the outfit. The plate is in the pack.
  assert_eq!(game.get_max_weight(), 45.0);
  assert_eq!(game.put(outfit, plate), Ok(()));
  assert_eq!(
    game
      .read()
      .list_worn(&game.registry, game.owner)
      .iter()
      .map(|worn| (worn.item, worn.slot))
      .collect::<Vec<_>>(),
    [(outfit, slot(OUTFIT_SLOT)), (plate, slot(PLATE_SLOT))]
  );
  assert_eq!(game.get_max_weight(), 52.0);

  let onto_belt = InventoryCommand::Move {
    item: artefact.get_raw(),
    slot: Some(String::from(BELT_SLOT)),
  };

  assert_eq!(game.apply(onto_belt.clone()), Ok(()), "the plate gives the place");

  // The plate leaves the carrier, and then the carrier leaves the wearer with the plate in it.
  assert_eq!(game.apply(InventoryCommand::Take { item: plate.get_raw() }), Ok(()));
  assert_eq!(game.read().get_place(artefact), Some(ItemPlace::Pack));
  assert_eq!(game.put(outfit, plate), Ok(()));
  assert_eq!(game.apply(onto_belt), Ok(()));
  assert_eq!(
    game.apply(InventoryCommand::Move {
      item: outfit.get_raw(),
      slot: None,
    }),
    Ok(())
  );
  assert_eq!(game.read().get_place(artefact), Some(ItemPlace::Pack));
  assert_eq!(
    game.read().get_place(plate),
    Some(slot_place(PLATE_SLOT)),
    "still in it"
  );
  assert_eq!(game.get_max_weight(), 35.0);
}

#[test]
fn a_bag_is_searched_where_it_lies_and_in_whatever_may_be_searched() {
  let mut game: Holders = Holders::new();
  let bags: [ObjectId; 5] = [(); 5].map(|()| item(&mut game.registry, BACKPACK));
  let [own, free, boxed, on_body, on_living] = bags;
  let chest: ObjectId = game.create_box(ObjectBox {
    can_take: false,
    ..ObjectBox::default()
  });
  let [dead, living] = [0.0, 1.0].map(|health| {
    let holder: ObjectId = stalker(&mut game.registry);

    game.registry.set_creature(holder, ObjectCreature { health });

    holder
  });

  for (bag, holder) in [(own, game.owner), (boxed, chest), (on_body, dead), (on_living, living)] {
    assert!(game.registry.transfer(bag, Some(holder), 0));
  }

  let kinds: [Result<SearchedHolder, InventoryRefusal>; 5] = bags.map(|bag| game.check(bag, &BLIND));

  assert_eq!(
    kinds,
    [
      Ok(SearchedHolder::Item { can_take: true }),
      Ok(SearchedHolder::Item { can_take: true }),
      Ok(SearchedHolder::Item { can_take: false }),
      Ok(SearchedHolder::Item { can_take: true }),
      Err(InventoryRefusal::NotSearchable),
    ]
  );

  // Items are recorded where they were taken, so the reach is to what carries the bag.
  let far: Vec3 = Vec3::X * (Inventory::SEARCH_REACH + 1.0);

  game.registry.teleport_to(
    chest,
    ObjectPlace {
      position: far,
      ..game.registry.get_place(chest).expect("a place")
    },
    TeleportCause::Drop,
  );

  let seeing: FixtureWorld = FixtureWorld {
    eye: Some((game.owner, Vec3::ZERO, Vec3::Z)),
    ground: None,
  };

  assert_eq!(game.check(boxed, &seeing), Err(InventoryRefusal::OutOfReach));
  assert_eq!(game.check(free, &seeing), Ok(SearchedHolder::Item { can_take: true }));

  // A box that takes nothing takes nothing in its bags, and a closed one opens none.
  let bread: ObjectId = game.take(BREAD);

  assert_eq!(game.put(boxed, bread), Err(InventoryRefusal::CannotPut));
  assert_eq!(game.put(on_body, bread), Ok(()));
  assert_eq!(
    game.apply(InventoryCommand::Take { item: bread.get_raw() }),
    Ok(()),
    "out of a bag on a body"
  );
  game.registry.set_box(
    chest,
    ObjectBox {
      is_closed: true,
      ..ObjectBox::default()
    },
  );
  assert_eq!(game.check(boxed, &BLIND), Err(InventoryRefusal::Closed));
}

#[test]
fn a_quest_item_goes_into_the_owners_bag_alone_and_the_guard_is_asked_of_the_body() {
  let mut game: Holders = Holders::new();

  game.inventory.edit_item(STATUE, |statue| {
    statue.can_take = true;
    statue.weight = 0.5;
  });

  let [own, statue, bread] = [BACKPACK, STATUE, BREAD].map(|entity| game.take(entity));
  let body: ObjectId = stalker(&mut game.registry);
  let other: ObjectId = item(&mut game.registry, BACKPACK);

  game.registry.set_creature(body, ObjectCreature { health: 0.0 });
  assert!(game.registry.transfer(other, Some(body), 0));
  assert_eq!(game.put(other, statue), Err(InventoryRefusal::QuestItem));
  assert_eq!(game.put(own, statue), Ok(()));

  let asked: Arc<Mutex<Vec<ObjectId>>> = Arc::default();
  let told: Arc<Mutex<Vec<ObjectId>>> = Arc::clone(&asked);
  let mut hooks: InventoryHooks = InventoryHooks::default();

  hooks
    .before_search
    .replace(Arc::new(move |_: &ObjectRegistry, _: ObjectId, holder: ObjectId| {
      told.lock().expect("the list").push(holder);

      false
    }));

  let mut put = |holder: ObjectId| {
    game.inventory.edit().put_into(
      InventorySceneMut {
        registry: &mut game.registry,
        world: &BLIND,
        hooks: &hooks,
      },
      HolderSearch {
        owner: game.owner,
        holder,
      },
      bread,
    )
  };

  assert_eq!(put(other), Err(InventoryRefusal::SearchRefused));
  assert_eq!(put(own), Ok(()));
  assert_eq!(*asked.lock().expect("the list"), [body]);
}
