use std::sync::Arc;

use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, BREAD, RIFLE, STATUE, TestInventory, actor, create, inventory, item, stalker};

/// A world where nobody has an eye, so every holder is in reach.
const BLIND: FixtureWorld = FixtureWorld {
  eye: None,
  ground: None,
};

/// A living actor, as only the living search.
fn owner(registry: &mut ObjectRegistry) -> ObjectId {
  let owner: ObjectId = actor(registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  owner
}

/// An inventory box online with `row`'s flags.
fn inventory_box(registry: &mut ObjectRegistry, row: ObjectBox) -> ObjectId {
  let holder: ObjectId = create(registry, "inventory_box", ClsId::SInvBox);

  registry.set_box(holder, row);
  registry.bring_online(holder, 0);

  holder
}

/// A stalker of `health`, holding nothing.
fn body(registry: &mut ObjectRegistry, health: f32) -> ObjectId {
  let holder: ObjectId = stalker(registry);

  registry.set_creature(holder, ObjectCreature { health });

  holder
}

/// The owner takes `item`, from whichever holder keeps it.
fn take_from(item: ObjectId) -> InventoryCommand {
  InventoryCommand::Take { item: item.get_raw() }
}

/// `search`'s owner puts `item` into its holder.
fn put_into(search: HolderSearch, item: ObjectId) -> InventoryCommand {
  InventoryCommand::Put {
    holder: search.holder.get_raw(),
    item: item.get_raw(),
  }
}

/// Checks `search` in `registry` under `hooks`, nobody with an eye.
fn check(
  registry: &ObjectRegistry,
  hooks: &InventoryHooks,
  search: HolderSearch,
) -> Result<SearchedHolder, InventoryRefusal> {
  Inventory::check_search_move(
    InventoryScene {
      registry,
      world: &BLIND,
      hooks,
    },
    search,
  )
}

#[test]
fn takes_from_a_box_into_the_owners_places_and_puts_back_into_no_place() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: inventory_box(&mut registry, ObjectBox::default()),
  };
  let rifle: ObjectId = item(&mut registry, RIFLE);

  registry.transfer(rifle, Some(search.holder), 0);

  assert_eq!(
    inventory
      .edit()
      .apply(search.owner, take_from(rifle), fixtures::scene(&mut registry, &BLIND)),
    Ok(None)
  );
  assert_eq!(registry.get_parent(rifle), Some(search.owner));
  assert_eq!(
    inventory.get().get_place(rifle),
    Some(ItemPlace::Slot(InventoryConfig::RIFLE_SLOT))
  );
  assert_eq!(
    inventory.get().get_active_slot(search.owner),
    InventoryConfig::RIFLE_SLOT,
    "taken in hand, as a take does"
  );

  assert_eq!(
    inventory.edit().apply(
      search.owner,
      put_into(search, rifle),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Ok(None)
  );
  assert_eq!(registry.get_parent(rifle), Some(search.holder));
  assert_eq!(inventory.get().get_place(rifle), None, "a box keeps no places");
  assert_eq!(inventory.get().get_active_slot(search.owner), 0, "the hand let go");
  assert_eq!(
    inventory.edit().apply(
      search.owner,
      put_into(search, rifle),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Err(InventoryRefusal::NotHeld),
    "the owner no longer holds it"
  );
}

// Every holder is alike to a take, which names none: one out of a living stalker meets the search rule and stays.
#[test]
fn takes_nothing_out_of_a_living_stalker() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: body(&mut registry, 1.0),
  };
  let rifle: ObjectId = item(&mut registry, RIFLE);

  assert!(inventory.edit().take(&mut registry, search.holder, rifle).is_ok());
  assert_eq!(
    inventory
      .edit()
      .apply(search.owner, take_from(rifle), fixtures::scene(&mut registry, &BLIND)),
    Err(InventoryRefusal::NotSearchable)
  );
  assert_eq!(registry.get_parent(rifle), Some(search.holder));
}

#[test]
fn takes_from_a_dead_body_out_of_its_hand_and_puts_into_its_ruck() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: body(&mut registry, 0.0),
  };
  let (rifle, bread) = (item(&mut registry, RIFLE), item(&mut registry, BREAD));

  assert!(inventory.edit().take(&mut registry, search.holder, rifle).is_ok());
  assert!(
    inventory
      .edit()
      .activate(&registry, search.holder, InventoryConfig::RIFLE_SLOT)
      .is_ok()
  );
  assert!(inventory.edit().take(&mut registry, search.owner, bread).is_ok());
  assert_eq!(check(&registry, &fixtures::HOOKS, search), Ok(SearchedHolder::Body));

  assert_eq!(
    inventory
      .edit()
      .apply(search.owner, take_from(rifle), fixtures::scene(&mut registry, &BLIND)),
    Ok(None)
  );
  assert_eq!(
    inventory.get().get_active_slot(search.holder),
    0,
    "out of the body's hand"
  );
  assert_eq!(registry.get_parent(rifle), Some(search.owner));

  assert_eq!(
    inventory.edit().apply(
      search.owner,
      put_into(search, bread),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Ok(None)
  );
  assert_eq!(registry.get_parent(bread), Some(search.holder));
  assert_eq!(inventory.get().get_place(bread), Some(ItemPlace::Ruck));
}

