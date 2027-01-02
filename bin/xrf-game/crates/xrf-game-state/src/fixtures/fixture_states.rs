//! Test games of the simulation, their builders and the helpers its tests share. They use no window, presentation or
//! tools type.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use xray_gamemtl::GameMtlFile;
use xray_level::{LevelCformFace, LevelCformGeometry};
use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::{AnimationConfig, CreatureGait, CreatureGaits, CreatureKind};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BulletMaterials};
use xrf_game_body::BodyModelCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_collision::{Obstacles, ShellCache};
use xrf_game_contract::{
  CreatureType, CreatureTypes, ItemType, MovementAction, MovementInputKind, MovementInputState, ViewState,
};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_effects::EffectDefinitions;
use xrf_game_expression::{ExpressionField, ExpressionType};
use xrf_game_facts::WorldFacts;
use xrf_game_graph::{
  GamePatrolBuilder, GamePatrolLink, GamePatrolPoint, GamePatrols, GraphEdge, GraphVertex, GraphVertexId, LevelId,
  WorldGraph, WorldGraphBuilder,
};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{
  CreatureInventories, CreatureInventoryDefinition, InventoryConfig, InventoryMut, ItemDefinition, SlotDefinition,
  SlotDefinitions, WornShare,
};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopObserver, LoopSession, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementConfig, MovementInput, MovementMode, WalkMode, WalkStance};
use xrf_game_navigation::{Crowd, NavigationConfig};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTeleports,
  TeleportCause,
};
use xrf_game_script::{
  EventDefinitions, GameActionCommand, HandlerTrace, LogicTimers, LogicTrace, RuleStates, StartedQuests,
  WorldStateMachines,
};
use xrf_game_serialization::StateReadNote;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_game_sound::{MaterialSoundsConfig, SoundRangeCache};
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_volumes::VolumeIndex;
use xrf_game_weapons::{WeaponConfigKey, WeaponHand};
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_job::parallel::ThreadPool;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::NavigationMesh;
use xrf_navigation_mesh::fixtures::FloorPlan;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::difficulty::difficulty_values::DifficultyValues;
use crate::fixtures::definition_fixtures::read_definitions;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::phase::game_channels::GameChannels;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_start::GameStart;
use crate::spawn::level::level_contents::LevelContents;
use crate::state::game_caches::GameCaches;
use crate::state::game_command::GameCommand;
use crate::state::game_command_kind::GameCommandKind;
use crate::state::game_command_source::GameCommandSource;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_level_visuals::GameLevelVisuals;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;

/// Stalker who walks and runs at the game's own speeds.
const WALKER_DEFINITIONS: &str = "\
[entity.stalker]
creature = stalker

[creature.stalker]
type = stalker
locomotion = stalker

[creature_locomotion.stalker]
walk_speed = 1.1
run_speed = 3
turn_rate = 3.1415927
";

/// Stalker who hears weapons at ten times their strength.
const LISTENER_DEFINITIONS: &str = "\
[entity.stalker]
creature = stalker

[creature.stalker]
type = stalker
perception = stalker

[creature_perception.stalker]
hearing.factors.weapon = 10
";

/// Counter of the commands taken, as a recording would write them, for tests that must send the loop nothing to record.
pub struct CommandCount(pub Arc<AtomicUsize>);

impl LoopObserver<GameState> for CommandCount {
  fn on_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.0.fetch_add(commands.len(), Ordering::Relaxed);
  }

  fn on_step(&mut self, _: &LoopStepper<GameState>) {}

  fn on_restore(&mut self, _: u64, _: &LoopStepper<GameState>) {}

  fn on_replay_end(&mut self, _: &LoopStepper<GameState>) {}
}

/// Senders of the commands taken, in order, for tests of who a command is sent as.
#[derive(Clone, Default)]
pub struct CommandSources(Arc<Mutex<Vec<GameCommandSource>>>);

impl CommandSources {
  /// Returns the senders so far.
  pub fn get(&self) -> Vec<GameCommandSource> {
    self.0.lock().expect("the senders").clone()
  }
}

