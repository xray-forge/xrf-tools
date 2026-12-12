use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_alife::{Alife, AlifeContext, AlifeEvent, AlifeHooks};
use xrf_game_animation::{CreatureMotions, CreatureMotionsContext};
use xrf_game_attributes::{AttributeId, CreatureAttributes};
use xrf_game_ballistics::{Ballistics, BallisticsContext};
use xrf_game_body::CreatureBodiesContext;
use xrf_game_combat::{Shot, ShotAim};
use xrf_game_effects::{
  ActiveEffect, ActiveEffects, EffectDefinition, EffectDuration, EffectId, EffectStacking, StackPolicy,
};
use xrf_game_inventory::{ItemConfig, ItemConfigs};
use xrf_game_loop::{LoopOutcome, LoopState, LoopStepper, LoopSystem, LoopTime};
use xrf_game_movement::{MovementAction, MovementCommand, MovementHeading, MovementInput, MovementInputKind};
use xrf_game_navigation::{
  MoveRequest, MoveStatus, MoveTarget, Navigation, NavigationContext, PatrolCommand, PatrolRouteType,
};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_script::{CallbackKind, CallbackSet, NamedStore, ScriptBinder, ScriptValue};
use xrf_game_sound::{
  MaterialContact, MaterialContactKind, MaterialSoundSet, MaterialSoundTable, MaterialSounds, MaterialSoundsConfig,
  MaterialSoundsContext,
};
use xrf_game_vitals::StaminaConfig;
use xrf_game_weapons::WeaponCommand;
use xrf_game_world::{FieldListArchive, GameWorld, RandomStreams, StateField, TransientKind};
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerSettings;
use xrf_spawn::ClsId;

use crate::creature::attack_order::AttackOrder;
use crate::record::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::tests::fixtures::{LEVEL, PATROL, edit_inventory, patrol_state, squad_id, squad_state, state, walker_id};
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::time::game_time_command::GameTimeCommand;

/// Creates the test game with A-Life stepped once at `tick` over an empty registry. That first update changes nothing,
/// so two such games differ only in the ticks their reports carry.
fn stepped_alife_at(tick: u64) -> GameState {
  let mut game: GameState = state();
  let hooks: AlifeHooks = AlifeHooks::default();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut events: Vec<AlifeEvent> = Vec::new();

  Alife::step(
    &LoopTime {
      tick,
      ..LoopTime::new(Duration::from_millis(10))
    },
    AlifeContext {
      config: &game.static_data.alife,
      state: &mut game.world.stores.alife,
      objects: &mut objects,
      hooks: &hooks,
      level: Some(LEVEL),
      actor: Vec3::ZERO,
      events: &mut events,
    },
  )
  .expect("A-Life steps");

  game
}

/// Digest at the end of the flight below. A change to digested data or to how a step moves the state moves it, and
/// recordings made before part from this build at their first digest.
const PINNED: &str = "780cdf55016962c9";

/// Length of the pinned flight in ticks; A-Life updates a few dozen times in it.
const FLIGHT_TICKS: u64 = 1_000;

/// Creates the command for `action` pressed or released, as the player keys send it.
fn press(action: MovementAction, is_pressed: bool) -> GameCommand {
  GameCommand::Movement(MovementCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

/// Returns the pinned flight commands at `tick`: forward along the field, faster and sideways for a while, the day sped
/// up, a climb and a slide back left. It never turns, so rotations stay exact on any maths library, and never walks, as
/// physics is not promised to repeat across machines.
fn flight_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    0 => vec![press(MovementAction::Forward, true)],
    200 => vec![press(MovementAction::Accel, true), press(MovementAction::Right, true)],
    350 => vec![press(MovementAction::Accel, false), press(MovementAction::Right, false)],
    400 => vec![GameCommand::Time(GameTimeCommand::SetFactor { factor: 60.0 })],
    500 => vec![press(MovementAction::Up, true)],
    550 => vec![press(MovementAction::Up, false)],
    700 => vec![press(MovementAction::Left, true)],
    800 => vec![press(MovementAction::Left, false)],
    _ => Vec::new(),
  }
}

