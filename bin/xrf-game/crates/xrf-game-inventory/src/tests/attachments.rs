//! Attachments in the slots of a gun, and what its model shows of them.

use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectLifecycle, ObjectMagazine, ObjectRegistry, ObjectVisual, ObjectWeapon,
};

use crate::appearance::attached_model::AttachedModel;
use crate::appearance::item_appearance::ItemAppearance;
use crate::appearance::item_mount::ItemMount;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{
  self, BREAD, FLASK, HELMET, PRIMARY_SLOT, RIFLE, SCOPE_MOUNT, TestInventory, actor, inventory, item, refer,
  slot_place,
};

/// Attachments of the tests, both for the same slot.
const SCOPE: &str = FLASK;
const OTHER_SCOPE: &str = BREAD;

/// Returns an inventory where the rifle has a place for a scope: a part of its model that iron sights stand in for, or
/// the scope's own model at `socket`.
fn armed(socket: Option<&str>) -> TestInventory {
  let mut inventory: TestInventory = inventory();

  for scope in [SCOPE, OTHER_SCOPE] {
    inventory.edit_item(scope, |scope| {
      scope.equip_types = refer(SCOPE_MOUNT);
      scope.visual = Some(String::from("scope"));
    });
  }

  inventory.edit_item(RIFLE, |rifle| {
    rifle.hidden_nodes = vec![String::from("launcher")];
    rifle.slots = BTreeMap::from([(String::from(SCOPE_MOUNT), 1)]).into();
    rifle.mounts = vec![ItemMount {
      slot: refer(SCOPE_MOUNT).remove(0),
      socket: socket.map(String::from),
      shown_nodes: vec![String::from("scope")],
      hidden_nodes: vec![String::from("iron_sights")],
      loaded_nodes: Vec::new(),
      picture_x: 0.0,
      picture_y: 0.0,
    }];
  });

  inventory
}

fn list(nodes: &[&str]) -> Vec<Arc<str>> {
  nodes.iter().map(|node| Arc::from(*node)).collect()
}

#[test]
fn a_gun_shows_the_scope_put_on_it_until_it_is_taken_off() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = armed(None);
  let owner: ObjectId = actor(&mut registry);

  registry.set_creature(owner, ObjectCreature { health: 1.0 });

  let [gun, scope, other, bread] = [RIFLE, SCOPE, OTHER_SCOPE, HELMET].map(|entity| {
    let taken: ObjectId = item(&mut registry, entity);

    inventory.edit().take(&mut registry, owner, taken).expect("taken");

    taken
  });
  let find = |inventory: &TestInventory, registry: &ObjectRegistry| -> Arc<ItemAppearance> {
    inventory
      .get()
      .find_appearance(registry, gun)
      .expect("a gun that looks different")
  };
  let bare: Arc<ItemAppearance> = find(&inventory, &registry);

  assert_eq!(bare.hidden_nodes, list(&["launcher", "scope"]));
  assert!(
    Arc::ptr_eq(&bare, &find(&inventory, &registry)),
    "every bare gun shares one look"
  );
  assert_eq!(inventory.get().find_appearance(&registry, bread), None);
  assert_eq!(inventory.get().find_appearance(&registry, owner), None);

  let mut apply = |inventory: &mut TestInventory, command: InventoryCommand| {
    inventory
      .edit()
      .apply(
        owner,
        command,
        fixtures::scene(&mut registry, &FixtureWorld { eye: None }),
      )
      .map(|_| ())
  };
  let put = |item: ObjectId| InventoryCommand::Put {
    holder: gun.get_raw(),
    item: item.get_raw(),
  };

  assert_eq!(apply(&mut inventory, put(bread)), Err(InventoryRefusal::SlotRefused));
  assert_eq!(apply(&mut inventory, put(scope)), Ok(()));
  assert_eq!(
    apply(&mut inventory, put(other)),
    Err(InventoryRefusal::SlotRefused),
    "one scope at a time"
  );
  assert_eq!(inventory.get().get_place(scope), Some(slot_place(SCOPE_MOUNT)));
  assert_eq!(
    inventory.get().get_place(gun),
    Some(slot_place(PRIMARY_SLOT)),
    "still in its slot"
  );
  assert_eq!(
    apply(&mut inventory, InventoryCommand::Take { item: scope.get_raw() }),
    Ok(())
  );
  assert_eq!(apply(&mut inventory, put(other)), Ok(()));
  assert_eq!(
    *find(&inventory, &registry),
    ItemAppearance {
      hidden_nodes: list(&["launcher", "iron_sights"]),
      attachments: Vec::new(),
    }
  );
}

