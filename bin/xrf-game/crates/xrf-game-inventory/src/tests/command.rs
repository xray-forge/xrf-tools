use std::sync::{Arc, Mutex};

use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;

use crate::hooks::inventory_drop::InventoryDrop;
use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory_command::InventoryCommand;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_place::ItemPlace;
use crate::item::item_use_ask::ItemUseAsk;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::tests::fixture_world::FixtureWorld;
use crate::tests::fixtures::{self, BOLT, RIFLE, SECOND_RIFLE, STATUE, TestInventory, actor, inventory, item};

/// Puts `id` at `position` on level 0's vertex 0.
fn put(registry: &mut ObjectRegistry, id: ObjectId, position: Vec3) {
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

  put(&mut registry, far, Vec3::Z * (InventoryMut::PICKUP_REACH + 0.5));
  put(&mut registry, near, Vec3::Z * (InventoryMut::PICKUP_REACH - 0.5));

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

  put(&mut registry, rifle, Vec3::splat(100.0));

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

  put(&mut registry, owner, Vec3::new(3.0, 0.0, 4.0));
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
fn an_owner_without_an_eye_drops_on_the_floor_its_feet_stand_a_little_under() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let world: FixtureWorld = FixtureWorld {
    eye: None,
    ground: Some(0.05),
  };

  put(&mut registry, owner, Vec3::new(3.0, 0.0, 4.0));
  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory
      .edit()
      .apply(owner, drop(rifle), fixtures::scene(&mut registry, &world)),
    Ok(None)
  );
  assert_eq!(
    registry.get_records().get(rifle).map(|record| record.position),
    Some(Vec3::new(3.0, 0.05, 4.0))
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

  put(&mut registry, owner, Vec3::new(3.0, 0.0, 4.0));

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

/// The actor with a statue, a quest item, and a bolt, a persistent slot's item, and a rifle, each in its slot.
struct Kept {
  registry: ObjectRegistry,
  inventory: TestInventory,
  hooks: InventoryHooks,
  owner: ObjectId,
  statue: ObjectId,
  bolt: ObjectId,
  rifle: ObjectId,
}

impl Kept {
  /// The slot the statue stands in.
  const STATUE_SLOT: u8 = InventoryConfig::PISTOL_SLOT;

  fn new() -> Self {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let owner: ObjectId = actor(&mut registry);
    let [statue, bolt, rifle]: [ObjectId; 3] = [STATUE, BOLT, RIFLE].map(|section| item(&mut registry, section));

    put(&mut registry, owner, Vec3::ZERO);

    for taken in [bolt, rifle] {
      inventory.edit().take(&mut registry, owner, taken).expect("taken");
    }

    // Given and stood in a slot, as no one can take it.
    registry.transfer(statue, Some(owner), 0);
    inventory.edit().set_place(statue, ItemPlace::Slot(Self::STATUE_SLOT));

    Self {
      registry,
      inventory,
      hooks: InventoryHooks::default(),
      owner,
      statue,
      bolt,
      rifle,
    }
  }

  /// Replaces the drop guard with one answering `answer`, returning every drop it is told of as it is asked.
  fn guard(&mut self, answer: bool) -> Arc<Mutex<Vec<InventoryDrop>>> {
    let asked: Arc<Mutex<Vec<InventoryDrop>>> = Arc::default();
    let told: Arc<Mutex<Vec<InventoryDrop>>> = Arc::clone(&asked);

    self
      .hooks
      .before_drop
      .replace(Arc::new(move |_: &ObjectRegistry, drop: InventoryDrop| {
        told.lock().expect("the drops told").push(drop);

        answer
      }));

    asked
  }

  fn apply(&mut self, command: InventoryCommand) -> Result<Option<ItemUseAsk>, InventoryRefusal> {
    let world: FixtureWorld = FixtureWorld {
      eye: None,
      ground: None,
    };

    self.inventory.edit().apply(
      self.owner,
      command,
      InventorySceneMut {
        registry: &mut self.registry,
        world: &world,
        hooks: &self.hooks,
      },
    )
  }

  /// Takes `slot`'s item in hand, then drops what is in hand.
  fn drop_from(&mut self, slot: u8) -> Result<Option<ItemUseAsk>, InventoryRefusal> {
    if self.inventory.get().get_active_slot(self.owner) != slot {
      self.apply(InventoryCommand::Activate { slot }).expect("in hand");
    }

    self.apply(InventoryCommand::DropActive)
  }
}

#[test]
fn by_default_no_command_drops_a_quest_item_and_a_persistent_slots_is_dropped_by_name_alone() {
  let mut kept: Kept = Kept::new();

  assert_eq!(kept.apply(drop(kept.statue)), Err(InventoryRefusal::QuestItem));
  assert_eq!(kept.drop_from(Kept::STATUE_SLOT), Err(InventoryRefusal::QuestItem));
  assert_eq!(
    kept.drop_from(InventoryConfig::BOLT_SLOT),
    Err(InventoryRefusal::SlotPersistent)
  );
  assert_eq!(kept.registry.get_children(kept.owner).len(), 3);
  assert_eq!(kept.apply(drop(kept.bolt)), Ok(None));
  assert_eq!(kept.registry.get_parent(kept.bolt), None);
}

#[test]
fn a_drop_guard_lets_go_what_the_rule_keeps_told_the_rules_answer_once_a_command() {
  let mut kept: Kept = Kept::new();
  let asked: Arc<Mutex<Vec<InventoryDrop>>> = kept.guard(true);
  let owner: ObjectId = kept.owner;

  assert_eq!(kept.drop_from(InventoryConfig::BOLT_SLOT), Ok(None));
  assert_eq!(kept.apply(drop(kept.statue)), Ok(None));
  assert_eq!(kept.apply(drop(kept.rifle)), Ok(None));
  assert!(kept.registry.get_children(owner).is_empty());

  let told = |item: ObjectId, is_allowed: bool| InventoryDrop {
    owner,
    item,
    is_allowed,
  };

  assert_eq!(
    *asked.lock().expect("the drops told"),
    [told(kept.bolt, false), told(kept.statue, false), told(kept.rifle, true)]
  );
}

#[test]
fn a_drop_guard_keeps_an_ordinary_item_and_leaves_the_rules_own_refusals_as_they_are() {
  let mut kept: Kept = Kept::new();
  let asked: Arc<Mutex<Vec<InventoryDrop>>> = kept.guard(false);

  kept
    .apply(InventoryCommand::Activate {
      slot: InventoryConfig::RIFLE_SLOT,
    })
    .expect("in hand");

  let before: InventoryStores = kept.inventory.stores.clone();

  assert_eq!(kept.apply(drop(kept.rifle)), Err(InventoryRefusal::DropRefused));
  assert_eq!(
    kept.apply(InventoryCommand::DropActive),
    Err(InventoryRefusal::DropRefused)
  );
  assert_eq!(kept.apply(drop(kept.statue)), Err(InventoryRefusal::QuestItem));
  assert_eq!(kept.inventory.stores, before, "a refused drop changes no row");
  assert_eq!(kept.registry.get_children(kept.owner).len(), 3);
  assert_eq!(asked.lock().expect("the drops told").len(), 3);
}

#[test]
fn no_guard_is_asked_of_an_item_not_held_nor_by_a_drop_that_is_no_command() {
  let mut kept: Kept = Kept::new();
  let asked: Arc<Mutex<Vec<InventoryDrop>>> = kept.guard(false);
  let lying: ObjectId = item(&mut kept.registry, STATUE);
  let place: ObjectPlace = kept.registry.get_place(kept.owner).expect("the actor stands");

  assert_eq!(kept.apply(drop(lying)), Err(InventoryRefusal::NotHeld));
  assert_eq!(
    kept
      .inventory
      .edit()
      .drop_item(&mut kept.registry, kept.owner, kept.statue, place),
    Ok(())
  );
  assert!(asked.lock().expect("the drops told").is_empty());
}