/// Flies the seeded test game through the flight with every system running: movement, physics, game time and A-Life.
/// Nothing reads a clock, thread, path or hash map order, so the digest is the same on every machine for this build.
#[test]
fn pins_the_digest_of_a_fixed_flight() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  stepper.step(flight_at(0)).expect("a step");

  let online: usize = stepper.get_state().world.objects.get_online().len();

  for tick in 1..FLIGHT_TICKS {
    stepper.step(flight_at(tick)).expect("a step");
  }

  let game: &GameState = stepper.get_state();

  // The flight went far enough along the field to bring more of it online, and A-Life's schedule ran late in it.
  assert!(game.world.objects.get_online().len() > online);
  assert!(game.world.stores.alife.last_schedule.tick > Some(FLIGHT_TICKS - 30));

  let digest: String = GameStateDigest::of(stepper.get_time().tick, game).to_string();

  assert_eq!(
    digest, PINNED,
    "the state's digest changed, so recordings made before no longer match: record again the replays kept to check \
     the game against, then set the new digest in `PINNED`"
  );
}

#[test]
fn comes_to_the_same_digest_on_two_runs_of_the_flight() {
  let flown = || -> GameStateDigest {
    let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

    for tick in 0..FLIGHT_TICKS {
      stepper.step(flight_at(tick)).expect("a step");
    }

    GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
  };

  assert_eq!(flown(), flown());
}

#[test]
fn tells_an_object_teleported_from_one_moved_to_the_same_place() {
  let moved = |write: fn(&mut ObjectRegistry, ObjectId, ObjectPlace) -> bool| -> GameStateDigest {
    let mut game: GameState = state();
    let objects: &mut ObjectRegistry = &mut game.world.objects;
    let place: ObjectPlace = ObjectPlace {
      position: Vec3::new(3.0, 0.0, 40.0),
      ..objects.get_place(ObjectId::of_index(2)).expect("a place")
    };

    assert!(write(objects, ObjectId::of_index(2), place));

    GameStateDigest::of(0, &game)
  };

  assert_eq!(moved(ObjectRegistry::move_to), moved(ObjectRegistry::move_to));
  assert_ne!(
    moved(ObjectRegistry::teleport_to),
    moved(ObjectRegistry::move_to),
    "the count of teleports is state"
  );
}

/// Returns the digest at tick 0 of the test game changed by `change`.
fn changed(change: fn(&mut GameState)) -> GameStateDigest {
  let mut game: GameState = state();

  change(&mut game);

  GameStateDigest::of(0, &game)
}