impl LoopObserver<GameState> for CommandSources {
  fn on_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self
      .0
      .lock()
      .expect("the senders")
      .extend(commands.iter().map(|command| command.source));
  }

  fn on_step(&mut self, _: &LoopStepper<GameState>) {}

  fn on_restore(&mut self, _: u64, _: &LoopStepper<GameState>) {}

  fn on_replay_end(&mut self, _: &LoopStepper<GameState>) {}
}

/// Length of one tick at the game rate.
pub const STEP: Duration = Duration::from_millis(10);

/// Creates a stepper of the test game at the game rate.
pub fn stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, state())
}

/// Starts a loop that steps `state` in `session` at the game rate from now.
pub fn start_loop(state: GameState, session: LoopSession<GameState>) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, session).expect("the loop starts")
}

/// Creates the input of a key bound to `action`, pressed or released.
pub fn press_kind(action: MovementAction, is_pressed: bool) -> MovementInputKind {
  MovementInputKind::Action { action, is_pressed }
}

/// Creates the command that gives the player `control`, as its keys and windows do.
pub fn player_control(control: GameControl) -> GameCommand {
  control_command(GameControlCommand {
    creature: player_id().get_raw(),
    control,
  })
}

/// Creates the command of `control` as a player sends it.
pub fn control_command<L>(control: GameControlCommand) -> GameCommand<L> {
  GameCommand {
    source: GameCommandSource::Player,
    kind: GameCommandKind::Control(control),
  }
}

/// Creates the command of `change` as a console line sends it.
pub fn world_command<L>(change: GameWorldCommand<L>) -> GameCommand<L> {
  GameCommand {
    source: GameCommandSource::Console,
    kind: GameCommandKind::World(change),
  }
}

/// Creates the command that sets `fact` to `value`, or to true without one.
pub fn set_fact(fact: &str, value: Option<&str>) -> GameCommand {
  match value {
    Some(value) => run_action("set_fact", None, &[("fact", fact), ("value", value)]),
    None => run_action("set_fact", None, &[("fact", fact)]),
  }
}

/// Creates the command that emits `event` with the objects of `fields`. What else one of the game's own events needs is
/// given too: the first of those objects, or a number or text.
pub fn emit_event<'f>(event: &str, fields: impl IntoIterator<Item = (&'f str, u64)>) -> GameCommand {
  let fields: Vec<(String, String)> = fields
    .into_iter()
    .map(|(field, object)| (format!("fields.{field}"), object.to_string()))
    .collect();
  let events: EventDefinitions = EventDefinitions::default();
  let needed: &[ExpressionField] = events
    .find(event)
    .and_then(|id| events.get(id))
    .map_or(&[], |event| &event.fields);
  let missing: Vec<(String, String)> = needed
    .iter()
    .filter(|field| !field.is_optional)
    .map(|field| (format!("fields.{}", field.name), field))
    .filter(|(path, _)| fields.iter().all(|(given, _)| given != path))
    .filter_map(|(path, field)| match field.r#type {
      ExpressionType::Object => Some((path, fields.first()?.1.clone())),
      _ => Some((path, String::from("1"))),
    })
    .collect();
  let parameters: Vec<(&str, &str)> = std::iter::once(("event", event))
    .chain(
      fields
        .iter()
        .chain(&missing)
        .map(|(field, object)| (field.as_str(), object.as_str())),
    )
    .collect();

  run_action("emit_event", None, &parameters)
}

/// Creates the command that runs `action` on `object` with `parameters`, each written as in a definition.
pub fn run_action(action: &str, object: Option<ObjectId>, parameters: &[(&str, &str)]) -> GameCommand {
  let mut command: GameActionCommand = GameActionCommand::new(action);

  if let Some(object) = object {
    command = command.with_object(object);
  }

  for (name, text) in parameters {
    command = command.with_parameter(name, *text);
  }

  world_command(GameWorldCommand::RunAction(command))
}

/// Creates the command that has `attacker` attack `target`.
pub fn order_attack(attacker: ObjectId, target: ObjectId) -> GameCommand {
  run_action("attack", Some(attacker), &[("target", &target.to_string())])
}

/// Creates the command that sets off the explosion of `entity` at `position`.
pub fn explode(entity: &str, position: Vec3) -> GameCommand {
  let Vec3 { x, y, z } = position;

  run_action(
    "explode",
    None,
    &[("explosive", entity), ("position", &format!("{x}, {y}, {z}"))],
  )
}

