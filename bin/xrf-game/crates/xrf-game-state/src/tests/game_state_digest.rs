use std::cell::RefCell;
use std::sync::Arc;
use std::time::Duration;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_alife::{Alife, AlifeContext, AlifeEvent, AlifeHooks};
use xrf_game_animation::{CreatureMotions, CreatureMotionsContext};
use xrf_game_attributes::{AttributeId, AttributeRegistry, CreatureAttributes};
use xrf_game_ballistics::{Ballistics, BallisticsContext, Explosion, Projectile};
use xrf_game_behaviour::{AttackOrder, CreatureMemory, Sense, Stagger, Stimulus};
use xrf_game_body::CreatureBodiesContext;
use xrf_game_collision::RigidBody;
use xrf_game_contract::{ItemType, MovementAction, MovementHeading, Shot, ShotAim, WeaponCommand};
use xrf_game_effects::{
  ActiveEffect, ActiveEffects, EffectClock, EffectDefinition, EffectDefinitions, EffectDuration, EffectId,
  EffectRequest, EffectRequests, EffectSource, EffectStacking,
};
use xrf_game_expression::ExpressionFields;
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_loop::{LoopState, LoopStepper, LoopTime};
use xrf_game_movement::{CharacterBody, MovementCamera};
use xrf_game_navigation::{GiveWay, MoveGoal, MoveStatus, PathFollower};
use xrf_game_objects::{
  EntityName, ObjectAmmo, ObjectBox, ObjectCharacter, ObjectCreature, ObjectId, ObjectMagazine, ObjectPlace,
  ObjectRecord, ObjectRegistry, ObjectSchedule, ObjectScheduleKind, ObjectTrader, ObjectTransfer, ObjectVisual,
  ObjectWeapon, PlacementKey, TeleportCause,
};
use xrf_game_relations::FactionId;
use xrf_game_script::{
  EmittedEvent, EventDefinitions, HandlerAnswer, HandlerSubscriptions, NamedStore, ScriptBinder, ScriptModule,
  ScriptValue,
};
use xrf_game_serialization::StateKeyChanges;
use xrf_game_sound::{
  MaterialContact, MaterialContactKind, MaterialSoundSet, MaterialSoundTable, MaterialSounds, MaterialSoundsConfig,
  MaterialSoundsContext,
};
use xrf_game_vitals::StaminaConfig;
use xrf_game_volumes::VolumeOccupant;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerSettings;

use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::fixtures::definition_fixtures::{read_definitions, read_script_definitions};
use crate::fixtures::fixture_digests::assert_pinned;
use crate::fixtures::fixture_falls::fallen_stepper;
use crate::fixtures::fixture_states::{
  LEVEL, PATROL, edit_inventory, follow_patrol, patrol_state, player_control, player_id, press, record, run_action,
  set_fact, squad_id, squad_state, state, static_data_mut, walk_patrol, walker_id, world_command,
};
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_state::GameLevelState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::time::game_time_command::GameTimeCommand;

/// The first update over an empty registry changes nothing, so two such games differ only in the ticks of their
/// reports.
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
      settings: &game.static_data.alife,
      state: &mut game.world.stores.alife,
      objects: &mut objects,
      hooks: &hooks,
      level: Some(*LEVEL),
      actor: Vec3::ZERO,
      events: &mut events,
    },
  )
  .expect("A-Life steps");

  game
}

/// Changes with the digested data and with how a step moves the state. Older recordings then differ at their first
/// digest.
const PINNED: &str = "12247b0246130d08";

