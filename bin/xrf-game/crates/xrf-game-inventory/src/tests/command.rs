use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;

use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, RIFLE, SECOND_RIFLE, TestInventory, actor, inventory, item};

/// Puts `id` at `position` on level 0's vertex 0.
fn put(registry: &mut ObjectRegistry, (id, position): (ObjectId, Vec3)) {
  let place: ObjectPlace = ObjectPlace {
    position,
    direction: Vec3::ZERO,
    level: Some(0),
    game_vertex: Some(0),
    level_vertex: Some(0),
  };

  assert!(registry.teleport_to(id, place, TeleportCause::Pose), "{id} stands");
}

fn take(item: ObjectId) -> InventoryCommand {
  InventoryCommand::Take { item: item.get_raw() }
}

fn drop(item: ObjectId) -> InventoryCommand {
  InventoryCommand::Drop { item: item.get_raw() }
}

#[test]
fn an_owner_with_an_eye_takes_only_within_its_reach() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (far, near) = (item(&mut registry, RIFLE), item(&mut registry, RIFLE));
  let world: FixtureWorld = FixtureWorld {
    eye: Some((owner, Vec3::ZERO, Vec3::Z)),
    ground: None,
  };

  put(&mut registry, (far, Vec3::Z * (InventoryMut::PICKUP_REACH + 0.5)));
  put(&mut registry, (near, Vec3::Z * (InventoryMut::PICKUP_REACH - 0.5)));

  assert_eq!(
    inventory
      .edit()
      .apply(owner, take(far), fixtures::scene(&mut registry, &world)),
    Err(InventoryRefusal::OutOfReach)
  );
  assert_eq!(
    inventory
      .edit()
      .apply(owner, take(near), fixtures::scene(&mut registry, &world)),
    Ok(None)
  );
  assert_eq!(registry.get_parent(near), Some(owner));
}

#[test]
fn an_owner_without_an_eye_takes_from_anywhere() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let world: FixtureWorld = FixtureWorld {
    eye: None,
    ground: None,
  };

  put(&mut registry, (rifle, Vec3::splat(100.0)));

  assert_eq!(
    inventory
      .edit()
      .apply(owner, take(rifle), fixtures::scene(&mut registry, &world)),
    Ok(None)
  );
}

#[test]
fn a_drop_lands_on_the_ground_ahead_of_the_eye_along_the_level() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);
  // Looking down and along +X: the drop goes along +X alone.
  let world: FixtureWorld = FixtureWorld {
    eye: Some((owner, Vec3::new(0.0, 1.7, 0.0), Vec3::new(1.0, -1.0, 0.0).normalize())),
    ground: Some(-0.25),
  };

  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory
      .edit()
      .apply(owner, drop(rifle), fixtures::scene(&mut registry, &world)),
    Ok(None)
  );

  let lying: &ObjectRecord = registry.get_records().get(rifle).expect("the rifle");

  assert!(lying.position.distance(Vec3::new(InventoryMut::DROP_AHEAD, -0.25, 0.0)) < 1e-5);
  assert_eq!(lying.level_vertex, Some(FixtureWorld::GROUND_VERTEX));
  assert_eq!(registry.get_parent(rifle), None);
}

#[test]
fn a_drop_off_the_ground_lands_at_the_feet_of_an_owner_without_an_eye() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let world: FixtureWorld = FixtureWorld {
    eye: None,
    ground: None,
  };

  put(&mut registry, (owner, Vec3::new(3.0, 0.0, 4.0)));
  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory
      .edit()
      .apply(owner, drop(rifle), fixtures::scene(&mut registry, &world)),
    Ok(None)
  );
  assert_eq!(
    registry.get_records().get(rifle).map(|record| record.position),
    Some(Vec3::new(3.0, 0.0, 4.0))
  );
}

#[test]
fn a_drop_of_the_hand_refuses_empty_hands_and_takes_what_an_activate_just_put_there() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (rifle, second) = (item(&mut registry, RIFLE), item(&mut registry, SECOND_RIFLE));
  let world: FixtureWorld = FixtureWorld {
    eye: None,
    ground: None,
  };

  put(&mut registry, (owner, Vec3::new(3.0, 0.0, 4.0)));

  for taken in [rifle, second] {
    inventory.edit().take(&mut registry, owner, taken).expect("taken");
  }

  let mut apply = |command: InventoryCommand| {
    inventory
      .edit()
      .apply(owner, command, fixtures::scene(&mut registry, &world))
  };

  assert_eq!(apply(InventoryCommand::Activate { slot: 0 }), Ok(None));
  assert_eq!(
    apply(InventoryCommand::DropActive),
    Err(InventoryRefusal::HandEmpty),
    "the rifle stands in its slot, not in hand"
  );
  assert_eq!(
    inventory.get().get_place(rifle),
    Some(ItemPlace::Slot(InventoryConfig::RIFLE_SLOT))
  );
  assert_eq!(registry.get_children(owner), [rifle, second]);

  for command in [
    InventoryCommand::Activate {
      slot: InventoryConfig::RIFLE_SLOT,
    },
    InventoryCommand::DropActive,
  ] {
    assert_eq!(
      inventory
        .edit()
        .apply(owner, command, fixtures::scene(&mut registry, &world)),
      Ok(None)
    );
  }

  assert_eq!(registry.get_children(owner), [second], "the rifle alone fell");
  assert_eq!(
    registry.get_records().get(rifle).map(|record| record.position),
    Some(Vec3::new(3.0, 0.0, 4.0))
  );
  assert_eq!(inventory.get().get_active_slot(owner), 0);
}
