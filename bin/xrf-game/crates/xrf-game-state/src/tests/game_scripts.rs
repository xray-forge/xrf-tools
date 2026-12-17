//! Holds that scripts reach the world at its seams as monolith's do: a before-hit guard vetoes and rewrites the hit
//! in place, reads its own writes, kills by setting health and creates an object whose id and position it reads at
//! once; what scripts keep per object moves the digest; callbacks fire on shots, hits and deaths, binders update each
//! tick, and a session with script data steps to the same digests every time.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_archive::StateReadNote;
use xrf_game_contract::{Hit, MovementAction, MovementInputKind};
use xrf_game_health::CreatureDeath;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{MovementEvent, MovementInput};
use xrf_game_objects::ObjectId;
use xrf_game_script::{CallbackKind, ScriptBinder, ScriptValue};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{ATTACK_TICKS, add_shooter, arm, armed_state, attack, run};
use crate::fixtures::fixture_digests::{assert_same_digests, take_digests};
use crate::fixtures::fixture_states::{player_control, player_id, walking_state};
use crate::script::before_hit_guards::BeforeHitGuard;
use crate::script::game_object_api::GameObjectApi;
use crate::script::movement_listeners::MovementListener;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::{BinderUpdate, ScriptCallback};
use crate::script::script_event::ScriptEvent;
use crate::script::script_function::ScriptFunction;
use crate::script::script_module::ScriptModule;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Returns a module defining the actor's before-hit guard as `guard`.
fn actor_guard(guard: Arc<BeforeHitGuard>) -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::default();

  module.set_function("CActor__BeforeHitCallback", ScriptFunction::BeforeHit(guard));

  module
}

/// The armed game with an armed stalker standing to shoot the player, its hooks resolved from `module`.
fn scripted(module: &ScriptModule) -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));
  game.hooks = ResolvedHooks::resolve(module).expect("the script's hooks");

  (game, stalker)
}

/// Steps `game`, ten milliseconds a tick.
fn new_stepper(game: GameState) -> LoopStepper<GameState> {
  LoopStepper::new(Duration::from_millis(10), game)
}

/// Runs the stalker's attack on the player under `module`, answering the stepped game and the attack's events.
fn attacked(module: &ScriptModule) -> (LoopStepper<GameState>, Vec<GameEvent>) {
  let (game, stalker): (GameState, ObjectId) = scripted(module);
  let mut stepper: LoopStepper<GameState> = new_stepper(game);
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);

  (stepper, events)
}

/// Returns the damages the player took in `events`, as (hit power, health lost).
fn player_damages(events: &[GameEvent]) -> Vec<(f32, f32)> {
  events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() => Some((damage.hit.power, damage.lost)),
      _ => None,
    })
    .collect()
}

/// Returns the value `game` keeps on `object` as `name`.
fn value<'a>(game: &'a GameState, (object, name): (ObjectId, &str)) -> Option<&'a ScriptValue> {
  game
    .world
    .stores
    .scripts
    .values
    .get(object)
    .and_then(|values| values.get(name))
}

fn health(game: &GameState, object: ObjectId) -> f32 {
  game
    .world
    .objects
    .get_creatures()
    .get(object)
    .map_or(f32::NAN, |creature| creature.health)
}

#[test]
fn a_guard_vetoes_every_hit_so_the_player_takes_none() {
  let (stepper, events): (LoopStepper<GameState>, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|_: &mut GameObjectApi<'_>, _: &mut Hit| false)));
  let game: &GameState = stepper.get_state();
  let shots: usize = events
    .iter()
    .filter(|event| matches!(event, GameEvent::Shot(_)))
    .count();

  assert_eq!(shots, 6, "the stalker pulls through its whole attack");
  assert_eq!(player_damages(&events), [], "no hit reaches the player");
  assert_eq!(health(game, player_id()), 1.0);
}

#[test]
fn a_guard_rewrites_a_hits_power_in_place() {
  let (stepper, events): (LoopStepper<GameState>, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|_: &mut GameObjectApi<'_>, hit: &mut Hit| {
      hit.power = 0.1;

      true
    })));
  let damages: Vec<(f32, f32)> = player_damages(&events);

  assert_eq!(damages.len(), 6, "every pull hits, none kills");
  assert!(
    damages
      .iter()
      .all(|(power, lost)| *power == 0.1 && (lost - 0.1).abs() < 1e-6),
    "each hit takes the rewritten power: {damages:?}"
  );
  assert!((health(stepper.get_state(), player_id()) - 0.4).abs() < 1e-5);
}