#[test]
fn a_moved_item_follows_its_new_holder_offline_and_stands_nowhere_there() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: body(&mut registry, 0.0),
  };
  let (rifle, bread) = (item(&mut registry, RIFLE), item(&mut registry, BREAD));

  assert!(inventory.edit().take(&mut registry, search.owner, bread).is_ok());
  registry.transfer(rifle, Some(search.holder), 0);
  registry.take_offline(search.holder);

  // Into an offline body: offline with it, in no place.
  assert_eq!(
    inventory.edit().apply(
      search.owner,
      put_into(search, bread),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Ok(None)
  );
  assert!(!registry.is_online(bread));
  assert_eq!(inventory.get().get_place(bread), None);

  // Out of it to the online owner: online with it, and placed.
  assert_eq!(
    inventory
      .edit()
      .take_from(fixtures::scene(&mut registry, &BLIND), search, rifle),
    Ok(Some(ItemPlace::Slot(InventoryConfig::RIFLE_SLOT)))
  );
  assert!(registry.is_online(rifle));
}

#[test]
fn searches_only_open_boxes_and_the_dead_by_a_living_owner() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let living: ObjectId = owner(&mut registry);
  let closed: ObjectId = inventory_box(
    &mut registry,
    ObjectBox {
      is_closed: true,
      ..ObjectBox::default()
    },
  );
  let alive: ObjectId = body(&mut registry, 0.5);
  let dead: ObjectId = body(&mut registry, 0.0);
  let monster: ObjectId = create(&mut registry, "dog", ClsId::SmDogS);
  let search = |holder: ObjectId| HolderSearch { owner: living, holder };

  registry.set_creature(monster, ObjectCreature { health: 0.0 });

  assert_eq!(
    check(&registry, &fixtures::HOOKS, search(closed)),
    Err(InventoryRefusal::Closed)
  );
  assert_eq!(
    check(&registry, &fixtures::HOOKS, search(alive)),
    Err(InventoryRefusal::NotSearchable)
  );
  assert_eq!(
    check(&registry, &fixtures::HOOKS, search(monster)),
    Err(InventoryRefusal::NotSearchable),
    "a monster keeps no inventory"
  );
  assert_eq!(
    check(&registry, &fixtures::HOOKS, search(living)),
    Err(InventoryRefusal::NotSearchable)
  );
  assert_eq!(
    check(
      &registry,
      &fixtures::HOOKS,
      HolderSearch {
        owner: dead,
        holder: closed,
      }
    ),
    Err(InventoryRefusal::OwnerDead)
  );
}

#[test]
fn an_owner_with_an_eye_searches_only_within_reach() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let living: ObjectId = owner(&mut registry);
  let holder: ObjectId = inventory_box(&mut registry, ObjectBox::default());
  let world: FixtureWorld = FixtureWorld {
    eye: Some((living, Vec3::ZERO, Vec3::Z)),
    ground: None,
  };
  let mut stand = |distance: f32| {
    let place: ObjectPlace = ObjectPlace {
      position: Vec3::Z * distance,
      direction: Vec3::ZERO,
      level: Some(0),
      game_vertex: Some(0),
      level_vertex: Some(0),
    };

    assert!(registry.teleport_to(holder, place, TeleportCause::Pose));

    Inventory::check_search_move(
      InventoryScene {
        registry: &registry,
        world: &world,
        hooks: &fixtures::HOOKS,
      },
      HolderSearch { owner: living, holder },
    )
  };

  assert_eq!(
    stand(Inventory::SEARCH_REACH - 0.5),
    Ok(SearchedHolder::Box { can_take: true })
  );
  assert_eq!(stand(Inventory::SEARCH_REACH + 0.5), Err(InventoryRefusal::OutOfReach));
}

#[test]
fn puts_nothing_into_a_box_that_takes_nothing_in_nor_a_quest_item_anywhere() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let living: ObjectId = owner(&mut registry);
  let shut: ObjectId = inventory_box(
    &mut registry,
    ObjectBox {
      can_take: false,
      ..ObjectBox::default()
    },
  );
  let open: ObjectId = inventory_box(&mut registry, ObjectBox::default());
  let (bread, statue) = (item(&mut registry, BREAD), item(&mut registry, STATUE));

  assert!(inventory.edit().take(&mut registry, living, bread).is_ok());
  // Given, as no one can take it.
  registry.transfer(statue, Some(living), 0);

  let mut put = |holder: ObjectId, item: ObjectId| {
    let search: HolderSearch = HolderSearch { owner: living, holder };

    inventory.edit().apply(
      search.owner,
      put_into(search, item),
      fixtures::scene(&mut registry, &BLIND),
    )
  };

  assert_eq!(put(shut, bread), Err(InventoryRefusal::CannotPut));
  assert_eq!(put(open, statue), Err(InventoryRefusal::CannotPut));
  assert_eq!(put(open, bread), Ok(None));
}

#[test]
fn the_search_guard_refuses_a_search_leaving_every_item_where_it_was() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: inventory_box(&mut registry, ObjectBox::default()),
  };
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let mut hooks: InventoryHooks = InventoryHooks::default();

  registry.transfer(rifle, Some(search.holder), 0);
  hooks
    .before_search
    .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId, _: ObjectId| false));

  assert_eq!(check(&registry, &hooks, search), Err(InventoryRefusal::SearchRefused));
  assert_eq!(
    inventory.edit().apply(
      search.owner,
      take_from(rifle),
      InventorySceneMut {
        registry: &mut registry,
        world: &BLIND,
        hooks: &hooks,
      },
    ),
    Err(InventoryRefusal::SearchRefused)
  );
  assert_eq!(registry.get_parent(rifle), Some(search.holder));
  assert!(
    InventoryHooks::default()
      .list()
      .iter()
      .any(|listing| listing.name == "inventory.search")
  );
}
