//! Scripts reach the world through guards, callbacks and binders, as in the engine.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_behaviour::CreatureStaggerDefinition;
use xrf_game_contract::{CreatureRequests, DamageTypeId, Hit, HitRequest, MovementAction, MovementInputKind};
use xrf_game_health::CreatureDeath;
use xrf_game_movement::{MovementEvent, MovementInput};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_script::{
  BeforeHitGuard, BinderUpdate, CreatureError, EntityQuery, GameAction, GameActionError, GameCondition, GameObjectApi,
  GameValueQuery, HealthQuery, IsAliveCondition, KnockDownAction, LaunchAction, MovementListener, PositionQuery,
  ResurrectAction, ScriptBinder, ScriptCallback, ScriptEvent, ScriptEventKind, ScriptFunction, ScriptModule,
  ScriptValue, SetHealthAction, StaggerAction, VelocitySpace,
};
use xrf_game_weapons::WeaponMisfireModifier;
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state, attack};
use crate::fixtures::fixture_states::{player_control, player_id, run_action, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

fn actor_guard(guard: Arc<BeforeHitGuard>) -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::default();

  module.set_function("CActor__BeforeHitCallback", ScriptFunction::BeforeHit(guard));

  module
}

fn scripted(module: &ScriptModule) -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));
  game.hooks = ResolvedHooks::resolve(module).expect("the script's hooks");

  (game, stalker)
}

fn attacked(module: &ScriptModule) -> (SyncTestStepper, Vec<GameEvent>) {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| scripted(module));
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);

  (stepper, events)
}

/// Pairs of hit power and health lost.
fn player_damages(events: &[GameEvent]) -> Vec<(f32, f32)> {
  events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() => Some((damage.hit.power, damage.harm.lost)),
      _ => None,
    })
    .collect()
}

fn value<'a>(game: &'a GameState, object: ObjectId, name: &str) -> Option<&'a ScriptValue> {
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
  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) =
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
  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) =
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
  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|api: &mut GameObjectApi<'_>, hit: &mut Hit| {
      let target: ObjectId = hit.target;

      if api.get_value(target, "was_alive").is_none() {
        let was_alive: bool = IsAliveCondition {}.holds(&api.get_query_context(), target);

        SetHealthAction { health: 0.0 }.run(api, target).expect("a creature");

        let is_alive: bool = IsAliveCondition {}.holds(&api.get_query_context(), target);

        api.set_value(target, "was_alive", ScriptValue::Bool(was_alive));
        api.set_value(target, "is_alive", ScriptValue::Bool(is_alive));
      }

      false
    })));
  let game: &GameState = stepper.get_state();

  assert_eq!(value(game, player_id(), "was_alive"), Some(&ScriptValue::Bool(true)));
  assert_eq!(value(game, player_id(), "is_alive"), Some(&ScriptValue::Bool(false)));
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
  let (stepper, _): (SyncTestStepper, Vec<GameEvent>) =
    attacked(&actor_guard(Arc::new(|api: &mut GameObjectApi<'_>, hit: &mut Hit| {
      let target: ObjectId = hit.target;

      if api.get_value(target, "created").is_none() {
        let created: ObjectId = api
          .create(&EntityName::new("wpn_ak74"), Vec3::new(1.0, 2.0, 3.0))
          .expect("a rifle");
        let at: Vec3 = PositionQuery {}
          .find(&api.get_query_context(), created)
          .expect("its position");

        api.set_value(target, "created", ScriptValue::Id(created));
        api.set_value(target, "created_at", ScriptValue::Vector(at));
      }

      true
    })));
  let game: &GameState = stepper.get_state();
  let Some(&ScriptValue::Id(created)) = value(game, player_id(), "created") else {
    panic!("the guard kept the created id");
  };

  assert_eq!(
    value(game, player_id(), "created_at"),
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

/// The guard binds the player to a binder that counts its updates, and writes its saved bytes and a value.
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
  let (bound, _): (SyncTestStepper, Vec<GameEvent>) = attacked(&binding());
  let (passed, _): (SyncTestStepper, Vec<GameEvent>) =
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
    matches!(value(bound, player_id(), "draw"), Some(ScriptValue::Number(draw)) if (0.0..1.0).contains(draw)),
    "the guard drew from its script stream"
  );
  assert!(
    matches!(value(bound, player_id(), "updates"), Some(ScriptValue::Number(updates)) if *updates > 0.0),
    "the binder updated each tick after binding"
  );
  assert_ne!(GameStateDigest::of(0, bound), GameStateDigest::of(0, passed));
}