/// Creates the command that walks `object` along `patrol`, turning back at a dead end.
pub fn walk_patrol(object: ObjectId, patrol: &str) -> GameCommand {
  run_action("walk_patrol", Some(object), &[("patrol", patrol)])
}

/// Creates the command of `action` pressed or released by the player's keys.
pub fn press(action: MovementAction, is_pressed: bool) -> GameCommand {
  player_control(GameControl::Input(MovementInput {
    at: Duration::ZERO,
    kind: press_kind(action, is_pressed),
  }))
}

/// Asserts that `actual` is within a tenth of a millimetre of `expected` on every axis.
pub fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} is not {expected}");
}

/// Returns the game milliseconds from midnight to `hours`:`minutes`.
pub fn time_of_day_ms(hours: u32, minutes: u32) -> u32 {
  (hours * 60 + minutes) * 60 * 1000
}

/// Creates the loop frame of `tick` at 9:00 with time factor ten, the camera at the origin and ten game milliseconds
/// elapsed per tick.
pub fn latest_frame(tick: u64) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      is_limping: false,
      ground: None,
      time_of_day: 9.0 * 3600.0,
      elapsed: tick * 10,
      elapsed_per_tick: 10,
      time_factor: 10.0,
      poses: Vec::new(),
      flights: Vec::new(),
      level_entered: 0,
      graph_level: Some(*LEVEL),
      player: ObjectId::of_index(0),
      hand: None,
    },
  }
}

/// Played level, with all test objects.
pub static LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(0, "shore"));

/// Level the test spawn places the player on. It is not the played level, so the start teleport moves the player to the
/// played one.
pub static SPAWN_LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(2, "cellar"));

/// Number of stalkers in the field.
pub const STALKERS: u16 = 50;

/// Returns the id of the player, created after the field of stalkers.
pub fn player_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS))
}

/// Returns whether the registry's index of `level` holds the player.
pub fn holds_player(objects: &ObjectRegistry, level: LevelId) -> bool {
  objects.get_level_objects(level).any(|id| id == player_id())
}

/// Returns an AK-74 drawn and idle in a frame, without dispersion.
pub fn drawn_rifle() -> GameHandFrame {
  GameHandFrame {
    hand: WeaponHand::new(ObjectId::of_index(7), EntityName::new("wpn_ak74")),
    config: WeaponConfigKey::new(EntityName::new("wpn_ak74")),
    appearance: None,
    now: 0,
    dispersion: 0.0,
    sight: None,
    throw_charge: None,
  }
}

/// Returns the model of the AK-74 of `drawn_rifle` in `fire_mode`, with 27 of 30 rounds loaded and 90 carried.
pub fn loaded_rifle(fire_mode: Option<i8>) -> GameWeaponModel {
  GameWeaponModel {
    rounds: 27,
    magazine_size: 30,
    ammo: Some(EntityName::new("ammo_5_45x39_fmj")),
    carried: 90,
    fire_mode,
  }
}

/// Creates the record of an object `name` of `entity` at `position`, facing `+z` on vertex 0 of both graphs and
/// switched by distance.
pub fn record(name: String, entity: &str, position: Vec3) -> ObjectRecord {
  ObjectRecord {
    entity: EntityName::new(entity),
    name,
    position,
    direction: Vec3::Z,
    game_vertex: Some(GraphVertexId::of_index(0)),
    placement: None,
    story_id: None,
    switching: ObjectSwitching::ByDistance,
    is_level_scoped: false,
  }
}

/// Creates a new game with an object every 20 m along `+z` on one level and an empty physics world. The player was
/// teleported there from the spawn level and flies at the origin, looking along the objects.
pub fn state() -> GameState {
  state_in(PhysicsWorld::new().expect("a world"))
}

/// Creates the game of [`state`] over the level of `physics`.
pub(crate) fn state_in(physics: PhysicsWorld) -> GameState {
  state_on(physics, MovementCamera::default(), MovementMode::Fly)
}