/// Shows which fields moved when [`PINNED`] changes.
const PINNED_FIELDS: &str = "
  tick 1d5ea25e
  world.objects.records bd26f7aa
  world.objects.creatures e754364a
  world.objects.ammo e754364a
  world.objects.items e754364a
  world.objects.weapons e754364a
  world.objects.secondary_weapons e754364a
  world.objects.boxes e754364a
  world.objects.schedules e754364a
  world.objects.groups e754364a
  world.objects.members e754364a
  world.objects.traders e754364a
  world.objects.visuals e754364a
  world.objects.used_characters e754364a
  world.objects.online 8362d2cc
  world.objects.teleports 05f3d894
  world.objects.cuts 05f3d894
  world.objects.levels df53f861
  world.objects.parents e754364a
  world.objects.children e754364a
  world.objects.on_level 36d3964a
  world.objects.keys dbfa2a37
  world.objects.ids 9f7d8a25
  world.player 1a7b58af
  world.random.seed 9c1d4b81
  world.stores.intents a69798cf
  world.stores.requests e754364a
  world.stores.movers 720f3d4b
  world.stores.character_bodies abd6196a
  world.stores.knockdowns e754364a
  world.stores.stamina a91bf781
  world.stores.inventory 4b9f86c8
  world.stores.weapons 40ee8da5
  world.stores.bullets e754364a
  world.stores.projectiles e754364a
  world.stores.rigid_bodies e754364a
  world.stores.explosions e754364a
  world.stores.health 01c0ed0b
  world.stores.attributes b0509a3e
  world.stores.effects e754364a
  world.stores.effect_requests e754364a
  world.stores.views bfac2603
  world.stores.attacks e754364a
  world.stores.staggers e754364a
  world.stores.memories e754364a
  world.stores.scripts 479166a0
  world.stores.last_steps e754364a
  world.stores.navigation d22eedd7
  world.stores.alife 788143a5
  world.stores.animation dbfa2a37
  world.stores.bodies dbfa2a37
  world.stores.volumes e754364a
  world.stores.corpses e754364a
  world.stores.factions e754364a
  progress.time.clock bc417627
  progress.time.elapsed 6ab6c301
  progress.time.tick 1d5ea25e
  progress.facts.stored e754364a
  progress.facts.changed e754364a
  progress.world_rules.rows e754364a
  progress.world_rules.redefined e754364a
  progress.state_machines.rows e754364a
  progress.state_machines.changed e754364a
  progress.state_machines.requests e754364a
  progress.state_machines.redefined e754364a
  progress.state_machines.last_number ec8a6283
  progress.transfers e754364a
  progress.life_changes e754364a
  progress.emitted_events e754364a
  rules.difficulties e754364a
  level.graph_level 8535f0dc
  level.entered ec8a6283
";

/// A-Life updates a few dozen times in it.
const FLIGHT_TICKS: u64 = 1_000;

/// The flight never turns, so rotations stay exact with any maths library, and never walks, as physics may differ
/// between machines.
fn flight_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    0 => vec![press(MovementAction::Forward, true)],
    200 => vec![press(MovementAction::Accel, true), press(MovementAction::Right, true)],
    350 => vec![press(MovementAction::Accel, false), press(MovementAction::Right, false)],
    400 => vec![world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: 60.0,
    }))],
    500 => vec![press(MovementAction::Up, true)],
    550 => vec![press(MovementAction::Up, false)],
    700 => vec![press(MovementAction::Left, true)],
    800 => vec![press(MovementAction::Left, false)],
    _ => Vec::new(),
  }
}

/// Nothing depends on a clock, thread, path or hash map order, so the digest is the same on every machine.
#[test]
fn pins_the_digest_of_a_fixed_flight() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  stepper.step(flight_at(0)).expect("a step");

  let online: usize = stepper.get_state().world.objects.get_online().len();

  for tick in 1..FLIGHT_TICKS {
    stepper.step(flight_at(tick)).expect("a step");
  }

  let game: &GameState = stepper.get_state();

  // More objects came online along the way, and A-Life still ran near the end.
  assert!(game.world.objects.get_online().len() > online);
  assert!(game.world.stores.alife.last_schedule.tick > Some(FLIGHT_TICKS - 30));

  let digests: GameStateDigests = GameStateDigests::of(stepper.get_time().tick, game);

  assert_eq!(digests.whole, GameStateDigest::of(stepper.get_time().tick, game));
  assert_pinned(&digests, "PINNED", PINNED, PINNED_FIELDS);
}

