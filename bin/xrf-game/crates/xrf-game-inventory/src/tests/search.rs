use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_place::ItemPlace;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::search::holder_search::HolderSearch;
use crate::search::searched_holder::SearchedHolder;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, AMMO, ARTEFACT, BREAD, OUTFIT, RIFLE, SECOND_RIFLE, STATUE, TestInventory, actor, create, inventory, item,
  stalker,
};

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

/// `search`'s owner takes all its holder holds.
fn take_all_from(search: HolderSearch) -> InventoryCommand {
  InventoryCommand::TakeAll {
    holder: search.holder.get_raw(),
  }
}

/// Puts a new item of each of `sections` under `holder`, in their order, placed nowhere.
fn fill(registry: &mut ObjectRegistry, holder: ObjectId, sections: &[&str]) -> Vec<ObjectId> {
  sections
    .iter()
    .map(|section| {
      let held: ObjectId = item(registry, section);

      assert!(registry.transfer(held, Some(holder), 0), "{section} is held");

      held
    })
    .collect()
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

#[test]
fn take_all_leaves_every_item_slot_and_hand_as_taking_each_in_turn_does() {
  // Two rifles for one slot, an artefact on each side of the outfit whose belt takes it, and a statue no one takes.
  let sections: [&str; 7] = [RIFLE, ARTEFACT, SECOND_RIFLE, STATUE, OUTFIT, ARTEFACT, BREAD];
  let emptied = |is_all: bool| {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let search: HolderSearch = HolderSearch {
      owner: owner(&mut registry),
      holder: body(&mut registry, 0.0),
    };
    let held: Vec<ObjectId> = fill(&mut registry, search.holder, &sections);

    inventory.edit().place_held(&registry, search.holder);
    inventory
      .edit()
      .activate(&registry, search.holder, InventoryConfig::RIFLE_SLOT)
      .expect("the body's rifle in its hand");

    let mut apply = |command: InventoryCommand| {
      inventory
        .edit()
        .apply(search.owner, command, fixtures::scene(&mut registry, &BLIND))
    };

    if is_all {
      assert_eq!(apply(take_all_from(search)), Ok(None));
    } else {
      for item in &held {
        let is_statue: bool = *item == held[3];

        assert_eq!(apply(take_from(*item)).is_err(), is_statue, "{item}");
      }
    }

    assert_eq!(registry.get_children(search.holder), [held[3]], "the statue stays");
    assert_eq!(
      registry.get_children(search.owner),
      [held[0], held[1], held[2], held[4], held[5], held[6]]
    );
    assert_eq!(inventory.get().get_active_item(&registry, search.owner), Some(held[0]));
    assert_eq!(inventory.get().get_active_slot(search.holder), 0);
    assert_eq!(inventory.get().get_place(held[1]), Some(ItemPlace::Ruck));
    assert_eq!(inventory.get().get_place(held[5]), Some(ItemPlace::Belt));

    inventory.stores
  };

  assert_eq!(emptied(true), emptied(false));
}

#[test]
fn take_all_takes_what_the_holder_holds_by_then_but_no_object_of_no_item_section() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: owner(&mut registry),
    holder: inventory_box(&mut registry, ObjectBox::default()),
  };
  let inner: ObjectId = inventory_box(&mut registry, ObjectBox::default());

  registry.transfer(inner, Some(search.holder), 0);

  let mut items: Vec<ObjectId> = fill(&mut registry, search.holder, &[RIFLE]);
  let shown: Vec<ObjectId> = inventory.get().get_held_items(&registry, search.holder).collect();

  assert_eq!(shown, items);

  items.extend(fill(&mut registry, search.holder, &[BREAD]));

  assert_eq!(
    inventory.edit().apply(
      search.owner,
      take_all_from(search),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Ok(None)
  );
  assert_eq!(registry.get_children(search.owner), items);
  assert_eq!(registry.get_children(search.holder), [inner]);
}

#[test]
fn take_all_skips_what_is_too_heavy_for_a_lighter_one_after_it() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: body(&mut registry, 1.0),
    holder: inventory_box(&mut registry, ObjectBox::default()),
  };

  // 33 of the 35 kg a stalker carries.
  fill(&mut registry, search.owner, &[RIFLE; 11]);

  let held: Vec<ObjectId> = fill(&mut registry, search.holder, &[RIFLE, AMMO, SECOND_RIFLE, BREAD]);

  assert_eq!(
    inventory.edit().apply(
      search.owner,
      take_all_from(search),
      fixtures::scene(&mut registry, &BLIND)
    ),
    Ok(None)
  );
  assert_eq!(registry.get_children(search.holder), [held[0], held[2]]);
  assert_eq!(registry.get_children(search.owner)[11..], [held[1], held[3]]);
}