/// Creates the game of [`state`] with the player on foot at the origin of a 400 m floor at `y = 0`.
pub fn walking_state() -> GameState {
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);
  let mut state: GameState = state_on(
    floor(),
    MovementCamera::looking_at(Vec3::new(0.0, eye, 0.0), Vec3::new(0.0, eye, 1.0)),
    MovementMode::Walk,
  );

  state
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  state
}

fn state_on(physics: PhysicsWorld, camera: MovementCamera, mode: MovementMode) -> GameState {
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  for index in 0..STALKERS {
    objects.create(
      record(
        format!("stalker_{index}"),
        "stalker",
        Vec3::new(0.0, 0.0, f32::from(index) * 20.0),
      ),
      Some(*LEVEL),
    );
  }

  let player: Option<ObjectId> = objects.create(
    record(String::from("actor"), "actor", Vec3::new(-500.0, 0.0, -500.0)),
    Some(*SPAWN_LEVEL),
  );

  assert_eq!(player, Some(player_id()));

  let creature_types: Arc<CreatureTypes> = Arc::new(CreatureTypes::new([
    (EntityName::new("actor"), CreatureType::Actor),
    (EntityName::new("stalker"), CreatureType::Stalker),
  ]));
  let mut state: GameState = GameState {
    world: GameWorld {
      objects,
      player: player_id(),
      random: RandomStreams::new(7),
      stores: GameStores::of_player(player_id(), camera, mode),
    },
    progress: GameProgress {
      time: GameTime::new(GameClock::default()),
      facts: WorldFacts::default(),
      world_rules: RuleStates::default(),
      state_machines: WorldStateMachines::default(),
      transfers: Vec::new(),
      life_changes: Vec::new(),
      emitted_events: Vec::new(),
    },
    rules: GameRules::default(),
    difficulty: DifficultyValues::default(),
    static_data: Arc::new(GameStaticData {
      movement: MovementConfig::default(),
      stamina: StaminaConfig::default(),
      metabolism: MetabolismConfig::default(),
      inventory: InventoryConfig {
        creatures: Arc::new(CreatureInventories::new([
          (
            EntityName::new("actor"),
            Arc::new(CreatureInventoryDefinition {
              max_weight: 35.0,
              is_weight_limited: false,
              is_auto_wield: true,
              slots: BTreeMap::from([
                (String::from("belt"), 0),
                (String::from("outfit"), 1),
                (String::from(PRIMARY_SLOT), 1),
                (String::from("sidearm"), 1),
              ])
              .into(),
            }),
          ),
          (
            EntityName::new("stalker"),
            Arc::new(CreatureInventoryDefinition {
              max_weight: 35.0,
              is_weight_limited: true,
              is_auto_wield: false,
              slots: BTreeMap::from([(String::from(PRIMARY_SLOT), 1), (String::from("sidearm"), 1)]).into(),
            }),
          ),
        ])),
        slots: Arc::new(create_slots()),
        ..InventoryConfig::default()
      },
      items: Arc::default(),
      creature_types,
      creature_shapes: Arc::default(),
      entities: Arc::new(GameEntities::new([
        (
          EntityName::new("inventory_box"),
          EntityDefinition {
            is_solid: true,
            ..EntityDefinition::default()
          },
        ),
        (
          EntityName::new("smart_terrain"),
          EntityDefinition {
            is_smart_terrain: true,
            ..EntityDefinition::default()
          },
        ),
      ])),
      lights: Arc::default(),
      configs: None,
      weapons: Arc::default(),
      ballistics: BallisticsConfig::default(),
      bullet_materials: BulletMaterials::default(),
      health: HealthConfigs::default(),
      explosions: Arc::default(),
      projectiles: Arc::default(),
      monster_attacks: Arc::default(),
      staggers: Arc::default(),
      perception: read_definitions(LISTENER_DEFINITIONS).creatures.perceptions,
      attributes: AttributeRegistry::default(),
      effects: EffectDefinitions::default(),
      facts: Arc::default(),
      events: Arc::default(),
      world_rules: Arc::default(),
      state_machines: Arc::default(),
      animation: AnimationConfig::default(),
      graph: Arc::new(create_bare_graph()),
      navigation: NavigationConfig::default(),
      alife: AlifeSettings::default(),
      sound_table: Arc::default(),
      material_sounds: MaterialSoundsConfig::default(),
      death_loot: DeathLootConfig::default(),
      loot_counts: Arc::default(),
      body_zones: Arc::default(),
      damage_types: Arc::default(),
      relations: Arc::default(),
      creature_species: Arc::default(),
      difficulties: Arc::default(),
      body_release: BodyReleaseConfig::default(),
      characters: Arc::default(),
      engine: XrayEngine::default(),
    }),
    caches: GameCaches::new(
      BodyModelCache::new(Arc::new(FixtureSkeletons::of_fixture()), BTreeMap::new()),
      ShellCache::new(Arc::new(FixtureShells::of_fixture())),
      SoundRangeCache::new(Arc::new(FixtureSoundRanges::default())),
      GameCustomData::default(),
    ),
    level: GameLevelState {
      name: String::from("floor"),
      physics,
      obstacles: Obstacles::default(),
      graph_level: Some(*LEVEL),
      navigation_mesh: None,
      crowd: Crowd::default(),
      identity: 0,
      contents: LevelContents::default(),
      volumes: VolumeIndex::default(),
      entered: 0,
    },
    channels: GameChannels::default(),
    hooks: ResolvedHooks::default(),
    started_quests: StartedQuests::default(),
    logic_timers: LogicTimers::default(),
    logic_trace: LogicTrace::default(),
    handler_trace: HandlerTrace::default(),
    pool: None,
  };

  assert!(place_player_record(&mut state), "the player's record");

  state
}