/// Each state part the steps move, changed alone through a command or write, moves the digest; the clock start, which
/// no command writes, through a game time started at another.
#[test]
fn moves_with_each_part_of_the_state() {
  let GameState {
    world:
      GameWorld {
        objects: _,
        player: _,
        random: _,
        stores:
          GameStores {
            intents: _,
            movers: _,
            stamina: _,
            inventory: _,
            weapons: _,
            bullets: _,
            health: _,
            attributes: _,
            effects: _,
            views: _,
            attacks: _,
            scripts: _,
            last_steps: _,
            navigation: _,
            alife: _,
            animation: _,
            bodies: _,
            corpses: _,
          },
      },
    progress: GameProgress { time: _ },
    static_data: _,
    level:
      GameLevelState {
        physics: _,
        obstacles: _,
        graph_level: _,
        navigation_grid: _,
        ladders: _,
        entered: _,
      },
    channels: _,
    hooks: _,
    script_callbacks: _,
  } = state();
  let GameClock {
    start_time: _,
    factor: _,
  } = GameClock::default();
  let base: GameStateDigest = changed(|_| {});
  let moves = |name: &str, change: fn(&mut GameState)| {
    assert_ne!(changed(change), base, "a change of {name} moves no digest");
  };

  moves("seed", |game| {
    game.world.random = RandomStreams::new(game.world.random.get_seed() + 1);
  });
  moves("elapsed time", |game| {
    game.progress.time.advance(Duration::from_millis(10));
  });
  moves("time factor", |game| {
    game.progress.time.apply(GameTimeCommand::SetFactor { factor: 2.0 }, ());
  });
  moves("clock's start", |game| {
    game.progress.time = GameTime::new(GameClock {
      start_time: 0.0,
      ..*game.progress.time.get_clock()
    });
  });
  moves("objects", |game| {
    game
      .world
      .objects
      .set_name(ObjectId::of_index(0), String::from("renamed"));
  });
  moves("A-Life", |game| {
    let hooks: AlifeHooks = AlifeHooks::default();

    Alife::step(
      &LoopTime::new(Duration::from_millis(10)),
      AlifeContext {
        config: &game.static_data.alife,
        state: &mut game.world.stores.alife,
        objects: &mut ObjectRegistry::default(),
        hooks: &hooks,
        level: None,
        actor: Vec3::ZERO,
        events: &mut Vec::new(),
      },
    )
    .expect("A-Life steps");
  });
  moves("player", |game| game.world.player = ObjectId::of_index(0));
  moves("graph level", |game| game.level.graph_level = None);
  moves("levels entered", |game| game.level.entered += 1);
  moves("intents", |game| {
    game.apply(GameCommand::Movement(MovementCommand::Face(MovementHeading {
      yaw: 1.0,
      pitch: 0.0,
    })));
  });
  moves("movers", |game| {
    game.apply(GameCommand::Movement(MovementCommand::ToggleMode));
  });
  moves("stamina", |game| {
    let (tick, config): (u64, StaminaConfig) = (game.progress.time.get_tick(), game.static_data.stamina);

    game
      .world
      .stores
      .stamina
      .get_mut(game.world.player, tick)
      .expect("the player's stamina")
      .set_value(0.5, &config);
  });
  moves("stores.attributes", |game| {
    let tick: u64 = game.progress.time.get_tick();
    let mut row: CreatureAttributes = CreatureAttributes::default();

    row.set_base(AttributeId::SATIETY, 0.5, &game.static_data.attributes);
    game.world.stores.attributes.insert(game.world.player, row, tick);
  });
  moves("stores.effects", |game| {
    let tick: u64 = game.progress.time.get_tick();
    let lasting: EffectDefinition = EffectDefinition {
      key: String::from("test"),
      duration: EffectDuration::Infinite,
      changes: Vec::new(),
      modifiers: Vec::new(),
      stacking: EffectStacking {
        group: String::from("test"),
        policy: StackPolicy::Replace,
      },
    };
    let effect: EffectId = game
      .static_data
      .effects
      .add(lasting, &game.static_data.attributes)
      .expect("a new effect");
    let effects: ActiveEffects = ActiveEffects {
      effects: vec![ActiveEffect {
        effect,
        source: String::from("test"),
        remaining: None,
        stacks: 1,
      }],
    };

    game.world.stores.effects.insert(game.world.player, effects, tick);
  });
  moves("stores.inventory", |game| {
    let items: ItemConfigs = ItemConfigs::new([(String::from("wpn_test"), ClsId::WpAk74, ItemConfig::default())]);

    let player: ObjectId = game.world.player;

    game.static_data.items = Arc::new(items);

    let (mut inventory, objects) = edit_inventory(game);

    inventory
      .give(objects, (player, "wpn_test"))
      .expect("the player takes a given item");
  });
  moves("weapons", |game| {
    let tick: u64 = game.progress.time.get_tick();

    game
      .world
      .stores
      .weapons
      .holders
      .get_mut(game.world.player, tick)
      .expect("the player's hands")
      .requests
      .push(WeaponCommand::Reload);
  });
  moves("views", |game| {
    let tick: u64 = game.progress.time.get_tick();

    game
      .world
      .stores
      .views
      .get_mut(game.world.player, tick)
      .expect("the player's view")
      .kick((0.1, 0.0));
  });
  moves("attack orders", |game| {
    let player: ObjectId = game.world.player;

    game.world.stores.attacks.insert(
      player,
      AttackOrder {
        target: player,
        since: 0,
      },
      0,
    );
  });
  moves("script binders", |game| {
    let player: ObjectId = game.world.player;

    game.world.stores.scripts.binders.insert(
      player,
      ScriptBinder {
        class: String::from("actor_binder"),
        saved: vec![1],
      },
      0,
    );
  });
  moves("script values", |game| {
    let mut values: NamedStore = NamedStore::default();

    values.set("visits", ScriptValue::Number(1.0));
    game.world.stores.scripts.values.insert(game.world.player, values, 0);
  });
  moves("callback kinds set", |game| {
    let mut set: CallbackSet = CallbackSet::default();

    set.insert(CallbackKind::Hit);
    game.world.stores.scripts.callbacks.insert(game.world.player, set, 0);
  });
  moves("material sounds", |game| {
    let set: MaterialSoundSet = MaterialSoundSet {
      steps: vec![String::from("step")],
      collides: Vec::new(),
    };
    let table: MaterialSoundTable = MaterialSoundTable::new(BTreeMap::from([(1, set)]));
    let contact: MaterialContact = MaterialContact {
      object: game.world.player,
      kind: MaterialContactKind::Step { power: 1.0 },
      material: Some(1),
      feet: Vec3::ZERO,
    };

    MaterialSounds::step(
      &LoopTime::new(Duration::from_millis(10)),
      MaterialSoundsContext {
        table: &table,
        config: &MaterialSoundsConfig::default(),
        last_steps: &mut game.world.stores.last_steps,
        random: &mut game.world.random,
        contacts: &[contact],
        hooks: &game.hooks.sound,
        cues: &mut Vec::new(),
      },
    );
  });
  moves("ballistics", |game| {
    let shot: Shot = Shot {
      weapon: game.world.player,
      shooter: game.world.player,
      ammo: String::from("ammo"),
      aim: ShotAim {
        origin: Vec3::new(0.0, 1.0, 0.0),
        direction: Vec3::Y,
      },
      dispersion: 0.0,
      speed: 900.0,
      power: 0.5,
      impulse: 100.0,
      range: 500.0,
      armor_piercing: 0.5,
      pellets: 1,
      is_ricochet_allowed: true,
    };

    Ballistics::step(
      &LoopTime::new(Duration::from_millis(10)),
      BallisticsContext {
        config: &game.static_data.ballistics,
        materials: &game.static_data.bullet_materials,
        bullets: &mut game.world.stores.bullets,
        random: &mut game.world.random,
        shots: &[shot],
        physics: &game.level.physics,
        targets: &(),
        hits: &mut Vec::new(),
      },
    )
    .expect("a flight");
    assert_eq!(game.world.stores.bullets.len(), 1, "the bullet flies up into the open");
  });
  moves("patrol routes", |game| {
    let mut followed: GameState = patrol_state();

    assert_eq!(followed.apply(GameCommand::Patrol(follow())), LoopOutcome::Taken);
    game.world.stores.navigation.routes = followed.world.stores.navigation.routes;
  });
  moves("formation slots", |game| {
    let mut followed: GameState = squad_state();

    assert_eq!(
      followed.apply(GameCommand::Patrol(PatrolCommand::Follow {
        object: squad_id().get_raw(),
        patrol: String::from(PATROL),
        route_type: PatrolRouteType::Continue,
      })),
      LoopOutcome::Taken
    );
    assert!(!followed.world.stores.navigation.slots.is_empty());
    game.world.stores.navigation.slots = followed.world.stores.navigation.slots;
  });
  moves("move requests", |game| {
    game.world.stores.navigation.request_move(walker_id(), request(), 0);
  });
  moves("move targets", |game| {
    game.world.stores.navigation.targets.insert(
      walker_id(),
      MoveTarget {
        position: Vec3::X,
        speed: 1.0,
        level_vertex: 0,
      },
      0,
    );
  });

  moves("creature motions", |game| {
    let mut walked: GameState = patrol_state();

    CreatureMotions::step(
      &LoopTime::new(Duration::from_millis(10)),
      CreatureMotionsContext {
        config: &walked.static_data.animation,
        stores: &mut walked.world.stores.animation,
        objects: &walked.world.objects,
        seed: walked.world.random.get_seed(),
      },
    );
    assert!(walked.world.stores.animation.motions.get(walker_id()).is_some());
    game.world.stores.animation = walked.world.stores.animation;
  });
  moves("bodies", |game| {
    let GameState { world, static_data, .. } = game;
    let GameWorld { objects, stores, .. } = world;

    objects.set_creature(walker_id(), ObjectCreature { health: 1.0 });
    objects.bring_online(walker_id(), 0);
    stores
      .bodies
      .step(
        &LoopTime::new(Duration::from_millis(10)),
        CreatureBodiesContext {
          objects,
          hit_boxes: &mut static_data.hit_boxes,
        },
      )
      .expect("bodies step");
    assert!(!stores.bodies.get_missing().is_empty());
  });
  moves("corpses", |game| {
    assert!(game.world.stores.corpses.register(walker_id(), 0));
  });

  // A status, judged by a navigation step whose target is then cleared, moves the digest past its request alone.
  let judged: GameStateDigest = changed(|game| {
    game.world.stores.navigation.request_move(walker_id(), request(), 0);
    Navigation::step(
      &LoopTime::new(Duration::from_millis(10)),
      NavigationContext {
        stores: &mut game.world.stores.navigation,
        objects: &game.world.objects,
      },
    );
    game.world.stores.navigation.targets.remove(walker_id());

    assert_eq!(
      game.world.stores.navigation.statuses.get(walker_id()).copied(),
      Some(MoveStatus::Moving)
    );
  });

  assert_ne!(
    judged,
    changed(|game| game.world.stores.navigation.request_move(walker_id(), request(), 0)),
    "a change of move statuses moves no digest"
  );
}