#[test]
fn take_all_of_an_empty_holder_changes_nothing_and_of_one_whose_every_item_is_refused_answers_the_first() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let search: HolderSearch = HolderSearch {
    owner: body(&mut registry, 1.0),
    holder: inventory_box(&mut registry, ObjectBox::default()),
  };

  fill(&mut registry, search.owner, &[RIFLE; 11]);

  let before: InventoryStores = inventory.stores.clone();
  let mut take_all = |registry: &mut ObjectRegistry| {
    inventory
      .edit()
      .apply(search.owner, take_all_from(search), fixtures::scene(registry, &BLIND))
  };

  assert_eq!(take_all(&mut registry), Ok(None));

  let held: Vec<ObjectId> = fill(&mut registry, search.holder, &[RIFLE, STATUE]);

  assert_eq!(take_all(&mut registry), Err(InventoryRefusal::TooHeavy));
  assert_eq!(registry.get_children(search.holder), held);

  registry.transfer(held[0], None, 0);

  assert_eq!(take_all(&mut registry), Err(InventoryRefusal::CannotTake));
  assert_eq!(registry.get_children(search.owner).len(), 11);
  assert_eq!(inventory.stores, before);
}

#[test]
fn take_all_asks_the_search_guard_once_for_every_item_and_leaves_them_where_it_refuses() {
  for is_let in [true, false] {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let search: HolderSearch = HolderSearch {
      owner: owner(&mut registry),
      holder: inventory_box(&mut registry, ObjectBox::default()),
    };
    let held: Vec<ObjectId> = fill(&mut registry, search.holder, &[RIFLE, BREAD, AMMO]);
    let asked: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let counted: Arc<AtomicUsize> = Arc::clone(&asked);
    let mut hooks: InventoryHooks = InventoryHooks::default();

    hooks
      .before_search
      .replace(Arc::new(move |_: &ObjectRegistry, _: ObjectId, _: ObjectId| {
        counted.fetch_add(1, Ordering::Relaxed);

        is_let
      }));

    let taken = inventory.edit().apply(
      search.owner,
      take_all_from(search),
      InventorySceneMut {
        registry: &mut registry,
        world: &BLIND,
        hooks: &hooks,
      },
    );
    let (answer, keeper) = if is_let {
      (Ok(None), search.owner)
    } else {
      (Err(InventoryRefusal::SearchRefused), search.holder)
    };

    assert_eq!(taken, answer);
    assert_eq!(registry.get_children(keeper), held);
    assert_eq!(asked.load(Ordering::Relaxed), 1);
  }
}

#[test]
fn take_all_is_refused_for_a_holder_out_of_reach_closed_or_gone() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let living: ObjectId = owner(&mut registry);
  let holder: ObjectId = inventory_box(&mut registry, ObjectBox::default());
  let held: Vec<ObjectId> = fill(&mut registry, holder, &[BREAD]);
  let world: FixtureWorld = FixtureWorld {
    eye: Some((living, Vec3::ZERO, Vec3::Z)),
    ground: None,
  };
  let mut take_all = |registry: &mut ObjectRegistry, holder: u64| {
    inventory.edit().apply(
      living,
      InventoryCommand::TakeAll { holder },
      fixtures::scene(registry, &world),
    )
  };

  registry.teleport_to(
    holder,
    ObjectPlace {
      position: Vec3::Z * (Inventory::SEARCH_REACH + 0.5),
      direction: Vec3::ZERO,
      level: Some(0),
      game_vertex: Some(0),
      level_vertex: Some(0),
    },
    TeleportCause::Pose,
  );

  assert_eq!(
    take_all(&mut registry, holder.get_raw()),
    Err(InventoryRefusal::OutOfReach)
  );

  registry.set_box(
    holder,
    ObjectBox {
      is_closed: true,
      ..ObjectBox::default()
    },
  );

  assert_eq!(take_all(&mut registry, holder.get_raw()), Err(InventoryRefusal::Closed));
  assert_eq!(registry.get_children(holder), held);

  registry.release(holder);

  assert_eq!(
    take_all(&mut registry, holder.get_raw()),
    Err(InventoryRefusal::NotSearchable)
  );
  assert_eq!(
    take_all(&mut registry, u64::MAX),
    Err(InventoryRefusal::NoItem),
    "no object has that id"
  );
}