/// Returns every hook as a new game resolves it at its start.
pub fn resolved_hooks() -> ResolvedHooks {
  GameStart::create_hooks(&EventDefinitions::default()).expect("the game's hooks")
}

/// Creates the test game with the hooks of a new game.
pub fn hooked_state() -> GameState {
  GameState {
    hooks: resolved_hooks(),
    ..state()
  }
}

/// Patrol of the patrol state: a fork by stalker 1, whose two ends each lead back.
pub(crate) const PATROL: &str = "walk";

/// Stalker that walks the patrol, 20 m along the field.
pub fn walker_id() -> ObjectId {
  ObjectId::of_index(1)
}

/// Creates the command that sends the walker along its patrol, turning back at a dead end.
pub fn follow_patrol() -> GameCommand {
  walk_patrol(walker_id(), PATROL)
}

/// Creates the test game with the patrol `walk` by stalker 1 on the ground of [`ground_mesh`]. Every stalker is a
/// living creature walking at 1.1 m/s, and stalker 1 is online.
pub fn patrol_state() -> GameState {
  let mut state: GameState = state();
  let point = |x: f32, z: f32| GamePatrolPoint {
    position: Vec3::new(x, 0.0, z),
    name: None,
    flags: 0,
  };
  let mut patrol: GamePatrolBuilder = GamePatrolBuilder::default();

  for point in [point(2.0, 20.0), point(2.0, 26.0), point(-3.0, 24.0)] {
    patrol.add_point(point);
  }

  for (from, to) in [(0, 1), (0, 2), (1, 0), (2, 0)] {
    patrol.add_link(from, GamePatrolLink { to, weight: 1.0 });
  }

  let mut patrols: GamePatrols = GamePatrols::default();

  patrols
    .add(String::from(PATROL), patrol)
    .expect("the test patrol builds");

  let objects: &mut ObjectRegistry = &mut state.world.objects;

  for index in 0..u32::from(STALKERS) {
    objects.set_creature(ObjectId::of_index(index), ObjectCreature { health: 1.0 });
  }

  objects.bring_online(walker_id(), 0);
  state.level.navigation_mesh = Some(ground_mesh(0.0));
  state.level.contents.patrols = Arc::new(patrols);

  let configs: &mut GameStaticData = static_data_mut(&mut state);

  configs.graph = Arc::new(graph());
  configs.navigation = NavigationConfig {
    locomotion: read_definitions(WALKER_DEFINITIONS).creatures.locomotions,
  };
  configs.animation = AnimationConfig {
    gaits: Arc::new(CreatureGaits::new(BTreeMap::from([(
      EntityName::new("stalker"),
      CreatureGait {
        kind: CreatureKind::Stalker,
        walk_speed: 1.1,
        run_speed: 3.0,
      },
    )]))),
    deaths: Arc::default(),
  };

  state
}