/// Creates the follow of the patrol state's walker along its patrol.
fn follow() -> PatrolCommand {
  PatrolCommand::Follow {
    object: walker_id().get_raw(),
    patrol: String::from(PATROL),
    route_type: PatrolRouteType::Continue,
  }
}

/// Creates a request to walk to `+x`.
fn request() -> MoveRequest {
  MoveRequest {
    goal: Vec3::X,
    level_vertex: 0,
    speed: 1.0,
    acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
  }
}

/// The patrols, game graph and settings the movement layers share are read once and never written.
#[test]
fn leaves_the_patrols_graph_and_settings_the_movement_layers_share_out_of_the_digest() {
  let base: GameStateDigest = changed(|_| {});

  assert_eq!(
    changed(|game| {
      let shared: GameState = patrol_state();

      game.static_data.navigation = shared.static_data.navigation;
    }),
    base
  );
}

/// Physics is compared through the player it moves, and hooks and script callbacks hold functions, so none is
/// digested.
#[test]
fn leaves_the_physics_world_and_the_hooks_out_of_the_digest() {
  let base: GameStateDigest = changed(|_| {});

  assert_eq!(
    changed(|game| {
      game
        .level
        .physics
        .create_character(&CharacterControllerSettings::default(), Vec3::new(0.0, 50.0, 0.0))
        .expect("an actor");
    }),
    base
  );
  assert_eq!(
    changed(|game| {
      game.hooks.before_hit.actor.replace(Arc::new(|_, _| false));
    }),
    base
  );
  assert_eq!(
    changed(|game| {
      let player: ObjectId = game.world.player;

      game
        .script_callbacks
        .set((player, CallbackKind::Hit), Some(Arc::new(|_, _, _| {})));
    }),
    base
  );
}