#[test]
fn a_scope_with_a_socket_hangs_there_as_its_own_model_with_what_hangs_on_it() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = armed(Some("socket_scope"));
  let [gun, scope, light] = [RIFLE, SCOPE, HELMET].map(|entity| item(&mut registry, entity));

  // The scope has a place of its own, for a light.
  inventory.edit_item(SCOPE, |scope| {
    scope.hidden_nodes = vec![String::from("cap")];
    scope.slots = BTreeMap::from([(String::from(fixtures::PLATE_SLOT), 1)]).into();
    scope.mounts = vec![ItemMount {
      slot: refer(fixtures::PLATE_SLOT).remove(0),
      socket: Some(String::from("socket_light")),
      shown_nodes: Vec::new(),
      hidden_nodes: Vec::new(),
      loaded_nodes: Vec::new(),
      picture_x: 0.0,
      picture_y: 0.0,
    }];
  });
  inventory.edit_item(HELMET, |light| light.equip_types = refer(fixtures::PLATE_SLOT));

  for (id, visual) in [(scope, "scope"), (light, "light")] {
    registry.set_visual(id, ObjectVisual::of_name(visual).expect("a model"));
  }

  // What a gun was placed with lies in none of its slots until the gun comes online.
  assert!(registry.transfer(light, Some(scope), 0) && registry.transfer(scope, Some(gun), 0));

  let find = |inventory: &TestInventory, registry: &ObjectRegistry| -> ItemAppearance {
    ItemAppearance::clone(
      &inventory
        .get()
        .find_appearance(registry, gun)
        .expect("a gun that looks different"),
    )
  };

  assert_eq!(find(&inventory, &registry).attachments, []);

  registry.bring_online(gun, 0);

  assert_eq!(inventory.edit().place_online(&registry, registry.get_lifecycle()), 2);
  assert_eq!(
    find(&inventory, &registry),
    ItemAppearance {
      hidden_nodes: list(&["launcher", "iron_sights"]),
      attachments: vec![
        AttachedModel {
          item: scope,
          parent: gun,
          socket: Arc::from("socket_scope"),
          visual: Arc::from("scope"),
          hidden_nodes: list(&["cap"]),
        },
        AttachedModel {
          item: light,
          parent: scope,
          socket: Arc::from("socket_light"),
          visual: Arc::from("light"),
          hidden_nodes: Vec::new(),
        },
      ],
    }
  );
}

#[test]
fn a_loose_scope_takes_the_place_of_the_one_that_goes_as_a_load_would_put_it() {
  for is_released in [false, true] {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = armed(None);
    let [gun, fitted, loose] = [RIFLE, SCOPE, OTHER_SCOPE].map(|entity| item(&mut registry, entity));

    for scope in [fitted, loose] {
      assert!(registry.transfer(scope, Some(gun), 0));
    }

    registry.bring_online(gun, 0);

    let lifecycle: ObjectLifecycle = registry.take_lifecycle();

    assert_eq!(inventory.edit().place_online(&registry, &lifecycle), 1);
    assert_eq!(inventory.get().get_place(loose), None);

    if is_released {
      inventory.edit().release_item(&mut registry, fitted);
    } else {
      registry.transfer(fitted, None, 1);
    }

    let lifecycle: ObjectLifecycle = registry.take_lifecycle();

    inventory.stores.forget(&lifecycle);
    inventory.edit().settle_released(&registry, &lifecycle);

    assert_eq!(inventory.get().get_place(loose), Some(slot_place(SCOPE_MOUNT)));
    assert_eq!(
      inventory.edit().reconcile(&registry),
      Vec::<String>::new(),
      "a load finds nothing to do"
    );
  }
}

#[test]
fn a_load_fits_a_gun_to_the_places_it_has_now() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = armed(None);
  let [gun, scope] = [RIFLE, SCOPE].map(|entity| item(&mut registry, entity));

  assert!(registry.transfer(scope, Some(gun), 0));
  registry.bring_online(gun, 0);
  inventory.edit().place_online(&registry, registry.get_lifecycle());
  assert_eq!(inventory.get().get_place(scope), Some(slot_place(SCOPE_MOUNT)));
  assert_eq!(inventory.edit().reconcile(&registry), Vec::<String>::new());

  inventory.edit_item(RIFLE, |rifle| {
    rifle.slots = BTreeMap::<String, u32>::new().into();
    rifle.mounts.clear();
  });

  assert_eq!(
    inventory.edit().reconcile(&registry),
    ["1 held items are loose in the item that holds them, as its slots have no place for them"]
  );
  assert_eq!(inventory.get().get_place(scope), None);
  assert_eq!(registry.get_children(gun), [scope], "it can be taken off still");
  assert!(inventory.get().is_holder(&registry, gun));
  assert_eq!(
    registry.get_entity(scope),
    Some(&EntityName::new(SCOPE)),
    "nothing is lost"
  );
}