/// Creates the navigation mesh of the ground under the patrol and the squad, flat at `height` metres: one-metre cells
/// whose middles go from -5 to 5 along x and from 15 to 65 along z.
pub fn ground_mesh(height: f32) -> Arc<NavigationMesh> {
  ground_mesh_over(|_, _| Some(height))
}

/// Creates [`ground_mesh`] with each cell flat at the height `get_height` returns for its column and row, and no ground
/// for `None`. Lower ground beside a ledge is linked downwards.
pub(crate) fn ground_mesh_over(get_height: impl Fn(u32, u32) -> Option<f32>) -> Arc<NavigationMesh> {
  let (_, mesh) = FloorPlan::new(11, 51, get_height)
    .place(Vec2::new(-5.5, 14.5), 1.0)
    .with_drops()
    .build();

  Arc::new(mesh)
}

/// Creates the navigation mesh of a level of one-metre cells from x 0 and z 0: a floor of 8 by 8 cells at height 0,
/// with a roof 3 m over its last four columns. A drop leads from the roof to the floor's column 3 at row 2.
pub fn navigation_mesh() -> NavigationMesh {
  let mut plan: FloorPlan = FloorPlan::new(8, 8, |column, _| (column >= 4).then_some(3.0)).place(Vec2::ZERO, 1.0);

  plan.add_floor(8, 8, |_, _| Some(0.0));
  // Of two cells one over the other, the link starts at the roof's, which was added first.
  plan.add_link((4, 2), (3, 2));

  plan.build().1
}

/// Squad of the squad state, created after the player.
pub(crate) fn squad_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS) + 1)
}

/// Members of the squad in order: the walker, its commander, then stalkers 2 and 3.
pub(crate) fn squad_members() -> [ObjectId; 3] {
  [walker_id(), ObjectId::of_index(2), ObjectId::of_index(3)]
}

/// Creates the patrol state with the walker leading an online squad of [`squad_members`].
pub fn squad_state() -> GameState {
  let mut state: GameState = patrol_state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let squad: Option<ObjectId> = objects.create(
    ObjectRecord {
      switching: ObjectSwitching::Group,
      ..record(String::from("squad"), "squad", Vec3::new(0.0, 0.0, 20.0))
    },
    Some(*LEVEL),
  );

  assert_eq!(squad, Some(squad_id()));
  assert!(objects.form_group(squad_id(), None));

  for member in squad_members() {
    assert!(objects.join_group(squad_id(), member));
  }

  objects.bring_online(squad_id(), 0);

  state
}

/// Arrival point of the test graph on [`NEXT_LEVEL`], in that level's space.
pub(crate) const ARRIVAL: Vec3 = Vec3::new(30.0, 4.0, -7.0);

/// Graph level joined to the test level by the test graph's one edge.
pub static NEXT_LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(1, "hilltop"));

/// Creates the test game over the test graph, with an edge from its vertex on the test level to [`ARRIVAL`] on
/// [`NEXT_LEVEL`].
pub fn travel_state() -> GameState {
  let mut state: GameState = state();

  give_travel_graph(&mut state);

  state
}

/// Teleports the player's record to its body's feet on the played graph level, at the level's game vertex nearest them.
/// Returns whether the player has a record and a body.
pub fn place_player_record(state: &mut GameState) -> bool {
  let (Some(standing), Some(body)) = (
    state.world.objects.get_place(state.world.player),
    state.get_player_body(),
  ) else {
    return false;
  };
  let feet: Vec3 = body.get_feet();
  let level: Option<LevelId> = state.level.graph_level;

  state.world.objects.teleport_to(
    state.world.player,
    ObjectPlace {
      position: feet,
      direction: standing.direction,
      level,
      game_vertex: level.and_then(|level| state.static_data.graph.find_nearest_on_level(level, feet)),
    },
    TeleportCause::LevelStart,
  )
}

/// Gives `state` the test graph and places the player's record on it again.
pub fn give_travel_graph(state: &mut GameState) {
  static_data_mut(state).graph = Arc::new(graph());
  assert!(place_player_record(state), "the player's record");
}