fn count_updates(game: &GameState, object: ObjectId) -> f64 {
  match value(game, object, "updates") {
    Some(ScriptValue::Number(updates)) => *updates,
    _ => 0.0,
  }
}

/// Callbacks set later are gone, and an object whose class no script defines stays bound without updates.
#[test]
fn a_load_updates_the_objects_the_save_bound_and_none_bound_since() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, stalker): (GameState, ObjectId) = scripted(&binding());

    assert!(game.open_scripts(0).bind(player_id(), "actor_binder"));

    (game, stalker)
  });

  stepper.run([], 2);

  let tick: u64 = stepper.get_time().tick;
  let body: Vec<u8> = stepper.save();

  assert_eq!(count_updates(stepper.get_state(), player_id()), 2.0);

  stepper.edit(|game, tick| {
    let mut api: GameObjectApi<'_> = game.open_scripts(tick);

    assert!(api.bind(stalker, "actor_binder"));
    assert!(api.set_callback(stalker, ScriptEventKind::Hit, Some(Arc::new(|_, _, _| {}))));
  });
  stepper.run([], 1);
  assert_eq!(count_updates(stepper.get_state(), stalker), 1.0);

  stepper.load(tick, &body);
  assert!(stepper.get_state().script_callbacks.is_empty());
  stepper.run([], 3);
  assert_eq!(count_updates(stepper.get_state(), player_id()), 5.0, "in place");
  assert_eq!(count_updates(stepper.get_state(), stalker), 0.0, "bound only since");

  let mut opened: SyncTestStepper = SyncTestStepper::new(|| scripted(&binding()).0);

  opened.load(tick, &body);
  opened.run([], 3);
  assert_eq!(count_updates(opened.get_state(), player_id()), 5.0, "in a new state");

  let mut unscripted: SyncTestStepper = SyncTestStepper::new(|| scripted(&ScriptModule::default()).0);

  unscripted.load(tick, &body);
  unscripted.run([], 3);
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

  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| scripted(&module));

  attack(&mut stepper, stalker);

  let game: &GameState = stepper.get_state();

  // The second hit kills the player, so the stalker fires twice.
  assert_eq!(value(game, stalker, "fired"), Some(&ScriptValue::Number(2.0)));
  assert_eq!(value(game, player_id(), "hit"), Some(&ScriptValue::Number(2.0)));
  assert_eq!(value(game, player_id(), "killer"), Some(&ScriptValue::Id(stalker)));
}

#[test]
fn a_shot_that_jams_tells_the_rounds_it_left_and_then_the_jam() {
  let mut module: ScriptModule = ScriptModule::default();
  let tell: Arc<ScriptCallback> = Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
    let told: String = match event {
      ScriptEvent::WeaponFired { rounds, .. } => format!("{rounds} left"),
      _ => String::from("jammed"),
    };
    let before: String = match api.get_value(object, "told") {
      Some(ScriptValue::String(before)) => format!("{before}, "),
      _ => String::new(),
    };

    api.set_value(object, "told", ScriptValue::String(before + &told));
  });

  module.add_callback("weapon_jammed", Arc::clone(&tell));
  module.add_callback("weapon_fired", tell);

  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, stalker): (GameState, ObjectId) = scripted(&module);

    game
      .hooks
      .weapons
      .misfire
      .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId, _: f32| -> f32 { 1.0 }) as Arc<WeaponMisfireModifier>);

    (game, stalker)
  });

  attack(&mut stepper, stalker);

  assert_eq!(
    value(stepper.get_state(), stalker, "told"),
    Some(&ScriptValue::String(String::from("29 left, jammed")))
  );
}

