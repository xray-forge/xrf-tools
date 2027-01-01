//! Scripts reach the world through handlers, callbacks and binders.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_error::XrfError;
use xrf_game_behaviour::CreatureStaggerDefinition;
use xrf_game_contract::{CreatureRequests, DamageTypeId, Hit, HitRequest, MovementAction, MovementInputKind};
use xrf_game_movement::MovementInput;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_script::{
  BeforeHitHandler, BinderUpdate, CreatureError, EntityQuery, EventHandler, GameAction, GameActionError, GameCondition,
  GameObjectApi, GameReadApi, GameValueQuery, HandlerAnswer, HandlerListing, HandlerStats, HealthQuery,
  IsAliveCondition, KnockDownAction, LaunchAction, PositionQuery, ResurrectAction, RuleDefinitions, ScriptBinder,
  ScriptEvent, ScriptEventKind, ScriptModule, ScriptValue, SetHealthAction, StaggerAction, VelocitySpace,
};
use xrf_game_weapons::WeaponMisfireModifier;
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state, attack};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{player_control, player_id, run_action, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

/// A module whose one handler is asked before each hit.
fn guarding(handler: Arc<BeforeHitHandler>) -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_before_hit_handler("guard", handler);

  module
}

/// A module whose one handler hears each hit.
fn hearing_hits(handler: Arc<EventHandler>) -> ScriptModule {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_handler("on_hit", "hit", handler);

  module
}

fn scripted(module: &ScriptModule) -> (GameState, ObjectId) {
  scripted_by(std::slice::from_ref(module))
}

fn scripted_by(modules: &[ScriptModule]) -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));
  game.hooks = ResolvedHooks::resolve(modules).expect("the script's hooks");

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
fn a_handler_refuses_every_hit_so_the_player_takes_none() {
  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) =
    attacked(&guarding(Arc::new(|_, _| Ok(HandlerAnswer::Refuse))));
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
fn a_handler_rewrites_a_hits_power_in_place() {
  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) =
    attacked(&guarding(Arc::new(|_: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
      hit.power = 0.1;

      Ok(HandlerAnswer::Continue)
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
fn a_handler_reads_the_health_it_set_in_the_same_call() {
  let module: ScriptModule = hearing_hits(Arc::new(
    |api: &mut GameObjectApi<'_>, target: ObjectId, _: &ScriptEvent| {
      if api.get_value(target, "was_alive").is_none() {
        let was_alive: bool = IsAliveCondition {}.holds(&api.get_query_context(), target);

        SetHealthAction { health: 0.0 }.run(api, target)?;

        let is_alive: bool = IsAliveCondition {}.holds(&api.get_query_context(), target);

        api.set_value(target, "was_alive", ScriptValue::Bool(was_alive));
        api.set_value(target, "is_alive", ScriptValue::Bool(is_alive));
      }

      Ok(())
    },
  ));
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| scripted(&module));
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);
  let game: &GameState = stepper.get_state();

  assert_eq!(value(game, player_id(), "was_alive"), Some(&ScriptValue::Bool(true)));
  assert_eq!(value(game, player_id(), "is_alive"), Some(&ScriptValue::Bool(false)));
  assert_eq!(health(game, player_id()), 0.0);
  assert_eq!(
    player_damages(&events).len(),
    1,
    "the hit before it, and none once it is dead"
  );

  let killers: Vec<Option<ObjectId>> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Death(death) if death.creature == player_id() => Some(death.killer),
      _ => None,
    })
    .collect();

  assert_eq!(
    killers,
    [Some(stalker)],
    "health tells the death once, of who hit it last"
  );
}

#[test]
fn a_handler_creates_a_weapon_and_reads_its_id_and_position_at_once() {
  let (stepper, _): (SyncTestStepper, Vec<GameEvent>) = attacked(&hearing_hits(Arc::new(
    |api: &mut GameObjectApi<'_>, target: ObjectId, _: &ScriptEvent| {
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

      Ok(())
    },
  )));
  let game: &GameState = stepper.get_state();
  let Some(&ScriptValue::Id(created)) = value(game, player_id(), "created") else {
    panic!("the handler kept the created id");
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

/// The handler binds the player to a binder that counts its updates, and writes its saved bytes and a value.
fn binding() -> ScriptModule {
  let mut module: ScriptModule = hearing_hits(Arc::new(
    |api: &mut GameObjectApi<'_>, target: ObjectId, _: &ScriptEvent| {
      api.bind(target, "actor_binder");
      api.set_binder_data(target, vec![7, 7]);
      let draw: f64 = api.draw();

      api.set_value(target, "draw", ScriptValue::Number(draw));

      Ok(())
    },
  ));

  module.add_binder(
    "actor_binder",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
      let updates: f64 = match api.get_value(object, "updates") {
        Some(ScriptValue::Number(updates)) => *updates,
        _ => 0.0,
      };

      api.set_value(object, "updates", ScriptValue::Number(updates + 1.0));
    }) as Arc<BinderUpdate>,
  );

  module
}