#[test]
fn a_guard_reads_the_health_it_set_in_the_same_call() {
  let (stepper, events): (LoopStepper<GameState>, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|api: &mut GameObjectApi<'_>, hit: &mut Hit| {
      let target: ObjectId = hit.target;

      if api.get_value(target, "was_alive").is_none() {
        let was_alive: bool = api.is_alive(target);

        api.set_health(target, 0.0);

        let is_alive: bool = api.is_alive(target);

        api.set_value(target, "was_alive", ScriptValue::Bool(was_alive));
        api.set_value(target, "is_alive", ScriptValue::Bool(is_alive));
      }

      false
    })));
  let game: &GameState = stepper.get_state();

  assert_eq!(value(game, (player_id(), "was_alive")), Some(&ScriptValue::Bool(true)));
  assert_eq!(value(game, (player_id(), "is_alive")), Some(&ScriptValue::Bool(false)));
  assert_eq!(health(game, player_id()), 0.0);
  assert_eq!(player_damages(&events), [], "the guard refused the hit it killed with");

  let deaths: Vec<&CreatureDeath> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Death(death) => Some(death),
      _ => None,
    })
    .collect();

  assert_eq!(
    deaths,
    [&CreatureDeath {
      creature: player_id(),
      killer: None,
      weapon: None,
    }],
    "health tells the death once, with no hit through to name a killer"
  );
}

#[test]
fn a_guard_creates_a_weapon_and_reads_its_id_and_position_at_once() {
  let (stepper, _): (LoopStepper<GameState>, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|api: &mut GameObjectApi<'_>, hit: &mut Hit| {
      let target: ObjectId = hit.target;

      if api.get_value(target, "created").is_none() {
        let created: ObjectId = api.create("wpn_ak74", Vec3::new(1.0, 2.0, 3.0)).expect("a rifle");
        let at: Vec3 = api.get_position(created).expect("its position");

        api.set_value(target, "created", ScriptValue::Id(created));
        api.set_value(target, "created_at", ScriptValue::Vector(at));
      }

      true
    })));
  let game: &GameState = stepper.get_state();
  let Some(&ScriptValue::Id(created)) = value(game, (player_id(), "created")) else {
    panic!("the guard kept the created id");
  };

  assert_eq!(
    value(game, (player_id(), "created_at")),
    Some(&ScriptValue::Vector(Vec3::new(1.0, 2.0, 3.0)))
  );
  assert!(
    game.world.objects.get_items().get(created).is_some(),
    "its item row joined"
  );
  assert!(
    game.world.objects.get_weapons().get(created).is_some(),
    "its weapon row joined"
  );
  assert!(
    game.world.objects.is_online(created),
    "it came online when the yield ended"
  );
}

/// A module whose actor guard binds the player to a binder class, writes its saved bytes and a named value, and whose
/// binder counts its updates.
fn binding() -> ScriptModule {
  let mut module: ScriptModule = actor_guard(Arc::new(|api: &mut GameObjectApi<'_>, hit: &mut Hit| {
    let target: ObjectId = hit.target;

    api.bind(target, "actor_binder");
    api.set_binder_data(target, vec![7, 7]);
    let draw: f64 = api.draw();

    api.set_value(target, "draw", ScriptValue::Number(draw));

    true
  }));

  module.set_function(
    "actor_binder",
    ScriptFunction::Binder(Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
      let updates: f64 = match api.get_value(object, "updates") {
        Some(ScriptValue::Number(updates)) => *updates,
        _ => 0.0,
      };

      api.set_value(object, "updates", ScriptValue::Number(updates + 1.0));
    }) as Arc<BinderUpdate>),
  );

  module
}

#[test]
fn a_guards_binder_bytes_and_named_values_move_the_digest_and_its_binder_updates() {
  let (bound, _): (LoopStepper<GameState>, Vec<GameEvent>) = attacked(&binding());
  let (passed, _): (LoopStepper<GameState>, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|_: &mut GameObjectApi<'_>, _: &mut Hit| true)));
  let (bound, passed): (&GameState, &GameState) = (bound.get_state(), passed.get_state());
  let binders: &Store<ScriptBinder, Persistent> = &bound.world.stores.scripts.binders;

  assert_eq!(
    binders.get(player_id()),
    Some(&ScriptBinder {
      class: String::from("actor_binder"),
      saved: vec![7, 7],
    })
  );
  assert!(
    matches!(value(bound, (player_id(), "draw")), Some(ScriptValue::Number(draw)) if (0.0..1.0).contains(draw)),
    "the guard drew from its script stream"
  );
  assert!(
    matches!(value(bound, (player_id(), "updates")), Some(ScriptValue::Number(updates)) if *updates > 0.0),
    "the binder updated each tick after binding"
  );
  assert_ne!(GameStateDigest::of(0, bound), GameStateDigest::of(0, passed));
}

/// How often `object`'s `actor_binder` updated it in `game`.
fn count_updates(game: &GameState, object: ObjectId) -> f64 {
  match value(game, (object, "updates")) {
    Some(ScriptValue::Number(updates)) => *updates,
    _ => 0.0,
  }
}

/// Puts the save `body` in place of `stepper`'s state, as a load between ticks does, at the tick it was saved.
fn load(stepper: &mut LoopStepper<GameState>, (tick, body): (u64, &[u8])) {
  stepper
    .restore(tick, |game: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(body)?;

      assert!(notes.is_empty(), "{notes:?}");

      game.load_saved(saved)
    })
    .expect("loaded");
}