/// Checked along the flight and for each changed part.
#[test]
fn takes_the_digest_whole_beside_its_fields() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  for tick in 0..FLIGHT_TICKS {
    stepper.step(flight_at(tick)).expect("a step");

    let tick: u64 = stepper.get_time().tick;

    if tick.is_multiple_of(GameStateDigest::INTERVAL) {
      assert_eq!(
        GameStateDigests::of(tick, stepper.get_state()).whole,
        GameStateDigest::of(tick, stepper.get_state()),
        "at tick {tick}"
      );
    }
  }

  let game: GameState = stepped_alife_at(7);

  assert_eq!(GameStateDigests::of(3, &game).whole, GameStateDigest::of(3, &game));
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
    moved(|objects, id, place| objects.teleport_to(id, place, TeleportCause::Pose)),
    moved(ObjectRegistry::move_to),
    "the count of teleports is state"
  );
}

fn changed(change: fn(&mut GameState)) -> GameStateDigest {
  let mut game: GameState = state();

  change(&mut game);

  GameStateDigest::of(0, &game)
}

fn changed_fields(change: fn(&mut GameState)) -> GameStateDigests {
  let mut game: GameState = state();

  change(&mut game);

  GameStateDigests::of(0, &game)
}

/// No command writes the clock start, so it is changed by starting at another time.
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
            requests: _,
            movers: _,
            character_bodies: _,
            knockdowns: _,
            stamina: _,
            inventory: _,
            weapons: _,
            bullets: _,
            projectiles: _,
            rigid_bodies: _,
            explosions: _,
            health: _,
            attributes: _,
            effects: _,
            effect_requests: _,
            views: _,
            attacks: _,
            staggers: _,
            memories: _,
            scripts: _,
            last_steps: _,
            navigation: _,
            alife: _,
            animation: _,
            bodies: _,
            volumes: _,
            corpses: _,
            factions: _,
          },
      },
    progress:
      GameProgress {
        time: _,
        facts: _,
        world_rules: _,
        state_machines: _,
        transfers: _,
        life_changes: _,
        emitted_events: _,
      },
    rules: GameRules { difficulties: _ },
    difficulty: _,
    static_data: _,
    caches: _,
    level:
      GameLevelState {
        name: _,
        physics: _,
        obstacles: _,
        graph_level: _,
        navigation_mesh: _,
        crowd: _,
        identity: _,
        contents: _,
        volumes: _,
        entered: _,
      },
    channels: _,
    hooks: _,
    started_quests: _,
    logic_timers: _,
    logic_trace: _,
    handler_trace: _,
    pool: _,
  } = state();
  let GameClock {
    start_time: _,
    factor: _,
  } = GameClock::default();
  let base: GameStateDigests = changed_fields(|_| {});
  let moves = |paths: &[&str], change: fn(&mut GameState)| {
    let moved: GameStateDigests = changed_fields(change);

    assert_ne!(moved.whole, base.whole, "a change of {paths:?} moves no digest");
    assert_eq!(moved.fields.find_differences(&base.fields), paths);
  };

  change_each_part(&moves);
}

type PartChange = fn(&mut GameState);

