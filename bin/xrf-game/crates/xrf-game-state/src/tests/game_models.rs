//! A subscribed model's key moves whenever the model changes.

use std::fmt::Debug;

use xrf_game_contract::WeaponCommand;
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectBox, ObjectId, ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state};
use crate::fixtures::fixture_states::{LEVEL, player_control, player_id, record, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::condition::game_condition_model_read::GameConditionModelRead;
use crate::model::equipment::game_equipment_model_read::GameEquipmentModelRead;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::model::search::game_search_model_read::GameSearchModelRead;
use crate::model::weapon::game_weapon_model_read::GameWeaponModelRead;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

struct Seen<K, M> {
  key: K,
  model: M,
}

struct Watch<R: LoopModelRead<GameState>> {
  read: R,
  seen: Option<Seen<R::Key, R::Model>>,
}

impl<R> Watch<R>
where
  R: LoopModelRead<GameState>,
  R::Key: Debug,
  R::Model: PartialEq + Debug,
{
  fn new(read: R) -> Self {
    Self { read, seen: None }
  }

  /// An unmoved key must build an equal model. Returns whether the key moved.
  fn check(&mut self, state: &GameState) -> bool {
    let now: Seen<R::Key, R::Model> = Seen {
      key: self.read.find_key(state),
      model: self.read.build(state),
    };
    let is_moved: bool = match &self.seen {
      Some(seen) if seen.key == now.key => {
        assert_eq!(
          seen.model,
          now.model,
          "tick {}: the key {:?} stood still while its model changed",
          state.progress.time.get_tick(),
          now.key
        );

        false
      }
      _ => true,
    };

    self.seen = Some(now);

    is_moved
  }
}

#[derive(Clone, Copy, Debug, Default)]
struct Moved {
  weapon: bool,
  condition: bool,
  equipment: bool,
  inventory: bool,
  search: bool,
}

struct Models {
  weapon: Watch<GameWeaponModelRead>,
  condition: Watch<GameConditionModelRead>,
  equipment: Watch<GameEquipmentModelRead>,
  inventory: Watch<GameInventoryModelRead>,
  search: Watch<GameSearchModelRead>,
}

impl Models {
  fn new(stepper: &SyncTestStepper, holder: ObjectId) -> Self {
    let mut models: Self = Self {
      weapon: Watch::new(GameWeaponModelRead),
      condition: Watch::new(GameConditionModelRead),
      equipment: Watch::new(GameEquipmentModelRead { owner: player_id() }),
      inventory: Watch::new(GameInventoryModelRead { owner: player_id() }),
      search: Watch::new(GameSearchModelRead {
        owner: player_id(),
        holder,
      }),
    };

    models.check(stepper.get_state());

    models
  }

  fn check(&mut self, state: &GameState) -> Moved {
    Moved {
      weapon: self.weapon.check(state),
      condition: self.condition.check(state),
      equipment: self.equipment.check(state),
      inventory: self.inventory.check(state),
      search: self.search.check(state),
    }
  }

  /// Returns the keys moved on each tick whose events satisfy `told`.
  fn run(
    &mut self,
    stepper: &mut SyncTestStepper,
    commands: Vec<GameCommand>,
    count: u64,
    told: impl Fn(&[GameEvent]) -> bool,
  ) -> Vec<Moved> {
    let mut commands: Option<Vec<GameCommand>> = Some(commands);
    let mut moved: Vec<Moved> = Vec::new();

    for _ in 0..count {
      let events: Vec<GameEvent> = stepper.step(commands.take().unwrap_or_default());
      let now: Moved = self.check(stepper.get_state());

      if told(&events) {
        moved.push(now);
      }
    }

    moved
  }
}

fn create(game: &mut GameState, entity: &str, position: Vec3) -> ObjectId {
  let id: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        entity: EntityName::new(entity),
        ..record(String::from("held"), entity, position)
      },
      Some(*LEVEL),
    )
    .expect("an id");

  game.world.objects.bring_online(id, 0);

  id
}