#[test]
fn a_handlers_binder_bytes_and_named_values_move_the_digest_and_its_binder_updates() {
  let (bound, _): (SyncTestStepper, Vec<GameEvent>) = attacked(&binding());
  let (passed, _): (SyncTestStepper, Vec<GameEvent>) =
    attacked(&guarding(Arc::new(|_, _| Ok(HandlerAnswer::Continue))));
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
    "the handler drew from its script stream"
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

  let mut unscripted: SyncTestStepper = SyncTestStepper::new(|| scripted(&ScriptModule::new("test")).0);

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
fn handlers_hear_each_shot_hit_and_death() {
  let mut module: ScriptModule = ScriptModule::new("test");
  let count = |name: &'static str| {
    Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      let count: f64 = match api.get_value(object, name) {
        Some(ScriptValue::Number(count)) => *count,
        _ => 0.0,
      };

      api.set_value(object, name, ScriptValue::Number(count + 1.0));

      Ok(())
    }) as Arc<EventHandler>
  };

  module.add_handler("count_shots", "weapon_fired", count("fired"));
  module.add_handler("count_hits", "hit", count("hit"));
  module.add_handler(
    "keep_killer",
    "death",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
      if let ScriptEvent::Death { killer: Some(killer) } = event {
        api.set_value(object, "killer", ScriptValue::Id(*killer));
      }

      Ok(())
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
  let mut module: ScriptModule = ScriptModule::new("test");
  let tell: Arc<EventHandler> = Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
    let told: String = match event {
      ScriptEvent::WeaponFired { rounds, .. } => format!("{rounds} left"),
      _ => String::from("jammed"),
    };
    let before: String = match api.get_value(object, "told") {
      Some(ScriptValue::String(before)) => format!("{before}, "),
      _ => String::new(),
    };

    api.set_value(object, "told", ScriptValue::String(before + &told));

    Ok(())
  });

  module.add_handler("tell_jams", "weapon_jammed", Arc::clone(&tell));
  module.add_handler("tell_shots", "weapon_fired", tell);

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
    let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::new("test"));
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

fn killed(module: &ScriptModule) -> (SyncTestStepper, ObjectId) {
  killed_by(std::slice::from_ref(module))
}

/// Strikes the stalker dead with the scripts of `modules` in the game, and steps past its death.
fn killed_by(modules: &[ScriptModule]) -> (SyncTestStepper, ObjectId) {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| scripted_by(modules));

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
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = killed(&ScriptModule::new("test"));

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
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_handler(
    "resurrect",
    "death",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      Ok(ResurrectAction { health: 1.0 }.run(api, object)?)
    }),
  );

  let (stepper, stalker): (SyncTestStepper, ObjectId) = killed(&module);

  assert_eq!(health(stepper.get_state(), stalker), 1.0);
  assert!(!is_corpse(&stepper, stalker));
}

/// Rules that each do something at one of `events`.
fn rules_of(events: &[&str]) -> Arc<RuleDefinitions> {
  let rules: String = events
    .iter()
    .map(|event| {
      format!("[rule.{event}]\nwhen.event = {event}\ndo.1 = {{ action = set_health, entity = subject, health = 1 }}\n")
    })
    .collect();

  read_definitions(&rules).rules
}

/// Adds one to the number `name` of `object`.
fn count_up(api: &mut GameObjectApi<'_>, object: ObjectId, name: &str) {
  let count: f64 = match api.get_value(object, name) {
    Some(ScriptValue::Number(count)) => *count,
    _ => 0.0,
  };

  api.set_value(object, name, ScriptValue::Number(count + 1.0));
}