#[test]
fn an_objects_own_callback_fires_on_its_hits_and_its_kind_is_saved() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_unsaved(|| {
    let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::default());
    let mut api: GameObjectApi<'_> = game.open_scripts(0);

    api.set_callback(
      player_id(),
      ScriptEventKind::Hit,
      Some(Arc::new(
        |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
          SetHealthAction { health: 1.0 }.run(api, object).expect("a creature");
        },
      )),
    );
    api.close();

    (game, stalker)
  });

  assert!(
    stepper
      .get_state()
      .world
      .stores
      .scripts
      .callbacks
      .get(player_id())
      .is_some_and(|set| set.contains(ScriptEventKind::Hit))
  );

  attack(&mut stepper, stalker);

  // Each hit's callback heals the player, so it survives the whole attack.
  assert_eq!(health(stepper.get_state(), player_id()), 1.0);
}

/// Strikes the stalker dead with `module`'s scripts in the game, and steps past its death.
fn killed(module: &ScriptModule) -> (SyncTestStepper, ObjectId) {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| scripted(module));

  stepper.edit(|game, tick| {
    let damage_type: DamageTypeId = game
      .static_data
      .damage_types
      .get_names()
      .find("bullet")
      .expect("a damage type");

    game
      .world
      .stores
      .requests
      .get_mut_or_default(stalker, tick)
      .hits
      .push(HitRequest {
        owner: player_id(),
        damage_type,
        power: 50.0,
        armor_piercing: 0.0,
        bone: None,
      });
  });
  stepper.run([], 2);

  (stepper, stalker)
}

fn is_corpse(stepper: &SyncTestStepper, object: ObjectId) -> bool {
  stepper.get_state().world.stores.corpses.contains(object)
}

#[test]
fn only_resurrection_brings_the_dead_back_and_it_ends_the_corpse_and_its_wounds() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = killed(&ScriptModule::default());

  assert!(is_corpse(&stepper, stalker));
  assert!(stepper.get_state().world.stores.health.wounds.contains(stalker));
  assert_eq!(
    stepper.step_refused(run_action("set_health", Some(stalker), &[("health", "1")])),
    GameError::Action(GameActionError::Creature(CreatureError::Dead {
      object: stalker.get_raw()
    }))
  );

  stepper.run([run_action("resurrect", Some(stalker), &[("health", "0.5")])], 1);

  assert_eq!(health(stepper.get_state(), stalker), 0.5);
  assert!(!is_corpse(&stepper, stalker));
  assert!(!stepper.get_state().world.stores.health.wounds.contains(stalker));

  stepper.run([run_action("resurrect", Some(stalker), &[])], 1);
  assert_eq!(
    health(stepper.get_state(), stalker),
    0.5,
    "the living are left as they are"
  );
}

/// Its death is told, but it leaves no loot and no corpse.
#[test]
fn a_stalker_resurrected_as_it_dies_leaves_no_corpse() {
  let mut module: ScriptModule = ScriptModule::default();

  module.add_callback(
    "death",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      ResurrectAction { health: 1.0 }.run(api, object).expect("a creature");
    }),
  );

  let (stepper, stalker): (SyncTestStepper, ObjectId) = killed(&module);

  assert_eq!(health(stepper.get_state(), stalker), 1.0);
  assert!(!is_corpse(&stepper, stalker));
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
  let mut unknown_event: ScriptModule = ScriptModule::default();

  unknown_event.add_callback("trade_start", Arc::new(|_, _, _| {}));

  assert!(resolve("CAI_Stalker__BeforeHitCallback", guard()).is_ok());
  assert!(resolve("CPseudo__BeforeHitCallback", guard()).is_err(), "no such hook");
  assert!(
    resolve("CActor__BeforeHitCallback", callback()).is_err(),
    "the wrong shape"
  );
  assert!(
    ResolvedHooks::resolve(&unknown_event).is_err(),
    "the game tells no such event"
  );
}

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