/// Creates the entry of the next level, as built beside the loop.
pub fn next_level(graph_level: Option<LevelId>, navigation_mesh: Option<Arc<NavigationMesh>>) -> GameLevelEntry {
  GameLevelEntry {
    visuals: fixture_visuals(),
    level: GameLevelState {
      name: String::from("hilltop"),
      physics: PhysicsWorld::new().expect("a world"),
      obstacles: Obstacles::default(),
      graph_level,
      navigation_mesh,
      crowd: Crowd::default(),
      identity: 0,
      contents: LevelContents::default(),
      volumes: VolumeIndex::default(),
      entered: 0,
    },
  }
}

/// Returns the visuals of the fixtures' skeletons and shells, as in the fixture state's caches.
pub fn fixture_visuals() -> GameLevelVisuals {
  GameLevelVisuals {
    skeletons: Arc::new(FixtureSkeletons::of_fixture()),
    shells: Arc::new(FixtureShells::of_fixture()),
  }
}

/// Creates a graph of the test levels without a vertex, so nothing travels but a save can name each level.
fn create_bare_graph() -> WorldGraph {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for name in ["shore", "hilltop", "cellar"] {
    builder.add_level(name);
  }

  builder.build().expect("the bare graph builds")
}

/// Creates the test graph with the level names of the travel tests.
fn graph() -> WorldGraph {
  graph_named("shore", "hilltop")
}

/// Creates a game graph with a vertex at the origin of the test level, named `level`, and one at [`ARRIVAL`] on
/// [`NEXT_LEVEL`], named `next_level`. A kilometre-long edge joins them.
pub(crate) fn graph_named(level: &str, next_level: &str) -> WorldGraph {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for (name, level_point, game_x) in [(level, Vec3::ZERO, 0.0), (next_level, ARRIVAL, 1000.0)] {
    let level: LevelId = builder.add_level(name);

    builder.add_vertex(GraphVertex {
      level,
      level_point,
      game_point: Vec3::new(game_x, 0.0, 0.0),
      kind: [0; 4],
    });
  }

  for (from, to) in [(0, 1), (1, 0)] {
    builder.add_edge(
      GraphVertexId::of_index(from),
      GraphEdge {
        to: GraphVertexId::of_index(to),
        distance: 1000.0,
      },
    );
  }

  builder.build().expect("the test graph builds")
}

/// Creates a world with the floor of [`floor_geometry`], without named materials.
fn floor() -> PhysicsWorld {
  world_of(&floor_geometry())
}

/// Creates a world with the level collision of `geometry`, without named materials.
pub(crate) fn world_of(geometry: &LevelCformGeometry) -> PhysicsWorld {
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(geometry, &materials).expect("the level")).expect("a world")
}

/// Creates the collision form of a 400 m floor at `y = 0` centred on the origin: two faces facing up, both of material
/// 0.
pub fn floor_geometry() -> LevelCformGeometry {
  geometry_of(&[[
    Vec3::new(-200.0, 0.0, -200.0),
    Vec3::new(-200.0, 0.0, 200.0),
    Vec3::new(200.0, 0.0, 200.0),
    Vec3::new(200.0, 0.0, -200.0),
  ]])
}

/// Creates the collision form of flat four-cornered `sheets`, with corners in order round each, all of material 0.
pub(crate) fn geometry_of(sheets: &[[Vec3; 4]]) -> LevelCformGeometry {
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };

  LevelCformGeometry::new(
    sheets
      .iter()
      .flatten()
      .map(|corner| Vector3d::new(corner.x, corner.y, corner.z))
      .collect(),
    (0..sheets.len() as u32)
      .map(|sheet| sheet * 4)
      .flat_map(|first| [face([first, first + 1, first + 2]), face([first, first + 2, first + 3])])
      .collect(),
  )
  .expect("the sheets")
}

/// Reads `characters` and `profiles` as a tree's `character_desc` and `npc_profile` files, without includes.
pub fn characters(characters: &str, profiles: &str) -> Arc<Characters> {
  let mut read: Characters = Characters::default();
  let mut no_include = |path: &str| -> XrfResult<Vec<u8>> { Err(XrfError::not_found(path)) };
  let findings: Vec<CharacterFinding> = [
    ("character_desc.xml", characters, CharacterFileKind::Characters),
    ("npc_profile.xml", profiles, CharacterFileKind::Profiles),
  ]
  .into_iter()
  .flat_map(|(path, source, kind)| read.read_bytes(path, source.as_bytes(), kind, &mut no_include))
  .collect();

  assert!(findings.is_empty(), "{findings:?}");

  Arc::new(read)
}