#[test]
fn a_launcher_shows_its_rocket_only_with_a_round_loaded() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = armed(None);
  let gun: ObjectId = item(&mut registry, RIFLE);

  inventory.edit_item(RIFLE, |rifle| {
    rifle.hidden_nodes = Vec::new();
    rifle.mounts = Vec::new();
    rifle.loaded_nodes = vec![String::from("rocket")];
  });

  let find = |registry: &ObjectRegistry, is_loading: bool| -> Vec<Arc<str>> {
    let magazine: ObjectMagazine = ObjectMagazine {
      item: gun,
      is_secondary: false,
    };

    inventory
      .get()
      .find_appearance_loading(registry, gun, is_loading.then_some(magazine))
      .expect("a launcher that looks different")
      .hidden_nodes
      .clone()
  };

  for (rounds, hidden) in [(0, &["rocket"][..]), (1, &[])] {
    registry.set_weapon(gun, ObjectWeapon { rounds, ammo_type: 0 });
    assert_eq!(find(&registry, false), list(hidden));
    assert_eq!(find(&registry, true), list(&[]), "in the hands of who is loading it");
  }
}

#[test]
fn a_loaded_gun_that_shows_no_round_keeps_the_one_look_of_its_kind() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let inventory: TestInventory = armed(None);
  let gun: ObjectId = item(&mut registry, RIFLE);
  let empty: Arc<ItemAppearance> = inventory
    .get()
    .find_appearance(&registry, gun)
    .expect("a gun with mounts");

  registry.set_weapon(
    gun,
    ObjectWeapon {
      rounds: 1,
      ammo_type: 0,
    },
  );

  let loaded: Arc<ItemAppearance> = inventory
    .get()
    .find_appearance(&registry, gun)
    .expect("a gun with mounts");

  assert!(Arc::ptr_eq(&empty, &loaded), "made once, whatever is loaded");
}

#[test]
fn a_grenade_shows_only_in_a_launcher_that_is_loaded_or_being_loaded() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = armed(None);
  let [gun, launcher] = [RIFLE, SCOPE].map(|entity| item(&mut registry, entity));

  inventory.edit_item(RIFLE, |rifle| {
    rifle.hidden_nodes = Vec::new();
    rifle.secondary_loaded_nodes = vec![String::from("built_in")];
    rifle.mounts[0].loaded_nodes = vec![String::from("grenade")];
  });

  let find = |inventory: &TestInventory, registry: &ObjectRegistry, loading: Option<ObjectMagazine>| -> Vec<Arc<str>> {
    inventory
      .get()
      .find_appearance_loading(registry, gun, loading)
      .expect("a gun that looks different")
      .hidden_nodes
      .clone()
  };
  let own: ObjectMagazine = ObjectMagazine {
    item: gun,
    is_secondary: false,
  };
  let built_in: ObjectMagazine = ObjectMagazine {
    item: gun,
    is_secondary: true,
  };
  let fitted: ObjectMagazine = ObjectMagazine {
    item: launcher,
    is_secondary: false,
  };
  let loaded: ObjectWeapon = ObjectWeapon {
    rounds: 1,
    ammo_type: 0,
  };

  registry.set_magazine(own, loaded);
  assert_eq!(
    find(&inventory, &registry, None),
    list(&["built_in", "scope", "grenade"]),
    "nothing is fitted, and the gun's own rounds are no grenade"
  );

  registry.set_magazine(built_in, loaded);
  assert_eq!(find(&inventory, &registry, None), list(&["scope", "grenade"]));

  assert!(registry.transfer(launcher, Some(gun), 0));
  registry.bring_online(gun, 0);
  inventory.edit().place_online(&registry, registry.get_lifecycle());
  assert_eq!(find(&inventory, &registry, None), list(&["iron_sights", "grenade"]));
  assert_eq!(find(&inventory, &registry, Some(fitted)), list(&["iron_sights"]));

  registry.set_magazine(fitted, loaded);
  assert_eq!(find(&inventory, &registry, None), list(&["iron_sights"]));
}