#[test]
fn refuses_modules_whose_handlers_clash_or_name_what_is_not_there() {
  let module = |name: &str, add: &dyn Fn(&mut ScriptModule)| {
    let mut module: ScriptModule = ScriptModule::new(name);

    add(&mut module);

    module
  };
  let refuse = |modules: &[ScriptModule]| {
    ResolvedHooks::resolve(modules)
      .expect_err("modules that do not fit")
      .to_string()
  };
  let guard = |module: &mut ScriptModule| {
    module.add_before_hit_handler("armour", Arc::new(|_, _| Ok(HandlerAnswer::Continue)));
  };
  let hear = |module: &mut ScriptModule| module.add_handler("armour", "hit", Arc::new(|_, _, _| Ok(())));
  let bind = |module: &mut ScriptModule| module.add_binder("camp", Arc::new(|_, _, _| {}));
  let wrap = |module: &mut ScriptModule| module.override_handler("armour", Arc::new(|previous| previous));

  for (modules, expected) in [
    (
      vec![module("base", &guard), module("mod", &hear)],
      "Handler 'armour' of 'base' is already defined, and 'mod' defines it again",
    ),
    (
      vec![module("base", &bind), module("mod", &bind)],
      "Binder class 'camp' of 'mod' is already defined",
    ),
    (
      vec![module("mod", &wrap), module("base", &hear)],
      "'mod' overrides the handler 'armour', which is not defined before it",
    ),
    (
      vec![module("base", &guard), module("mod", &wrap)],
      "Handler 'armour' of 'base' runs before its event, and 'mod' overrides it as one that runs after it",
    ),
    (
      vec![module("mod", &|module| {
        module.add_handler("trade", "trade_start", Arc::new(|_, _, _| Ok(())));
      })],
      "The event of handler 'trade' of 'mod'",
    ),
  ] {
    let error: String = refuse(&modules);

    assert!(error.contains(expected), "{error}");
  }
}

/// The second module's handler sees what the first left, and the third is never asked once the second refuses.
#[test]
fn asks_modules_before_a_hit_in_load_order_until_one_refuses_and_tells_who() {
  let module = |name: &'static str, answer: HandlerAnswer| {
    let mut module: ScriptModule = ScriptModule::new(name);

    module.add_before_hit_handler(
      name,
      Arc::new(move |_: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
        hit.power *= 2.0;

        Ok(answer)
      }),
    );

    module
  };
  let mut hearing: ScriptModule = ScriptModule::new("hearing");

  hearing.add_handler(
    "hear_refusals",
    "hit_refused",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
      if let ScriptEvent::HitRefused { amount, handler, .. } = event {
        api.set_value(object, "refused_by", ScriptValue::String(handler.to_string()));
        api.set_value(object, "refused_power", ScriptValue::Number(f64::from(*amount)));
      }

      Ok(())
    }),
  );

  let modules: [ScriptModule; 4] = [
    module("first", HandlerAnswer::Continue),
    module("second", HandlerAnswer::Refuse),
    module("third", HandlerAnswer::Continue),
    hearing,
  ];
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let (mut game, stalker): (GameState, ObjectId) = scripted_by(&modules);

    static_data_mut(&mut game).world_rules = rules_of(&["hit_refused"]);

    (game, stalker)
  });
  let (plain, _): (_, ObjectId) = scripted(&ScriptModule::new("test"));
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);
  let game: &GameState = stepper.get_state();

  assert_eq!(player_damages(&events), []);
  assert_eq!(health(game, player_id()), health(&plain, player_id()));
  assert_eq!(
    value(game, player_id(), "refused_by"),
    Some(&ScriptValue::String(String::from("second")))
  );

  let Some(ScriptValue::Number(power)) = value(game, player_id(), "refused_power") else {
    panic!("the power was told");
  };
  let hit: f64 = f64::from(player_damages(&attacked(&ScriptModule::new("test")).1)[0].0);

  assert!((power - hit * 4.0).abs() < 1e-5, "{power} of {hit} doubled twice");

  assert_eq!(game.logic_trace.get_stats().fired, 6, "a rule hears each refusal");

  let calls: Vec<(String, u64, u64)> = game
    .hooks
    .scripts
    .list_handlers(&game.handler_trace)
    .into_iter()
    .map(|handler| (handler.name.to_string(), handler.stats.called, handler.stats.refused))
    .collect();

  assert_eq!(
    calls,
    [
      (String::from("first"), 6, 0),
      (String::from("second"), 6, 6),
      (String::from("third"), 0, 0),
      (String::from("hear_refusals"), 6, 0),
    ]
  );
}

/// An override keeps the place of what it overrides, and may call it.
#[test]
fn an_override_runs_in_the_place_of_the_handler_it_wraps() {
  let mark = |name: &'static str| {
    Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      let before: String = match api.get_value(object, "order") {
        Some(ScriptValue::String(before)) => before.clone(),
        _ => String::new(),
      };

      api.set_value(object, "order", ScriptValue::String(before + name));

      Ok(())
    }) as Arc<EventHandler>
  };
  let mut base: ScriptModule = ScriptModule::new("base");
  let mut addon: ScriptModule = ScriptModule::new("addon");

  base.add_handler("first", "death", mark("a"));
  base.add_handler("second", "death", mark("b"));
  addon.override_handler(
    "first",
    Arc::new(move |previous: Arc<EventHandler>| {
      let own: Arc<EventHandler> = mark("x");

      Arc::new(
        move |api: &mut GameObjectApi<'_>, object: ObjectId, event: &ScriptEvent| {
          own(api, object, event)?;
          previous(api, object, event)
        },
      ) as Arc<EventHandler>
    }),
  );

  let (stepper, stalker): (SyncTestStepper, ObjectId) = killed_by(&[base, addon]);

  assert_eq!(
    value(stepper.get_state(), stalker, "order"),
    Some(&ScriptValue::String(String::from("xab")))
  );

  let listed: Vec<HandlerListing> = stepper
    .get_state()
    .hooks
    .scripts
    .list_handlers(&stepper.get_state().handler_trace);

  assert_eq!(listed[0].modules.join(", "), "base, addon");
}