/// Writes of a listener apply at once, once per jump.
#[test]
fn tells_the_actors_jump_and_landing_to_their_listeners_with_the_world_open() {
  let mut module: ScriptModule = ScriptModule::default();

  counting_listener(&mut module, "CActor_on_jump");
  counting_listener(&mut module, "CActor_on_land");

  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = walking_state();

    game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");

    game
  });
  let jump = |is_pressed: bool| {
    player_control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action {
        action: MovementAction::Up,
        is_pressed,
      },
    }))
  };

  stepper.run([], 20);
  stepper.run([jump(true)], 1);
  stepper.run([jump(false)], 200);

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

fn staggers() -> Arc<BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>> {
  Arc::new(BTreeMap::from([(
    EntityName::new("stalker"),
    Arc::new(CreatureStaggerDefinition::default()),
  )]))
}

/// Each action's change is in the game at once, or in the request its system takes next.
#[test]
fn runs_each_declared_function_on_a_creature_and_refuses_an_object_that_is_none() {
  let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::default());
  let up: Vec3 = Vec3::new(0.0, 4.0, 0.0);

  static_data_mut(&mut game).staggers = staggers();

  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let rifle: ObjectId = api.create(&EntityName::new("wpn_ak74"), Vec3::ZERO).expect("a rifle");

  assert_eq!(SetHealthAction { health: 0.5 }.run(&mut api, stalker), Ok(()));
  assert_eq!(HealthQuery {}.find(&api.get_query_context(), stalker), Some(0.5));
  assert_eq!(
    LaunchAction {
      velocity: up,
      space: VelocitySpace::World
    }
    .run(&mut api, stalker),
    Ok(())
  );
  assert_eq!(
    KnockDownAction {
      velocity: -up,
      space: VelocitySpace::World
    }
    .run(&mut api, stalker),
    Ok(())
  );
  assert_eq!(StaggerAction {}.run(&mut api, stalker), Ok(()));

  assert_eq!(
    EntityQuery {}.find(&api.get_query_context(), rifle).as_deref(),
    Some("wpn_ak74")
  );
  assert!(!IsAliveCondition {}.holds(&api.get_query_context(), rifle));
  assert_eq!(HealthQuery {}.find(&api.get_query_context(), rifle), None);
  let no_creature: Result<(), GameActionError> = Err(GameActionError::Creature(CreatureError::NotCreature {
    object: rifle.get_raw(),
  }));

  assert_eq!(SetHealthAction { health: 1.0 }.run(&mut api, rifle), no_creature);
  assert_eq!(
    StaggerAction {}.run(&mut api, rifle),
    Err(GameActionError::Creature(CreatureError::NeverStaggers {
      object: rifle.get_raw()
    }))
  );
  api.close();

  assert_eq!(
    game.world.stores.requests.get(stalker),
    Some(&CreatureRequests {
      launch: Some(up),
      knockdown: Some(-up),
      stagger: true,
      ..CreatureRequests::default()
    })
  );
  assert!(game.world.stores.requests.get(rifle).is_none());
}

/// No system steps an offline creature, so a request would be lost; its health is kept offline too.
#[test]
fn refuses_to_move_an_offline_creature_but_sets_its_health() {
  let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::default());

  game.world.objects.take_offline(stalker);
  static_data_mut(&mut game).staggers = staggers();

  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let offline: Result<(), GameActionError> = Err(GameActionError::Creature(CreatureError::Offline {
    object: stalker.get_raw(),
  }));

  assert_eq!(
    LaunchAction {
      velocity: Vec3::Y,
      space: VelocitySpace::World
    }
    .run(&mut api, stalker),
    offline
  );
  assert_eq!(
    KnockDownAction {
      velocity: Vec3::Y,
      space: VelocitySpace::World
    }
    .run(&mut api, stalker),
    offline
  );
  assert_eq!(StaggerAction {}.run(&mut api, stalker), offline);
  assert_eq!(SetHealthAction { health: 0.5 }.run(&mut api, stalker), Ok(()));
  assert_eq!(HealthQuery {}.find(&api.get_query_context(), stalker), Some(0.5));
  api.close();

  assert!(game.world.stores.requests.get(stalker).is_none());
}
