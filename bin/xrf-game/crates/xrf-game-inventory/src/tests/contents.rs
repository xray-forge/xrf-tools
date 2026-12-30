//! Items that hold items: a bag in the pack, a backpack that is worn, a weapon with something on it. One set of rules
//! serves them all.

use xrf_game_objects::{EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::RandomStreams;
use xrf_math::glam::Vec3;

use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::loadout::loadout_choice::LoadoutChoice;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, AMMO, BACKPACK, BACKPACK_SLOT, BREAD, HELMET, HELMET_SLOT, PRIMARY_SLOT, RIFLE, STATUE, TestInventory, actor,
  create, inventory, item, slot_place, stalker,
};

const WORLD: FixtureWorld = FixtureWorld {
  eye: None,
  ground: None,
};

/// An owner that wears a backpack holding ammo, bread and a helmet.
struct Pack {
  registry: ObjectRegistry,
  inventory: TestInventory,
  owner: ObjectId,
  bag: ObjectId,
  ammo: ObjectId,
  bread: ObjectId,
  helmet: ObjectId,
}

impl Pack {
  fn new() -> Self {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let owner: ObjectId = actor(&mut registry);
    let bag: ObjectId = item(&mut registry, BACKPACK);

    registry.set_creature(owner, ObjectCreature { health: 1.0 });

    let [ammo, bread, helmet] = [AMMO, BREAD, HELMET].map(|entity| put_in(&mut registry, bag, entity));

    inventory.edit().take(&mut registry, owner, bag).expect("taken");

    Self {
      registry,
      inventory,
      owner,
      bag,
      ammo,
      bread,
      helmet,
    }
  }

  fn apply(&mut self, command: InventoryCommand) -> Result<(), InventoryRefusal> {
    self
      .inventory
      .edit()
      .apply(self.owner, command, fixtures::scene(&mut self.registry, &WORLD))
      .map(|_| ())
  }

  fn get_place(&self, item: ObjectId) -> Option<ItemPlace> {
    self.inventory.get().get_place(item)
  }
}

/// Creates an item of `entity` that `holder` holds.
fn put_in(registry: &mut ObjectRegistry, holder: ObjectId, entity: &str) -> ObjectId {
  let held: ObjectId = item(registry, entity);

  assert!(registry.transfer(held, Some(holder), 0));

  held
}

#[test]
fn what_is_in_a_bag_weighs_but_is_neither_ready_nor_held() {
  let pack: Pack = Pack::new();
  let read = pack.inventory.get();

  // The backpack weighs 1 kg, the ammo and the bread 0.3 kg each and the helmet 1 kg.
  assert!((read.get_weight(&pack.registry, pack.owner) - 2.6).abs() < 1e-6);
  assert!((read.get_item_weight(&pack.registry, pack.bag) - 2.6).abs() < 1e-6);
  assert_eq!(
    read.iter_held(&pack.registry, pack.owner).collect::<Vec<ObjectId>>(),
    [pack.bag]
  );
  assert_eq!(
    read.list_ready(&pack.registry, pack.owner),
    [(pack.bag, slot_place(BACKPACK_SLOT))]
  );
  assert_eq!(
    read.count_items(&pack.registry, pack.owner, &EntityName::new(BREAD)),
    0,
    "a quick use would not find it"
  );
  assert_eq!(read.list_worn(&pack.registry, pack.owner).len(), 1, "not the helmet");
}

#[test]
fn an_owner_uses_moves_takes_and_drops_what_is_in_its_bag() {
  let mut pack: Pack = Pack::new();
  let [ammo, bread, helmet] = [pack.ammo, pack.bread, pack.helmet].map(ObjectId::get_raw);

  assert_eq!(pack.apply(InventoryCommand::Use { item: bread }), Ok(()));
  assert_eq!(
    pack
      .inventory
      .edit()
      .use_item(&mut pack.registry, &fixtures::HOOKS, pack.owner, pack.bread)
      .map(|used| used.is_spent),
    Ok(false)
  );
  assert_eq!(
    pack.apply(InventoryCommand::Move {
      item: helmet,
      slot: Some(String::from(PRIMARY_SLOT)),
    }),
    Err(InventoryRefusal::SlotRefused)
  );
  assert_eq!(
    pack.registry.get_parent(pack.helmet),
    Some(pack.bag),
    "a refusal moves nothing"
  );
  assert_eq!(
    pack.apply(InventoryCommand::Move {
      item: helmet,
      slot: Some(String::from(HELMET_SLOT)),
    }),
    Ok(())
  );
  assert_eq!(pack.apply(InventoryCommand::Take { item: ammo }), Ok(()));
  assert_eq!(pack.apply(InventoryCommand::Drop { item: bread }), Ok(()));

  assert_eq!(
    pack.registry.get_children(pack.owner),
    [pack.bag, pack.helmet, pack.ammo]
  );
  assert_eq!(pack.get_place(pack.helmet), Some(slot_place(HELMET_SLOT)));
  assert_eq!(pack.get_place(pack.ammo), Some(ItemPlace::Pack));
  assert_eq!(pack.registry.get_parent(pack.bread), None);
}