/// Returns `game`'s inventory for changes at its current tick, and the registry they write.
pub fn edit_inventory(game: &mut GameState) -> (InventoryMut<'_>, &mut ObjectRegistry) {
  let inventory: InventoryMut<'_> = game
    .static_data
    .get_inventory_mut(&mut game.world.stores.inventory, game.progress.time.get_tick());

  (inventory, &mut game.world.objects)
}

/// Slot of the test game for the item that `create_item` makes for it, which its creatures take in hand.
pub const PRIMARY_SLOT: &str = "primary";

/// Creates the definition of an item that goes to the slot `slot` of the test game when taken.
///
/// # Panics
///
/// Panics when `slot` is no name.
pub fn create_item(r#type: ItemType, slot: &str) -> ItemDefinition {
  ItemDefinition {
    equip_types: vec![DefinitionReference::parse(slot).expect("a name")],
    ..ItemDefinition::new(r#type)
  }
}

/// Creates the slots of the test game's creatures, and one that nothing has. Each but the belt is filled by the one
/// equip type it takes, which has its name.
fn create_slots() -> SlotDefinitions {
  let create = |order: u32, name: &str| {
    let slot: SlotDefinition = SlotDefinition {
      order,
      takes: vec![DefinitionReference::parse(name).expect("a name")],
      fills_from: vec![DefinitionReference::parse(name).expect("a name")],
      is_drawn: false,
      is_kept_on_drop: false,
      is_refilled: false,
      is_quick_access: false,
      worn_share: None,
    };

    (String::from(name), slot)
  };
  let draw = |(name, slot): (String, SlotDefinition)| (name, SlotDefinition { is_drawn: true, ..slot });
  let wear = |(name, slot): (String, SlotDefinition), worn_share: WornShare| {
    (
      name,
      SlotDefinition {
        worn_share: Some(worn_share),
        ..slot
      },
    )
  };
  let (belt_name, belt) = wear(create(50, "belt"), WornShare::Condition);

  SlotDefinitions::new(BTreeMap::from([
    draw(create(10, "sidearm")),
    draw(create(20, PRIMARY_SLOT)),
    create(30, "wrist"),
    wear(create(40, "outfit"), WornShare::Full),
    (
      belt_name,
      SlotDefinition {
        fills_from: Vec::new(),
        ..belt
      },
    ),
  ]))
}

/// Returns `state`'s configs for changes while a test sets its game up.
///
/// # Panics
///
/// Panics when the configs are already shared, as with a save context.
pub fn static_data_mut(state: &mut GameState) -> &mut GameStaticData {
  Arc::get_mut(&mut state.static_data).expect("the test game's configs, shared with nothing yet")
}

/// Places the player of `state` on foot with its feet at `position`, looking along `+z`, with the stores of a new game.
pub fn stand_player(state: &mut GameState, position: Vec3) {
  let eye: Vec3 = position + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );
}

/// Makes `state` read creatures and props through `visuals` and use `pool` for the work beside its loop, as a played
/// game does.
pub fn play_on(state: &mut GameState, visuals: GameLevelVisuals, pool: Arc<ThreadPool>) {
  state.caches.enter_level(visuals);
  state.pool = Some(pool);
}

/// Writes the body of a save of `state`.
///
/// # Errors
///
/// Returns an error when the state cannot be written.
pub(crate) fn save_body(state: &GameState) -> XrfResult<Vec<u8>> {
  state.take_saved().encode(&state.static_data.get_state_keys())
}

/// Loads the save `body` into `state`.
///
/// # Errors
///
/// Returns an error when the save cannot be read or loaded.
///
/// # Panics
///
/// Panics when reading the save gives notes.
pub(crate) fn load_body(state: &mut GameState, body: &[u8]) -> XrfResult<()> {
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(body)?;

  assert!(notes.is_empty(), "{notes:?}");

  state.load_saved(saved)
}