/// The hit goes on as it was before the handler that failed.
#[test]
fn a_handler_that_fails_is_counted_and_the_others_still_run() {
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_before_hit_handler(
    "broken_guard",
    Arc::new(|_: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
      hit.power = 0.0;

      Err(XrfError::invalid("no armour"))
    }),
  );
  module.add_handler("broken", "hit", Arc::new(|_, _, _| Err(XrfError::invalid("no stash"))));
  module.add_handler(
    "working",
    "hit",
    Arc::new(|api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
      count_up(api, object, "heard");

      Ok(())
    }),
  );

  let (stepper, events): (SyncTestStepper, Vec<GameEvent>) = attacked(&module);
  let game: &GameState = stepper.get_state();
  let hits: Vec<(f32, f32)> = player_damages(&events);

  assert_eq!(hits, player_damages(&attacked(&ScriptModule::new("test")).1));
  assert_eq!(
    value(game, player_id(), "heard"),
    Some(&ScriptValue::Number(hits.len() as f64))
  );

  for (name, error) in [("broken_guard", "no armour"), ("broken", "no stash")] {
    let stats: HandlerStats = game.handler_trace.get(name);

    assert_eq!((stats.called, stats.failed), (hits.len() as u64, hits.len() as u64));
    assert!(stats.last_error.is_some_and(|told| told.contains(error)));
  }
}

#[test]
fn an_override_of_a_before_hit_handler_may_ask_the_one_it_wraps() {
  let mut base: ScriptModule = ScriptModule::new("base");
  let mut addon: ScriptModule = ScriptModule::new("addon");

  base.add_before_hit_handler("god_mode", Arc::new(|_, _| Ok(HandlerAnswer::Refuse)));
  base.add_before_hit_handler(
    "weaken",
    Arc::new(|_: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
      hit.power *= 0.5;

      Ok(HandlerAnswer::Continue)
    }),
  );
  addon.override_before_hit_handler(
    "god_mode",
    Arc::new(|previous: Arc<BeforeHitHandler>| {
      Arc::new(move |game: &mut GameReadApi<'_, '_>, hit: &mut Hit| {
        let answer: HandlerAnswer = previous(game, hit)?;

        assert_eq!(answer, HandlerAnswer::Refuse);
        hit.power = 0.2;

        Ok(HandlerAnswer::Continue)
      }) as Arc<BeforeHitHandler>
    }),
  );

  let (mut stepper, stalker): (SyncTestStepper, ObjectId) =
    SyncTestStepper::new_with(|| scripted_by(&[base.clone(), addon.clone()]));
  let damages: Vec<(f32, f32)> = player_damages(&attack(&mut stepper, stalker));

  assert!(!damages.is_empty());
  assert!(
    damages.iter().all(|(power, _)| *power == 0.1),
    "its power is halved after it: {damages:?}"
  );
}

/// Writes of a handler apply at once, once per jump.
#[test]
fn tells_a_jump_and_its_landing_to_their_handlers_with_the_world_open() {
  let mut module: ScriptModule = ScriptModule::new("test");

  for event in ["jumped", "landed"] {
    module.add_handler(
      event,
      event,
      Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: &ScriptEvent| {
        count_up(api, object, event);

        Ok(())
      }),
    );
  }

  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = walking_state();

    game.hooks = ResolvedHooks::resolve(std::slice::from_ref(&module)).expect("the script's hooks");
    static_data_mut(&mut game).world_rules = rules_of(&["jumped", "landed"]);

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

  assert_eq!(
    stepper.get_state().logic_trace.get_stats().fired,
    2,
    "a rule hears each"
  );

  for event in ["jumped", "landed"] {
    assert_eq!(
      value(stepper.get_state(), player_id(), event),
      Some(&ScriptValue::Number(1.0)),
      "{event}"
    );
  }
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
  let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::new("test"));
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
  let (mut game, stalker): (GameState, ObjectId) = scripted(&ScriptModule::new("test"));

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