#[test]
fn a_shot_and_a_hit_move_the_weapon_and_condition_keys_and_an_unmoved_key_builds_the_same_model() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (player_id(), 30));
    arm(&mut game, (stalker, 30));

    (game, stalker)
  });
  let mut models: Models = Models::new(&stepper, stalker);

  // The rifle drawn, then held still, then a pull and its release.
  models.run(&mut stepper, Vec::new(), 80, |_| false);

  let shots: Vec<Moved> = models.run(
    &mut stepper,
    vec![player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    }))],
    20,
    |events| {
      events
        .iter()
        .any(|event| matches!(event, GameEvent::Shot(shot) if shot.shooter == player_id()))
    },
  );

  models.run(
    &mut stepper,
    vec![player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: false,
    }))],
    40,
    |_| false,
  );

  let hits: Vec<Moved> = models.run(
    &mut stepper,
    vec![world_command(GameWorldCommand::Attack(GameAttackCommand {
      attacker: stalker.get_raw(),
      target: Some(player_id().get_raw()),
    }))],
    300,
    |events| {
      events
        .iter()
        .any(|event| matches!(event, GameEvent::Damage(damage) if damage.hit.target == player_id()))
    },
  );

  assert!(!shots.is_empty(), "the player fires");
  assert!(shots.iter().all(|moved| moved.weapon), "a shot moves the weapon key");
  assert!(
    shots.iter().all(|moved| !moved.equipment),
    "a shot changes nothing in a slot"
  );
  assert!(!hits.is_empty(), "the stalker hits the player");
  assert!(
    hits.iter().all(|moved| moved.condition),
    "a hit moves the condition key"
  );
}

#[test]
fn a_take_a_drop_and_a_search_move_the_inventory_and_search_keys_and_an_unmoved_key_builds_the_same_model() {
  let (mut stepper, (lying, holder, boxed)): (SyncTestStepper, (ObjectId, ObjectId, ObjectId)) =
    SyncTestStepper::new_with(|| {
      let mut game: GameState = armed_state();
      let lying: ObjectId = create(&mut game, "wpn_ak74", Vec3::new(0.0, 0.0, 1.0));
      let holder: ObjectId = create(&mut game, "inventory_box", Vec3::new(0.0, 0.0, 1.0));
      let boxed: ObjectId = create(&mut game, "ammo_5.45x39_fmj", Vec3::new(0.0, 0.0, 1.0));

      game.world.objects.set_box(holder, ObjectBox::default());
      game.world.objects.transfer(boxed, Some(holder), 0);

      (game, (lying, holder, boxed))
    });
  let mut models: Models = Models::new(&stepper, holder);

  models.run(&mut stepper, Vec::new(), 20, |_| false);

  let mut act = |models: &mut Models, command: InventoryCommand| -> Moved {
    let moved: Moved = models.run(
      &mut stepper,
      vec![player_control(GameControl::Inventory(command))],
      1,
      |_| true,
    )[0];

    // The later ticks are checked too.
    models.run(&mut stepper, Vec::new(), 20, |_| false);

    moved
  };

  let list_equipped = |models: &Models| -> Vec<String> {
    let seen = models.equipment.seen.as_ref().expect("a model read");

    seen.model.items.iter().map(|item| item.entity.to_string()).collect()
  };
  let equipped: Vec<String> = list_equipped(&models);
  let take: Moved = act(&mut models, InventoryCommand::Take { item: lying.get_raw() });
  let taken: Vec<String> = list_equipped(&models);
  let drop: Moved = act(&mut models, InventoryCommand::Drop { item: lying.get_raw() });
  let dropped: Vec<String> = list_equipped(&models);
  let searched: Moved = act(&mut models, InventoryCommand::Take { item: boxed.get_raw() });
  let put: Moved = act(
    &mut models,
    InventoryCommand::Put {
      holder: holder.get_raw(),
      item: boxed.get_raw(),
    },
  );
  let place: Option<ObjectPlace> = stepper.get_state().world.objects.get_place(lying);

  assert!(
    take.inventory && take.weapon,
    "a take moves the inventory key: {take:?}"
  );
  assert!(drop.inventory, "a drop moves the inventory key: {drop:?}");
  assert!(
    take.equipment && drop.equipment,
    "the rifle enters a slot and leaves it: {take:?}, {drop:?}"
  );
  assert_eq!(taken.len(), equipped.len() + 1, "{taken:?}");
  assert!(taken.iter().any(|item| item == "wpn_ak74"), "{taken:?}");
  assert_eq!(dropped, equipped);
  assert!(place.is_some(), "the rifle dropped lies in the world");
  assert!(
    searched.inventory && searched.search,
    "a take out of the box moves both keys: {searched:?}"
  );
  assert_eq!(list_equipped(&models), equipped, "rounds go to the pack, in no slot");
  assert!(put.inventory && put.search, "a put back moves both keys: {put:?}");
}
