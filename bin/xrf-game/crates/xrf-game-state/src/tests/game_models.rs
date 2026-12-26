//! Holds that the subscribed models' keys name everything they are built from: stepped tick by tick through a fight and
//! through taking, dropping and searching, a key unchanged from the tick before always builds the model it built then,
//! and a take, a drop, a shot and a hit each move the key of the model that shows them.

use std::fmt::Debug;

use xrf_game_contract::WeaponCommand;
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectBox, ObjectId, ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state};
use crate::fixtures::fixture_states::{LEVEL, player_control, player_id, record};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::condition::game_condition_model_read::GameConditionModelRead;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::model::search::game_search_model_read::GameSearchModelRead;
use crate::model::weapon::game_weapon_model_read::GameWeaponModelRead;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// A read's key with the model it built at one tick.
struct Seen<K, M> {
  key: K,
  model: M,
}

/// One read followed tick by tick: what it found last.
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

  /// Finds the read's key and builds its model in `state`, asserting a key equal to the last one built an equal model;
  /// answers whether the key moved.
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

/// Which keys moved over some ticks.
#[derive(Clone, Copy, Debug, Default)]
struct Moved {
  weapon: bool,
  condition: bool,
  inventory: bool,
  search: bool,
}

/// Every model presentation subscribes to, the search of `holder` by the player among them, stepped with the game.
struct Models {
  weapon: Watch<GameWeaponModelRead>,
  condition: Watch<GameConditionModelRead>,
  inventory: Watch<GameInventoryModelRead>,
  search: Watch<GameSearchModelRead>,
}

impl Models {
  /// Follows the models of `stepper`'s game from where it stands, searching `holder`.
  fn new(stepper: &SyncTestStepper, holder: ObjectId) -> Self {
    let mut models: Self = Self {
      weapon: Watch::new(GameWeaponModelRead),
      condition: Watch::new(GameConditionModelRead),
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
      inventory: self.inventory.check(state),
      search: self.search.check(state),
    }
  }

  /// Steps `stepper` `count` ticks taking `commands` at the first, checking every model after each; answers which keys
  /// moved on each tick whose events `told` picks.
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

/// Creates an online object of `section` and `class` on the played level at `position`.
fn create(game: &mut GameState, section: &str, class: ClsId, position: Vec3) -> ObjectId {
  let id: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        section: String::from(section),
        ..record(String::from("held"), class, position, ObjectRecord::NO_SPAWN_ID)
      },
      Some(LEVEL),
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
    vec![GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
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
      let lying: ObjectId = create(&mut game, "wpn_ak74", ClsId::WpAk74, Vec3::new(0.0, 0.0, 1.0));
      let holder: ObjectId = create(&mut game, "inventory_box", ClsId::SInvBox, Vec3::new(0.0, 0.0, 1.0));
      let boxed: ObjectId = create(&mut game, "ammo_5.45x39_fmj", ClsId::AmmoS, Vec3::new(0.0, 0.0, 1.0));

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

    // The ticks after it, each still checked.
    models.run(&mut stepper, Vec::new(), 20, |_| false);

    moved
  };

  let take: Moved = act(&mut models, InventoryCommand::Take { item: lying.get_raw() });
  let drop: Moved = act(&mut models, InventoryCommand::Drop { item: lying.get_raw() });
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
  assert!(place.is_some(), "the rifle dropped lies in the world");
  assert!(
    searched.inventory && searched.search,
    "a take out of the box moves both keys: {searched:?}"
  );
  assert!(put.inventory && put.search, "a put back moves both keys: {put:?}");
}