/// A load updates the objects the save bound, in the game that saved it and in a new one, and none bound since; the
/// callbacks set since are gone with their state, and a class no script defines leaves its object bound and not
/// updated.
#[test]
fn a_load_updates_the_objects_the_save_bound_and_none_bound_since() {
  let (mut game, stalker): (GameState, ObjectId) = scripted(&binding());

  assert!(game.open_scripts(0).bind(player_id(), "actor_binder"));

  let mut stepper: LoopStepper<GameState> = new_stepper(game);

  run(&mut stepper, Vec::new(), 2);

  let tick: u64 = stepper.get_time().tick;
  let state: &GameState = stepper.get_state();
  let body: Vec<u8> = state
    .take_saved()
    .encode(&state.static_data.get_state_keys())
    .expect("a save");

  assert_eq!(count_updates(state, player_id()), 2.0);

  stepper
    .restore(tick, |game: &mut GameState| {
      let mut api: GameObjectApi<'_> = game.open_scripts(tick);

      assert!(api.bind(stalker, "actor_binder"));
      assert!(api.set_callback(stalker, CallbackKind::Hit, Some(Arc::new(|_, _, _| {}))));

      Ok(())
    })
    .expect("bound");
  run(&mut stepper, Vec::new(), 1);
  assert_eq!(count_updates(stepper.get_state(), stalker), 1.0);

  load(&mut stepper, (tick, &body));
  assert!(stepper.get_state().script_callbacks.is_empty());
  run(&mut stepper, Vec::new(), 3);
  assert_eq!(count_updates(stepper.get_state(), player_id()), 5.0, "in place");
  assert_eq!(count_updates(stepper.get_state(), stalker), 0.0, "bound only since");

  let mut opened: LoopStepper<GameState> = new_stepper(scripted(&binding()).0);

  load(&mut opened, (tick, &body));
  run(&mut opened, Vec::new(), 3);
  assert_eq!(count_updates(opened.get_state(), player_id()), 5.0, "in a new state");

  let mut unscripted: LoopStepper<GameState> = new_stepper(scripted(&ScriptModule::default()).0);

  load(&mut unscripted, (tick, &body));
  run(&mut unscripted, Vec::new(), 3);
  assert_eq!(count_updates(unscripted.get_state(), player_id()), 2.0, "no such class");
  assert!(
    unscripted
      .get_state()
      .world
      .stores
      .scripts
      .binders
      .contains(player_id())
  );
}

#[test]
fn callbacks_fire_on_each_shot_hit_and_death() {
  let mut module: ScriptModule = ScriptModule::default();
  let count = |name: &'static str| {
    Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      let count: f64 = match api.get_value(object, name) {
        Some(ScriptValue::Number(count)) => *count,
        _ => 0.0,
      };

      api.set_value(object, name, ScriptValue::Number(count + 1.0));
    }) as Arc<ScriptCallback>
  };

  module.add_callback("weapon_fired", count("fired"));
  module.add_callback("hit", count("hit"));
  module.add_callback(
    "death",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
      if let ScriptEvent::Death { killer: Some(killer) } = event {
        api.set_value(object, "killer", ScriptValue::Id(*killer));
      }
    }),
  );

  let (game, stalker): (GameState, ObjectId) = scripted(&module);
  let mut stepper: LoopStepper<GameState> = new_stepper(game);

  attack(&mut stepper, stalker);

  let game: &GameState = stepper.get_state();

  // The second hit kills the player, so the stalker fires twice.
  assert_eq!(value(game, (stalker, "fired")), Some(&ScriptValue::Number(2.0)));
  assert_eq!(value(game, (player_id(), "hit")), Some(&ScriptValue::Number(2.0)));
  assert_eq!(value(game, (player_id(), "killer")), Some(&ScriptValue::Id(stalker)));
}