#[test]
fn a_bag_of_too_much_is_too_heavy_and_what_a_stalker_carries_is_its_own() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);
  let bag: ObjectId = item(&mut registry, BACKPACK);
  let rifles: Vec<ObjectId> = (0..11).map(|_| put_in(&mut registry, bag, RIFLE)).collect();

  // A stalker carries 35 kg, and a worn backpack 5 kg more. It is not worn yet.
  put_in(&mut registry, bag, RIFLE);
  assert_eq!(
    inventory.edit().take(&mut registry, owner, bag),
    Err(InventoryRefusal::TooHeavy)
  );

  registry.release(rifles[0]);
  inventory.edit().take(&mut registry, owner, bag).expect("34 kg");
  inventory
    .edit()
    .move_to(&mut registry, owner, bag, ItemPlace::Pack)
    .expect("moved");
  assert_eq!(
    inventory.edit().take(&mut registry, owner, rifles[1]),
    Ok(Some(slot_place(PRIMARY_SLOT))),
    "a move within what it carries adds no weight"
  );
}

#[test]
fn a_bag_with_a_quest_item_stays_with_its_owner_unless_the_bag_alone_is_released() {
  let mut pack: Pack = Pack::new();
  let statue: ObjectId = put_in(&mut pack.registry, pack.bag, STATUE);
  let chest: ObjectId = create(&mut pack.registry, "inventory_box");

  pack.registry.set_box(chest, ObjectBox::default());
  pack.registry.bring_online(chest, 0);

  let item: u64 = pack.bag.get_raw();

  assert_eq!(
    pack.apply(InventoryCommand::Drop { item }),
    Err(InventoryRefusal::QuestItem)
  );
  assert_eq!(
    pack.apply(InventoryCommand::Put {
      holder: chest.get_raw(),
      item,
    }),
    Err(InventoryRefusal::QuestItem)
  );

  // Nobody may take the statue from the world, but its owner may take it out of its own bag.
  assert_eq!(pack.apply(InventoryCommand::Take { item: statue.get_raw() }), Ok(()));
  assert!(pack.registry.transfer(statue, Some(pack.bag), 0));

  pack
    .inventory
    .edit()
    .give_loadout(
      &mut pack.registry,
      pack.owner,
      &LoadoutChoice::Items(Vec::new()),
      true,
      &mut RandomStreams::new(1),
    )
    .expect("a loadout of nothing");

  assert_eq!(pack.registry.get_children(pack.owner), [statue]);
  assert_eq!(pack.get_place(statue), Some(ItemPlace::Pack));
  assert!(pack.registry.get_records().get(pack.bread).is_none());
}

#[test]
fn a_released_item_leaves_what_it_held_with_its_holder() {
  // In the pack of whoever wore it.
  let mut pack: Pack = Pack::new();

  pack.inventory.edit().release_item(&mut pack.registry, pack.bag);
  assert_eq!(
    pack.registry.get_children(pack.owner),
    [pack.ammo, pack.bread, pack.helmet]
  );
  assert_eq!(pack.get_place(pack.helmet), Some(ItemPlace::Pack));
  assert!(pack.registry.is_online(pack.bread));

  // In the pack too of one that is offline.
  let mut away: Pack = Pack::new();

  away.registry.take_offline(away.owner);
  away.inventory.edit().release_item(&mut away.registry, away.bag);
  assert_eq!(away.get_place(away.helmet), Some(ItemPlace::Pack));
  assert!(!away.registry.is_online(away.helmet));

  // In no place of a box.
  let mut boxed: Pack = Pack::new();
  let chest: ObjectId = create(&mut boxed.registry, "inventory_box");

  boxed.registry.set_box(chest, ObjectBox::default());
  boxed.registry.bring_online(chest, 0);
  boxed
    .apply(InventoryCommand::Put {
      holder: chest.get_raw(),
      item: boxed.bag.get_raw(),
    })
    .expect("put");
  boxed.inventory.edit().release_item(&mut boxed.registry, boxed.bag);
  assert_eq!(
    boxed.registry.get_children(chest),
    [boxed.ammo, boxed.bread, boxed.helmet]
  );
  assert_eq!(boxed.get_place(boxed.helmet), None);

  // Where it lay on the ground.
  let mut lying: Pack = Pack::new();
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::new(4.0, 0.0, 2.0),
    ..lying.registry.get_place(lying.owner).expect("a place")
  };

  lying
    .inventory
    .edit()
    .drop_item(&mut lying.registry, lying.owner, lying.bag, place)
    .expect("dropped");
  lying.inventory.edit().release_item(&mut lying.registry, lying.bag);
  assert_eq!(lying.registry.get_parent(lying.bread), None);
  assert_eq!(lying.registry.get_place(lying.bread), Some(place));
}