/// Calls `moves` with the paths of the fields each change moves.
fn change_each_part(moves: &dyn Fn(&[&str], PartChange)) {
  moves(&["world.random.seed"], |game| {
    game.world.random = RandomStreams::new(game.world.random.get_seed() + 1);
  });
  moves(&["progress.time.elapsed"], |game| {
    game.progress.time.advance(Duration::from_millis(10));
  });
  moves(&["progress.time.clock"], |game| {
    game
      .progress
      .time
      .apply(GameTimeCommand::SetFactor { factor: 2.0 })
      .expect("taken");
  });
  moves(&["progress.time.clock"], |game| {
    game.progress.time = GameTime::new(GameClock {
      start_time: 0.0,
      ..*game.progress.time.get_clock()
    });
  });
  moves(&["progress.facts.changed", "progress.facts.stored"], |game| {
    static_data_mut(game).facts = read_definitions("[fact.test]\n").facts;
    game.apply(set_fact("test", None)).expect("taken");
  });
  moves(&["progress.world_rules.rows"], |game| {
    static_data_mut(game).world_rules =
      read_definitions("[fact.test]\n[rule.test]\nif = fact.test\ndo = set_fact(test)\n").rules;
    game.step_logic(Duration::from_millis(10), 0);
  });
  moves(&["progress.state_machines.requests"], |game| {
    let definitions: GameDefinitions =
      read_definitions("[state_machine.test]\ninitial = open\nautostart = true\nstates.open = { final = true }\n");
    let data = static_data_mut(game);

    data.facts = definitions.facts;
    data.state_machines = definitions.state_machines;
    game
      .apply(run_action("enter_state", None, &[("state_machine", "test")]))
      .expect("taken");
  });
  moves(
    &[
      "progress.state_machines.changed",
      "progress.state_machines.last_number",
      "progress.state_machines.requests",
      "progress.state_machines.rows",
    ],
    |game| {
      let definitions: GameDefinitions = read_script_definitions(
        "[quest.test]\nparameters.price = integer\nstarts.now = { if = param.price > 1, to = done }\n",
      );
      let data = static_data_mut(game);

      data.facts = definitions.facts;
      data.state_machines = definitions.state_machines;
      game
        .apply(run_action(
          "start_quest",
          None,
          &[("quest", "test"), ("values.price", "2")],
        ))
        .expect("taken");
    },
  );
  moves(
    &["progress.state_machines.changed", "progress.state_machines.rows"],
    |game| {
      static_data_mut(game).state_machines =
        read_definitions("[state_machine.test]\ninitial = open\nautostart = true\nstates.open = { final = true }\n")
          .state_machines;
      game.step_logic(Duration::from_millis(10), 0);
    },
  );
  moves(
    &[
      "progress.state_machines.changed",
      "progress.state_machines.redefined",
      "progress.state_machines.rows",
      "progress.world_rules.redefined",
      "progress.world_rules.rows",
    ],
    |game| {
      let definitions: GameDefinitions = read_definitions(
        "[fact.test]\n[rule.test]\nif = fact.test\ndo = set_fact(test)\n[state_machine.test]\ninitial = \
         open\nautostart = true\nstates.open = { final = true }\n",
      );
      let data = static_data_mut(game);
      let mut changes: StateKeyChanges = StateKeyChanges::default();

      data.world_rules = Arc::clone(&definitions.rules);
      data.state_machines = Arc::clone(&definitions.state_machines);
      game.step_logic(Duration::from_millis(10), 0);

      changes.add("rules", [String::from("test")]);
      changes.add("state_machines", [String::from("test")]);
      game.progress.world_rules.reconcile(&definitions.rules, &[], &changes);
      game
        .progress
        .state_machines
        .reconcile(&definitions.state_machines, &[], &changes);
    },
  );
  moves(&["rules.difficulties"], |game| {
    game
      .rules
      .difficulties
      .insert(String::from("gameplay"), DifficultyChoice::new("master"));
  });
  moves(&["world.objects.records"], |game| {
    game
      .world
      .objects
      .set_name(ObjectId::of_index(0), String::from("renamed"));
  });
  moves(
    &[
      "world.objects.ids",
      "world.objects.keys",
      "world.objects.levels",
      "world.objects.on_level",
      "world.objects.records",
    ],
    |game| {
      let placed: ObjectRecord = ObjectRecord {
        placement: Some(PlacementKey::new(Some("shore"), "door").expect("a key")),
        ..record(String::from("door"), "physic_object", Vec3::ZERO)
      };

      game.world.objects.create(placed, Some(*LEVEL)).expect("an id");
    },
  );
  moves(&["world.stores.alife"], |game| {
    let hooks: AlifeHooks = AlifeHooks::default();

    Alife::step(
      &LoopTime::new(Duration::from_millis(10)),
      AlifeContext {
        settings: &game.static_data.alife,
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
  moves(&["world.player"], |game| game.world.player = ObjectId::of_index(0));
  moves(&["level.graph_level"], |game| game.level.graph_level = None);
  moves(&["level.entered"], |game| game.level.entered += 1);
  moves(&["world.stores.intents"], |game| {
    game
      .apply(player_control(GameControl::Face(MovementHeading {
        yaw: 1.0,
        pitch: 0.0,
      })))
      .expect("taken");
  });
  moves(&["world.stores.movers"], |game| {
    game.apply(world_command(GameWorldCommand::Noclip)).expect("taken");
  });
  moves(&["world.stores.character_bodies"], |game| {
    let camera: MovementCamera = MovementCamera::looking_at(Vec3::Y, Vec3::ZERO);

    game
      .world
      .stores
      .character_bodies
      .insert(game.world.player, CharacterBody::new(camera), 0);
  });
  moves(&["world.stores.knockdowns"], |game| {
    game.world.stores.knockdowns = fallen_stepper().get_state().world.stores.knockdowns.clone();
  });
  moves(&["world.stores.staggers"], |game| {
    game.world.stores.staggers.insert(walker_id(), Stagger::default(), 0);
  });
  moves(&["world.stores.stamina"], |game| {
    let (tick, config): (u64, StaminaConfig) = (game.progress.time.get_tick(), game.static_data.stamina);

    game
      .world
      .stores
      .stamina
      .get_mut(game.world.player, tick)
      .expect("the player's stamina")
      .set_value(0.5, &config);
  });
  moves(&["world.stores.attributes"], |game| {
    let tick: u64 = game.progress.time.get_tick();
    let mut row: CreatureAttributes = CreatureAttributes::default();

    row.set_base(AttributeId::SATIETY, 0.5, &game.static_data.attributes);
    game.world.stores.attributes.insert(game.world.player, row, tick);
  });
  moves(&["world.stores.effects"], |game| {
    let tick: u64 = game.progress.time.get_tick();
    let lasting: EffectDefinition = EffectDefinition {
      duration: EffectDuration::Infinite,
      clock: EffectClock::Simulation,
      changes: Vec::new(),
      modifiers: Vec::new(),
      stacking: EffectStacking::default(),
    };
    let definitions: EffectDefinitions = EffectDefinitions::new(
      BTreeMap::from([(String::from("test"), lasting)]),
      &game.static_data.attributes,
    );
    let effect: EffectId = definitions.find("test").expect("the effect");
    let effects: ActiveEffects = ActiveEffects {
      effects: vec![ActiveEffect {
        effect,
        source: EffectSource::Item {
          item: walker_id(),
          entity: EntityName::new("medkit"),
        },
        applied: tick,
        end: None,
        stacks: 1,
      }],
    };

    static_data_mut(game).effects = definitions;
    game.world.stores.effects.insert(game.world.player, effects, tick);
  });
  // The player is online, so the new object is placed in its inventory.
  moves(
    &[
      "world.objects.children",
      "world.objects.ids",
      "world.objects.items",
      "world.objects.levels",
      "world.objects.on_level",
      "world.objects.online",
      "world.objects.parents",
      "world.objects.records",
      "world.objects.weapons",
      "world.stores.inventory",
    ],
    |game| {
      let items: ItemDefinitions = ItemDefinitions::new(
        [(EntityName::new("wpn_test"), ItemDefinition::new(ItemType::Firearm))],
        &AttributeRegistry::default(),
      );

      let player: ObjectId = game.world.player;

      static_data_mut(game).items = Arc::new(items);
      game.world.objects.bring_online(player, 0);

      let (mut inventory, objects) = edit_inventory(game);

      inventory
        .give(objects, player, &EntityName::new("wpn_test"))
        .expect("the player takes a given item");
    },
  );
  moves(&["world.stores.factions"], |game| {
    static_data_mut(game).relations =
      read_definitions("[relation_scale.faction]\nlevels.neutral = { attitude = neutral }\n[faction.loner]\n")
        .relations;

    let faction: FactionId = game.static_data.relations.factions.find("loner").expect("a faction");

    game.world.stores.factions.insert(game.world.player, faction, 0);
  });
  moves(&["world.stores.effect_requests"], |game| {
    let requests: EffectRequests = EffectRequests {
      requests: vec![EffectRequest::RemoveAll],
    };

    game.world.stores.effect_requests.insert(game.world.player, requests, 0);
  });
  moves(&["world.stores.requests"], |game| {
    game.apply(player_control(GameControl::Use)).expect("taken");
  });
  moves(&["world.stores.requests"], |game| {
    game
      .apply(player_control(GameControl::Weapon(WeaponCommand::Reload)))
      .expect("taken");
  });
  moves(&["world.objects.secondary_weapons"], |game| {
    let magazine: ObjectMagazine = ObjectMagazine {
      item: game.world.player,
      is_secondary: true,
    };

    game.world.objects.set_magazine(magazine, ObjectWeapon::NEW);
  });
  moves(&["world.stores.weapons"], |game| {
    let tick: u64 = game.progress.time.get_tick();

    game
      .world
      .stores
      .weapons
      .holders
      .get_mut(game.world.player, tick)
      .expect("the player's hands")
      .view = Vec3::X;
  });
  moves(&["world.stores.views"], |game| {
    let tick: u64 = game.progress.time.get_tick();

    game
      .world
      .stores
      .views
      .get_mut(game.world.player, tick)
      .expect("the player's view")
      .kick(0.1, 0.0);
  });
  moves(&["world.stores.projectiles"], |game| {
    let owner: ObjectId = game.world.player;

    game
      .world
      .stores
      .projectiles
      .insert(owner, Projectile::new(owner, Vec3::X, 0), 0);
  });
  moves(&["world.stores.rigid_bodies"], |game| {
    let item: ObjectId = game.world.player;

    game.world.stores.rigid_bodies.insert(item, RigidBody::default(), 0);
  });
  moves(&["world.stores.explosions"], |game| {
    let owner: ObjectId = game.world.player;

    game.world.stores.explosions.push(Explosion {
      entity: EntityName::new("grenade_f1"),
      position: Vec3::X,
      owner,
    });
  });
  moves(&["world.stores.attacks"], |game| {
    let player: ObjectId = game.world.player;

    game.world.stores.attacks.insert(player, AttackOrder::new(player, 0), 0);
  });
  moves(&["world.stores.memories"], |game| {
    let player: ObjectId = game.world.player;

    game.world.stores.memories.insert(
      ObjectId::of_index(0),
      CreatureMemory {
        stimuli: vec![Stimulus {
          subject: player,
          sense: Sense::Hit,
          tick: 0,
          position: Vec3::ZERO,
          strength: 0.5,
        }],
      },
      0,
    );
  });
  moves(&["world.stores.scripts"], |game| {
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
  moves(&["world.stores.scripts"], |game| {
    let mut values: NamedStore = NamedStore::default();

    values.set("visits", ScriptValue::Number(1.0));
    game.world.stores.scripts.values.insert(game.world.player, values, 0);
  });
  moves(&["world.stores.scripts"], |game| {
    let subscriptions: HandlerSubscriptions = HandlerSubscriptions {
      handlers: BTreeSet::from([Arc::from("on_hit")]),
    };

    game
      .world
      .stores
      .scripts
      .subscriptions
      .insert(game.world.player, subscriptions, 0);
  });
  moves(&["world.stores.last_steps"], |game| {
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
  moves(&["world.stores.bullets"], |game| {
    let shot: Shot = Shot {
      weapon: game.world.player,
      shooter: game.world.player,
      ammo: EntityName::new("ammo"),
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
      hit_probability: 1.0,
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
        player: None,
        hits: &mut Vec::new(),
      },
    )
    .expect("a flight");
    assert_eq!(game.world.stores.bullets.len(), 1, "the bullet flies up into the open");
  });
  moves(&["world.stores.navigation"], |game| {
    let mut followed: GameState = patrol_state();

    assert_eq!(followed.apply(follow_patrol()), Ok(()));
    game.world.stores.navigation.routes = followed.world.stores.navigation.routes;
  });
  moves(&["world.stores.navigation"], |game| {
    let mut followed: GameState = squad_state();

    assert_eq!(followed.apply(walk_patrol(squad_id(), PATROL)), Ok(()));
    assert!(!followed.world.stores.navigation.slots.is_empty());
    game.world.stores.navigation.slots = followed.world.stores.navigation.slots;
  });
  moves(&["world.stores.navigation"], |game| {
    let path: PathFollower = PathFollower {
      goal: MoveGoal {
        position: Vec3::X,
        speed: 1.0,
        acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
        is_stop: true,
      },
      status: MoveStatus::Moving,
      turns: Vec::new(),
      is_complete: false,
      end: None,
      searched_position: Vec3::X,
      leg_request: None,
      progress: None,
    };

    game.world.stores.navigation.paths.insert(walker_id(), path, 0);
  });
  moves(&["world.stores.navigation"], |game| {
    let give_way: GiveWay = GiveWay {
      goal: MoveGoal {
        position: Vec3::X,
        speed: 1.0,
        acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
        is_stop: true,
      },
      until: 10,
      rank: player_id(),
    };

    game.world.stores.navigation.give_ways.insert(walker_id(), give_way, 0);
  });

  moves(&["world.stores.animation"], |game| {
    let mut walked: GameState = patrol_state();

    CreatureMotions::step(
      &LoopTime::new(Duration::from_millis(10)),
      CreatureMotionsContext {
        config: &walked.static_data.animation,
        stores: &mut walked.world.stores.animation,
        objects: &walked.world.objects,
        find_lead: &|_| None,
        find_speed: &|_| 0.0,
        seed: walked.world.random.get_seed(),
      },
    );
    assert!(walked.world.stores.animation.motions.get(walker_id()).is_some());
    game.world.stores.animation = walked.world.stores.animation;
  });
  moves(
    &["world.objects.creatures", "world.objects.online", "world.stores.bodies"],
    |game| {
      let GameState { world, caches, .. } = game;
      let GameWorld { objects, stores, .. } = world;

      objects.set_creature(walker_id(), ObjectCreature { health: 1.0 });
      objects.bring_online(walker_id(), 0);
      stores.bodies.step(
        &LoopTime::new(Duration::from_millis(10)),
        CreatureBodiesContext {
          objects,
          models: caches.body_models_mut(),
        },
      );
      assert!(!stores.bodies.get_missing().is_empty());
    },
  );
  moves(&["world.stores.corpses"], |game| {
    assert!(game.world.stores.corpses.register(walker_id(), 0));
  });
  moves(&["world.stores.volumes"], |game| {
    game.world.stores.volumes.replace(
      vec![VolumeOccupant {
        creature: walker_id(),
        volume: ObjectId::of_index(2),
        placement: PlacementKey::new(Some("shore"), "yard").expect("a key"),
      }],
      &mut Vec::new(),
    );
  });
  moves(&["progress.transfers"], |game| {
    game.progress.transfers.push(ObjectTransfer {
      object: ObjectId::of_index(2),
      entity: EntityName::new("medkit"),
      from: None,
      to: Some(walker_id()),
    });
  });
  moves(&["progress.life_changes"], |game| {
    game.progress.life_changes.push(walker_id());
  });
  moves(&["progress.emitted_events"], |game| {
    game.progress.emitted_events.push(EmittedEvent {
      delay: Duration::ZERO,
      event: game.static_data.events.find("death").expect("the game's own"),
      fields: ExpressionFields::default(),
      due: 1,
    });
  });
  moves(&["progress.time.tick"], |game| {
    game.progress.time.end_step(&LoopTime::new(Duration::ZERO));
  });
  moves(&["world.stores.health"], |game| {
    let player: ObjectId = game.world.player;

    game.world.stores.health.killed.insert(player, 3, 0);
  });
  moves(&["world.objects.ammo"], |game| {
    assert!(
      game
        .world
        .objects
        .set_ammo(ObjectId::of_index(0), ObjectAmmo { rounds: 30 })
    );
  });
  moves(&["world.objects.boxes"], |game| {
    let closed: ObjectBox = ObjectBox {
      is_closed: !ObjectBox::default().is_closed,
      ..ObjectBox::default()
    };

    assert!(game.world.objects.set_box(ObjectId::of_index(0), closed));
  });
  moves(&["world.objects.schedules"], |game| {
    let schedule: ObjectSchedule = ObjectSchedule {
      kind: ObjectScheduleKind::Creature,
      direct_control: true,
      updated: None,
    };

    assert!(game.world.objects.set_schedule(ObjectId::of_index(0), schedule));
  });
  moves(&["world.objects.groups", "world.objects.members"], |game| {
    assert!(
      game
        .world
        .objects
        .join_group(ObjectId::of_index(0), ObjectId::of_index(1))
    );
  });
  moves(&["world.objects.traders"], |game| {
    assert!(game.world.objects.set_trader(ObjectId::of_index(0), trader()));
  });
  moves(&["world.objects.traders", "world.objects.used_characters"], |game| {
    let objects: &mut ObjectRegistry = &mut game.world.objects;

    assert!(objects.set_trader(ObjectId::of_index(0), trader()));
    assert!(objects.assign_character(
      ObjectId::of_index(0),
      ObjectCharacter {
        id: String::from("sim_stalker_novice"),
        rank: None,
        reputation: None,
        visual: None,
      }
    ));
  });
  moves(&["world.objects.visuals"], |game| {
    let visual: ObjectVisual = ObjectVisual::of_name("actors\\stalker_neutral").expect("a visual");

    assert!(game.world.objects.set_visual(ObjectId::of_index(0), visual));
  });
  moves(&["world.objects.teleports"], |game| {
    let objects: &mut ObjectRegistry = &mut game.world.objects;
    let place: ObjectPlace = objects.get_place(ObjectId::of_index(2)).expect("a place");

    assert!(objects.teleport_to(ObjectId::of_index(2), place, TeleportCause::Pose));
  });
  moves(
    &["world.objects.cuts", "world.objects.records", "world.objects.teleports"],
    |game| {
      let objects: &mut ObjectRegistry = &mut game.world.objects;
      let place: ObjectPlace = ObjectPlace {
        position: Vec3::new(3.0, 0.0, 400.0),
        ..objects.get_place(ObjectId::of_index(2)).expect("a place")
      };

      assert!(objects.teleport_to(ObjectId::of_index(2), place, TeleportCause::Pose));
    },
  );
}

/// With the reason no change moves it.
struct UnmovedField {
  path: &'static str,
  reason: &'static str,
}

/// Fields that [`change_each_part`] never moves.
const UNMOVED_FIELDS: [UnmovedField; 1] = [UnmovedField {
  path: "tick",
  reason: "the tick a digest is taken at, beside the state: `tells_two_states_apart_by_one_value` moves it",
}];

#[test]
fn moves_every_field_by_a_change_of_some_part() {
  let base: GameStateDigests = changed_fields(|_| {});
  let moved: RefCell<BTreeSet<String>> = RefCell::new(BTreeSet::new());

  change_each_part(&|_, change| {
    let changed: GameStateDigests = changed_fields(change);

    moved.borrow_mut().extend(
      changed
        .fields
        .find_differences(&base.fields)
        .into_iter()
        .map(String::from),
    );
  });

  let moved: BTreeSet<String> = moved.into_inner();
  let unmoved: Vec<String> = base
    .list_fields()
    .into_iter()
    .filter(|path| !moved.contains(path) && !UNMOVED_FIELDS.iter().any(|field| field.path == path))
    .collect();

  assert!(unmoved.is_empty(), "no change of a part moves the fields {unmoved:?}");

  for field in &UNMOVED_FIELDS {
    assert!(
      !moved.contains(field.path),
      "`{}` is listed as moved by no change ({}), but a change moves it",
      field.path,
      field.reason
    );
  }
}

/// Has no character yet.
fn trader() -> ObjectTrader {
  ObjectTrader {
    profile: String::from("sim_default_stalker"),
    character: None,
    rank: None,
    reputation: None,
    is_infinite_ammo: true,
  }
}

#[test]
fn leaves_the_patrols_graph_and_settings_the_movement_layers_share_out_of_the_digest() {
  let base: GameStateDigest = changed(|_| {});

  assert_eq!(
    changed(|game| {
      let shared: GameState = patrol_state();

      let configs: &mut GameStaticData = static_data_mut(game);

      configs.graph = Arc::clone(&shared.static_data.graph);
      configs.navigation = shared.static_data.navigation.clone();
      game.level.contents = shared.level.contents;
    }),
    base
  );
}

/// Physics is compared through the player it moves, and hooks hold functions.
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
      let mut module: ScriptModule = ScriptModule::new("test");

      module.add_before_hit_handler(Arc::new(|_, _| Ok(HandlerAnswer::Refuse)));
      game.hooks = ResolvedHooks::resolve(&[module], &EventDefinitions::default()).expect("the script's hooks");
    }),
    base
  );
}

/// Ordinals start over each tick, so they affect no later draw.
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