#[test]
fn an_objects_own_callback_fires_on_its_hits_and_its_kind_is_saved() {
  let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::default());
  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  api.set_callback(
    player_id(),
    CallbackKind::Hit,
    Some(Arc::new(
      |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
        api.set_health(object, 1.0);
      },
    )),
  );
  api.close();

  assert!(
    game
      .world
      .stores
      .scripts
      .callbacks
      .get(player_id())
      .is_some_and(|set| set.contains(CallbackKind::Hit))
  );

  let mut stepper: LoopStepper<GameState> = new_stepper(game);

  attack(&mut stepper, stalker);

  // Each hit's callback heals the player, so it never dies and the stalker pulls through its attack.
  assert_eq!(health(stepper.get_state(), player_id()), 1.0);
}

#[test]
fn refuses_a_function_no_hook_of_its_shape_takes() {
  let guard = || ScriptFunction::BeforeHit(Arc::new(|_: &mut GameObjectApi<'_>, _: &mut Hit| true));
  let callback = || ScriptFunction::Callback(Arc::new(|_: &mut GameObjectApi<'_>, _: ObjectId, _: &ScriptEvent| {}));
  let resolve = |name: &str, function: ScriptFunction| {
    let mut module: ScriptModule = ScriptModule::default();

    module.set_function(name, function);

    ResolvedHooks::resolve(&module).map(|_| ())
  };
  let mut unknown_kind: ScriptModule = ScriptModule::default();

  unknown_kind.add_callback("on_weapon_fired", Arc::new(|_, _, _| {}));

  assert!(resolve("CAI_Stalker__BeforeHitCallback", guard()).is_ok());
  assert!(resolve("CPseudo__BeforeHitCallback", guard()).is_err(), "no such hook");
  assert!(
    resolve("CActor__BeforeHitCallback", callback()).is_err(),
    "the wrong shape"
  );
  assert!(ResolvedHooks::resolve(&unknown_kind).is_err(), "no such callback kind");
}

/// The attack order the scripted sessions take at their first tick.
fn attack_order(stalker: ObjectId) -> Vec<GameCommand> {
  vec![GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
    attacker: stalker.get_raw(),
    target: Some(player_id().get_raw()),
  }))]
}

/// Steps the stalker's attack under the binding module, returning its state's digests on the way.
fn step_binding() -> Vec<GameStateDigests> {
  let (game, stalker): (GameState, ObjectId) = scripted(&binding());
  let mut stepper: LoopStepper<GameState> = new_stepper(game);
  let mut digests: Vec<GameStateDigests> = Vec::new();

  for tick in 0..ATTACK_TICKS {
    let commands: Vec<GameCommand> = if tick == 0 { attack_order(stalker) } else { Vec::new() };

    stepper.step(commands).expect("a step");
    digests.extend(take_digests(&stepper));
  }

  digests
}

#[test]
fn steps_a_session_with_script_data_to_the_same_digests_every_time() {
  assert_same_digests(&step_binding(), &step_binding(), ATTACK_TICKS);
}

/// Counts each actor movement event a listener hears under `name` in the actor's script value `name`.
fn counting_listener(module: &mut ScriptModule, name: &'static str) {
  let listener: Arc<MovementListener> = Arc::new(move |api: &mut GameObjectApi<'_>, _: &MovementEvent| {
    let heard: f64 = match api.get_value(player_id(), name) {
      Some(ScriptValue::Number(heard)) => *heard,
      _ => 0.0,
    };

    api.set_value(player_id(), name, ScriptValue::Number(heard + 1.0));
  });

  module.set_function(name, ScriptFunction::Movement(listener));
}

/// The actor's jump and its landing reach the scripts listening by monolith's names, with the world open: what each
/// writes lands at once, once a jump.
#[test]
fn tells_the_actors_jump_and_landing_to_their_listeners_with_the_world_open() {
  let mut module: ScriptModule = ScriptModule::default();

  counting_listener(&mut module, "CActor_on_jump");
  counting_listener(&mut module, "CActor_on_land");

  let mut game: GameState = walking_state();

  game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");

  let mut stepper: LoopStepper<GameState> = new_stepper(game);
  let jump = |is_pressed: bool| {
    player_control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Up,
        is_pressed,
      },
    }))
  };

  run(&mut stepper, Vec::new(), 20);
  run(&mut stepper, vec![jump(true)], 1);
  run(&mut stepper, vec![jump(false)], 200);

  let heard = |name: &str| {
    stepper
      .get_state()
      .world
      .stores
      .scripts
      .values
      .get(player_id())
      .and_then(|values| values.get(name).cloned())
  };

  assert_eq!(heard("CActor_on_jump"), Some(ScriptValue::Number(1.0)));
  assert_eq!(heard("CActor_on_land"), Some(ScriptValue::Number(1.0)));
}