/// The walk saves and digests share names every part one way or the other: a part added to the walk but not here, or
/// listed under another reason, fails this, as one left out of the walk fails to build.
#[test]
fn lists_every_part_of_the_state_saved_or_transient_for_its_reason() {
  let saved = |name: &'static str| StateField { name, transient: None };
  let skipped = |name: &'static str, kind: TransientKind| StateField {
    name,
    transient: Some(kind),
  };
  let mut archive: FieldListArchive = FieldListArchive::default();

  state().archive(&mut archive);

  assert_eq!(
    archive.fields,
    [
      saved("objects"),
      saved("player"),
      saved("random"),
      saved("stores.intents"),
      saved("stores.movers"),
      saved("stores.stamina"),
      saved("stores.inventory"),
      saved("stores.weapons"),
      saved("stores.bullets"),
      saved("stores.health"),
      saved("stores.attributes"),
      saved("stores.effects"),
      saved("stores.views"),
      saved("stores.attacks"),
      saved("stores.scripts"),
      saved("stores.last_steps"),
      saved("stores.navigation"),
      saved("stores.alife"),
      saved("stores.animation"),
      saved("stores.bodies"),
      saved("stores.corpses"),
      saved("time"),
      skipped("static_data", TransientKind::StaticData),
      skipped("level.physics", TransientKind::Physics),
      skipped("level.obstacles", TransientKind::Physics),
      saved("level.graph_level"),
      skipped("level.navigation_grid", TransientKind::StaticData),
      skipped("level.ladders", TransientKind::StaticData),
      saved("level.entered"),
      skipped("channels", TransientKind::Channels),
      skipped("hooks", TransientKind::Hooks),
      skipped("script_callbacks", TransientKind::Hooks),
    ]
  );
}

/// Ordinals count an object's streams within one tick and start over at the next, so they steer no later draw.
#[test]
fn leaves_the_ordinals_of_a_ticks_draws_out_of_the_digest() {
  let base: GameStateDigest = changed(|_| {});

  assert_eq!(
    changed(|game| {
      game.world.random.next(1, game.world.player, 0);
    }),
    base
  );
}

#[test]
fn leaves_the_ticks_of_alifes_last_sweep_and_schedule_out_of_the_digest() {
  let early: GameState = stepped_alife_at(0);
  let late: GameState = stepped_alife_at(7);

  assert_eq!(early.world.stores.alife.last_switch.tick, Some(0));
  assert_eq!(late.world.stores.alife.last_switch.tick, Some(7));
  assert_eq!(late.world.stores.alife.last_schedule.tick, Some(7));
  assert_ne!(early.world.stores.alife, late.world.stores.alife);
  assert_eq!(
    GameStateDigest::of(100, &early),
    GameStateDigest::of(100, &late),
    "the reports' ticks move no digest"
  );
}
