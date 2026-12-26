//! The simulation's test fixtures: the test games and their builders, the loop over one, and the helpers the
//! simulation's tests share. They name no window, presentation or tools type.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use uuid::Uuid;
use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::{AnimationConfig, CreatureGait, CreatureGaits};
use xrf_game_archive::StateReadNote;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BlastConfigs, BulletMaterials};
use xrf_game_behaviour::{MonsterAttackConfigs, StaggerConfigs};
use xrf_game_body::BodyModelCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_collision::{Obstacles, ShellCache};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{MovementAction, MovementInputKind, MovementInputState, ViewState};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryConfig, InventoryMut};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopObserver, LoopSession, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementConfig, MovementInput, MovementMode, WalkMode, WalkStance};
use xrf_game_navigation::{Crowd, LocomotionConfig, NavigationConfig, NavigationGrid, PatrolCommand, PatrolRouteType};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTeleports};
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_game_sound::{MaterialSoundsConfig, SoundRangeCache};
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_weapons::WeaponHand;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion, LevelCformFace, LevelCformGeometry};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_spawn::{
  ClsId, GraphEdge, GraphHeader, GraphLevel, GraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnGraphsChunk,
  SpawnPatrolsChunk, U32Bytes,
};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::phase::game_channels::GameChannels;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_start::GameStart;
use crate::state::game_caches::GameCaches;
use crate::state::game_command::GameCommand;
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
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_level_visuals::GameLevelVisuals;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;

/// A stalker who hears a weapon ten times as strong as it comes.
const LISTENER_DEFINITIONS: &str = "\
[creature.stalker]
perception = stalker

[creature_perception.stalker]
hearing.factors.weapon = 10
";

/// Counter of commands taken per tick, as a recording writes them, so a test checks that it sent the loop nothing to
/// record.
pub struct CommandCount(pub Arc<AtomicUsize>);

impl LoopObserver<GameState> for CommandCount {
  fn on_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.0.fetch_add(commands.len(), Ordering::Relaxed);
  }

  fn on_step(&mut self, _: &LoopStepper<GameState>) {}

  fn on_restore(&mut self, _: u64, _: &LoopStepper<GameState>) {}
}

/// One tick at the game rate.
pub const STEP: Duration = Duration::from_millis(10);

/// Creates a stepper of the test game at the game rate.
pub fn stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, state())
}

/// Starts a loop stepping `state` in `session` at the game rate from now.
pub fn start_loop(state: GameState, session: LoopSession<GameState>) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, session).expect("the loop starts")
}

/// Creates the input of a key bound to `action` pressed or released.
pub fn press_kind(action: MovementAction, is_pressed: bool) -> MovementInputKind {
  MovementInputKind::Action { action, is_pressed }
}

/// Creates the command telling the player `control`, as its keys and windows send it.
pub fn player_control(control: GameControl) -> GameCommand {
  GameCommand::Control(GameControlCommand {
    creature: player_id().get_raw(),
    control,
  })
}

/// Creates the command for `action` pressed or released, as the player's keys send it.
pub fn press(action: MovementAction, is_pressed: bool) -> GameCommand {
  player_control(GameControl::Input(MovementInput {
    at: Duration::ZERO,
    kind: press_kind(action, is_pressed),
  }))
}

/// Asserts that `actual` stands within a tenth of a millimetre of `expected` on every axis.
pub fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-4), "{actual} is not {expected}");
}

/// Returns the game milliseconds `hours` hours and `minutes` minutes into a day.
pub fn time_of_day_ms(hours: u32, minutes: u32) -> u32 {
  (hours * 60 + minutes) * 60 * 1000
}

/// Creates the loop frame of `tick` at 9:00, factor ten, camera at the origin, ten game milliseconds per elapsed tick.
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
      level_entered: 0,
      graph_level: Some(LEVEL),
      player: ObjectId::of_index(0),
      hand: None,
    },
  }
}

/// Level of the test objects, which the game plays.
pub const LEVEL: u8 = 108;

/// Level the test spawn places the player on, different from the played level, so the start teleport moves the player
/// there.
pub const SPAWN_LEVEL: u8 = 12;

/// Count of stalkers in the field.
pub const STALKERS: u16 = 50;

/// Returns the player object id, after the field of stalkers.
pub fn player_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS))
}

/// Returns whether the registry's index of `level` holds the player.
pub fn holds_player(objects: &ObjectRegistry, level: u8) -> bool {
  objects.get_level_objects(level).any(|id| id == player_id())
}

/// Returns an AK-74 drawn and idle as a frame shows it, its shots not dispersing.
pub fn drawn_rifle() -> GameHandFrame {
  GameHandFrame {
    hand: WeaponHand::new(ObjectId::of_index(7), String::from("wpn_ak74")),
    now: 0,
    dispersion: 0.0,
  }
}

/// Returns the AK-74 of `drawn_rifle` as its model shows it: 27 of 30 rounds loaded, 90 carried, in `fire_mode`.
pub fn loaded_rifle(fire_mode: Option<i8>) -> GameWeaponModel {
  GameWeaponModel {
    rounds: 27,
    magazine_size: 30,
    ammo: Some(String::from("ammo_5.45x39_fmj")),
    carried: 90,
    fire_mode,
  }
}

/// Creates the record of a `stalker` section object named `name` of `class` at `position`, facing `+z` on vertex 0 of
/// both graphs, switched by distance.
pub fn record(name: String, class: ClsId, position: Vec3, spawn_id: u16) -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name,
    class,
    position,
    direction: Vec3::Z,
    game_vertex: Some(0),
    level_vertex: Some(0),
    story_id: None,
    spawn_id,
    switching: ObjectSwitching::ByDistance,
  }
}

/// Creates a new game on a field of objects every 20 m along `+z` on one level, with the player teleported there from
/// the spawn level, flying at the origin looking along them, in an empty physics world.
pub fn state() -> GameState {
  state_in(PhysicsWorld::new().expect("a world"))
}

/// Creates the same new game flying at the origin over `physics`'s level.
pub(crate) fn state_in(physics: PhysicsWorld) -> GameState {
  state_on(physics, MovementCamera::default(), MovementMode::Fly)
}

/// Creates the same new game on foot: the player standing at the origin of a 400 m floor at `y = 0`, looking along the
/// field.
pub fn walking_state() -> GameState {
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);

  state_on(
    floor(),
    MovementCamera::looking_at(Vec3::new(0.0, eye, 0.0), Vec3::new(0.0, eye, 1.0)),
    MovementMode::Walk,
  )
}

fn state_on(physics: PhysicsWorld, camera: MovementCamera, mode: MovementMode) -> GameState {
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  for index in 0..STALKERS {
    objects.create(
      record(
        format!("stalker_{index}"),
        ClsId::AiStlS,
        Vec3::new(0.0, 0.0, f32::from(index) * 20.0),
        index,
      ),
      Some(LEVEL),
    );
  }

  let player: Option<ObjectId> = objects.create(
    record(
      String::from("actor"),
      ClsId::SActor,
      Vec3::new(-500.0, 0.0, -500.0),
      STALKERS,
    ),
    Some(SPAWN_LEVEL),
  );

  assert_eq!(player, Some(player_id()));

  let mut state: GameState = GameState {
    world: GameWorld {
      objects,
      player: player_id(),
      random: RandomStreams::new(7),
      stores: GameStores::of_player(player_id(), camera, mode),
    },
    progress: GameProgress {
      time: GameTime::new(GameClock::default()),
    },
    rules: GameRules::default(),
    static_data: Arc::new(GameStaticData {
      movement: MovementConfig::default(),
      stamina: StaminaConfig::default(),
      metabolism: MetabolismConfig::default(),
      inventory: InventoryConfig::default(),
      items: Arc::default(),
      creature_shapes: Arc::default(),
      configs: None,
      weapons: Arc::default(),
      ballistics: BallisticsConfig::default(),
      bullet_materials: BulletMaterials::default(),
      health: HealthConfigs::default(),
      blasts: BlastConfigs::default(),
      monster_attacks: MonsterAttackConfigs::default(),
      staggers: StaggerConfigs::default(),
      perception: read_definitions(LISTENER_DEFINITIONS).creatures.perceptions,
      attributes: AttributeRegistry::default(),
      effects: EffectDefinitions::default(),
      animation: AnimationConfig::default(),
      graph: Arc::default(),
      patrols: GamePatrols::default(),
      navigation: NavigationConfig::default(),
      alife: AlifeSettings::default(),
      sound_table: Arc::default(),
      material_sounds: MaterialSoundsConfig::default(),
      death_loot: DeathLootConfig::default(),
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
      graph_level: Some(LEVEL),
      navigation_grid: None,
      crowd: Crowd::default(),
      identity: 0,
      ladders: Arc::from([]),
      entered: 0,
    },
    channels: GameChannels::default(),
    hooks: ResolvedHooks::default(),
    script_callbacks: ScriptCallbacks::default(),
    pool: None,
  };

  assert!(state.teleport_player(), "the player's record");

  state
}

/// Resolves every hook a new game resolves at its start.
pub fn resolved_hooks() -> ResolvedHooks {
  GameStart::create_hooks().expect("the game's hooks")
}

/// Creates the test game with every hook a new game resolves at its start.
pub fn hooked_state() -> GameState {
  GameState {
    hooks: resolved_hooks(),
    ..state()
  }
}

/// Patrol the patrol state's stalker walks: a fork by stalker 1, whose two ends each lead back.
pub(crate) const PATROL: &str = "walk";

/// Stalker the patrol state walks, 20 m along the field.
pub fn walker_id() -> ObjectId {
  ObjectId::of_index(1)
}

/// Creates the follow of the patrol state's walker along its patrol, turning back at a dead end.
pub fn follow_patrol() -> PatrolCommand {
  PatrolCommand::Follow {
    object: walker_id().get_raw(),
    patrol: String::from(PATROL),
    route_type: PatrolRouteType::Continue,
  }
}

/// Creates the test game with patrol `walk` on its level by stalker 1, every stalker a living creature walking at 1.1
/// m/s, and stalker 1 online, on the ground of [`navigation_grid`].
pub fn patrol_state() -> GameState {
  let mut state: GameState = state();
  let point = |name: &str, x: f32, z: f32| PatrolPoint {
    name: String::from(name),
    position: Vector3d::new(x, 0.0, z),
    flags: 0,
    // None, so a point is looked up by where it is, whatever the grid.
    level_vertex_id: u32::MAX,
    game_vertex_id: 0,
  };
  let patrols: GamePatrols = GamePatrols::of_spawn(&SpawnPatrolsChunk {
    patrols: vec![Patrol {
      name: String::from(PATROL),
      points: vec![
        point("wp00", 2.0, 20.0),
        point("wp01", 2.0, 26.0),
        point("wp02", -3.0, 24.0),
      ],
      links: vec![
        PatrolLink {
          index: 0,
          links: vec![(1, 1.0), (2, 1.0)],
        },
        PatrolLink {
          index: 1,
          links: vec![(0, 1.0)],
        },
        PatrolLink {
          index: 2,
          links: vec![(0, 1.0)],
        },
      ],
    }],
  });
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: Arc<LocomotionConfig> = Arc::new(LocomotionConfig::read(
    &ConfigFile::parse(
      "system.ltx",
      "[stalker]\nmovement_speeds = speeds\n[speeds]\nfree_stand_walk_forward = 1.1\nfree_stand_run_forward = 3.0\n",
    )
    .expect("the test system.ltx reads"),
    &mut issues,
  ));
  let objects: &mut ObjectRegistry = &mut state.world.objects;

  for index in 0..u32::from(STALKERS) {
    objects.set_creature(ObjectId::of_index(index), ObjectCreature { health: 1.0 });
  }

  objects.bring_online(walker_id(), 0);
  state.level.navigation_grid = Some(navigation_grid(0));

  let configs: &mut GameStaticData = static_data_mut(&mut state);

  configs.graph = Arc::new(graph());
  configs.patrols = patrols;
  configs.navigation = NavigationConfig { locomotion: config };
  configs.animation = AnimationConfig {
    gaits: Arc::new(CreatureGaits::new(BTreeMap::from([(
      String::from("stalker"),
      CreatureGait {
        walk_speed: 1.1,
        run_speed: 3.0,
      },
    )]))),
    deaths: Arc::default(),
  };

  state
}

/// Rows of [`navigation_grid`] along z, which its nodes count first: a column's nodes follow each other.
pub(crate) const GRID_ROWS: u32 = 51;

/// Creates a navigation grid of one-metre cells under the patrol state's patrol and squad, x from -5 to 5 and z from 15
/// to 65, flat at `height` in thousandths of a metre, each node linked across its four sides.
pub fn navigation_grid(height: u16) -> NavigationGrid {
  navigation_grid_over(|_, _| Some(height))
}

/// Creates [`navigation_grid`] with each node flat at the height `find_height` gives by column and row, in thousandths
/// of a metre, and none where it gives none.
pub(crate) fn navigation_grid_over(find_height: impl Fn(u32, u32) -> Option<u16>) -> NavigationGrid {
  const NO_LINK: u32 = (1 << 23) - 1;
  let (columns, rows): (u32, u32) = (11, GRID_ROWS);
  let cells: Vec<(u32, u32)> = (0..columns)
    .flat_map(|column| (0..rows).map(move |row| (column, row)))
    .filter(|(column, row)| find_height(*column, *row).is_some())
    .collect();
  let index = |column: u32, row: u32| {
    cells
      .binary_search(&(column, row))
      .map_or(NO_LINK, |index| index as u32)
  };
  let nodes: Vec<LevelAiNode> = cells
    .iter()
    .map(|(column, row)| (*column, *row))
    .map(|(column, row)| LevelAiNode {
      links: [
        column.checked_sub(1).map_or(NO_LINK, |left| index(left, row)),
        index(column, row + 1),
        index(column + 1, row),
        row.checked_sub(1).map_or(NO_LINK, |back| index(column, back)),
      ],
      high_cover: [0; 4],
      low_cover: [0; 4],
      plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
      packed_xz: column * rows + row,
      packed_y: find_height(column, row).unwrap_or_default(),
      light: 0,
    })
    .collect();
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: nodes.len() as u32,
    size: 1.0,
    size_y: 65.535,
    bounds: Aabb {
      min: Vector3d::new(-5.0, 0.0, 15.0),
      max: Vector3d::new(5.0, 65.535, 65.0),
    },
    guid: Uuid::nil(),
  };
  let packed: LevelAiNodes = LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes).expect("the test nodes pack");

  NavigationGrid::new(header, packed).expect("the test grid reads")
}

/// Squad of the squad state, created after the player.
pub(crate) fn squad_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS) + 1)
}

/// Members of the squad state's squad in order: the walker, its commander, then stalkers 2 and 3.
pub(crate) fn squad_members() -> [ObjectId; 3] {
  [walker_id(), ObjectId::of_index(2), ObjectId::of_index(3)]
}

/// Creates the patrol state with the walker leading an online squad of [`squad_members`].
pub fn squad_state() -> GameState {
  let mut state: GameState = patrol_state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let squad: Option<ObjectId> = objects.create(
    ObjectRecord {
      section: String::from("squad"),
      switching: ObjectSwitching::Group,
      ..record(
        String::from("squad"),
        ClsId::OnOffS,
        Vec3::new(0.0, 0.0, 20.0),
        STALKERS + 1,
      )
    },
    Some(LEVEL),
  );

  assert_eq!(squad, Some(squad_id()));
  assert!(objects.form_group(squad_id(), None));

  for member in squad_members() {
    assert!(objects.join_group(squad_id(), member));
  }

  objects.bring_online(squad_id(), 0);

  state
}

/// Where the test graph arrives on the next level, [`NEXT_LEVEL`], in that level's space.
pub(crate) const ARRIVAL: Vec3 = Vec3::new(30.0, 4.0, -7.0);

/// Graph level joined to the test level by the test graph's one edge.
pub const NEXT_LEVEL: u8 = LEVEL + 1;

/// AI map node of the test graph's arrival vertex.
pub(crate) const ARRIVAL_NODE: u32 = 7;

/// Creates the test game over the test graph, from whose vertex on the test level an edge leads to [`ARRIVAL`] on
/// [`NEXT_LEVEL`].
pub fn travel_state() -> GameState {
  let mut state: GameState = state();

  give_travel_graph(&mut state);

  state
}

/// Gives `state` the test graph, the player's record stood on it anew.
pub fn give_travel_graph(state: &mut GameState) {
  static_data_mut(state).graph = Arc::new(graph());
  assert!(state.teleport_player(), "the player's record");
}

/// Creates the next level's state, entered as the level is built beside the loop.
pub fn next_level(graph_level: Option<u8>, navigation_grid: Option<NavigationGrid>) -> GameLevelEntry {
  GameLevelEntry {
    visuals: fixture_visuals(),
    level: GameLevelState {
      name: String::from("hilltop"),
      physics: PhysicsWorld::new().expect("a world"),
      obstacles: Obstacles::default(),
      graph_level,
      navigation_grid,
      crowd: Crowd::default(),
      identity: 0,
      ladders: Arc::from([]),
      entered: 0,
    },
  }
}

/// Returns visuals read through the fixtures' skeletons and shells, as the fixture state's caches read them.
pub fn fixture_visuals() -> GameLevelVisuals {
  GameLevelVisuals {
    skeletons: Arc::new(FixtureSkeletons::of_fixture()),
    shells: Arc::new(FixtureShells::of_fixture()),
  }
}

/// Creates the test graph with its levels named as the travel tests name them.
fn graph() -> GameGraph {
  graph_named("shore", "hilltop")
}

/// Creates a game graph of a vertex at the origin of the test level, named `level`, and one at [`ARRIVAL`] on
/// [`NEXT_LEVEL`], named `next_level`, joined by a kilometre-long edge.
pub(crate) fn graph_named(level: &str, next_level: &str) -> GameGraph {
  let vertex = |level_id: u8, level_point: Vec3, game_x: f32, level_vertex_id: u32| GraphVertex {
    level_point: Vector3d::new(level_point.x, level_point.y, level_point.z),
    game_point: Vector3d::new(game_x, 0.0, 0.0),
    level_id,
    level_vertex_id,
    vertex_type: U32Bytes(0, 0, 0, 0),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: 1,
    level_points_count: 0,
  };
  let graph_level = |id: u8, name: &str| GraphLevel {
    name: String::from(name),
    offset: Vector3d::new(0.0, 0.0, 0.0),
    id,
    section: format!("level_{name}"),
    guid: Uuid::nil(),
  };
  let mut graphs: SpawnGraphsChunk = SpawnGraphsChunk {
    header: GraphHeader {
      version: 10,
      vertices_count: 0,
      edges_count: 0,
      points_count: 0,
      guid: Uuid::nil(),
      levels_count: 0,
    },
    levels: vec![graph_level(LEVEL, level), graph_level(NEXT_LEVEL, next_level)],
    vertices: vec![
      vertex(LEVEL, Vec3::ZERO, 0.0, 0),
      vertex(NEXT_LEVEL, ARRIVAL, 1000.0, ARRIVAL_NODE),
    ],
    edges: vec![
      GraphEdge {
        game_vertex_id: 1,
        distance: 1000.0,
      },
      GraphEdge {
        game_vertex_id: 0,
        distance: 1000.0,
      },
    ],
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  graphs.derive_layout().expect("the test graph lays out");

  GameGraph::of_spawn(&graphs).expect("the test graph reads")
}

/// Creates a world with the floor of [`floor_geometry`], its faces of no material a library names.
fn floor() -> PhysicsWorld {
  world_of(&floor_geometry())
}

/// Creates a world with the level collision of `geometry`, its faces of no material a library names.
pub(crate) fn world_of(geometry: &LevelCformGeometry) -> PhysicsWorld {
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(geometry, &materials).expect("the level")).expect("a world")
}

/// Creates the collision form of a 400 m floor at `y = 0` centred on the origin, its two faces facing up, both of
/// material 0.
pub fn floor_geometry() -> LevelCformGeometry {
  geometry_of(&[[
    Vec3::new(-200.0, 0.0, -200.0),
    Vec3::new(-200.0, 0.0, 200.0),
    Vec3::new(200.0, 0.0, 200.0),
    Vec3::new(200.0, 0.0, -200.0),
  ]])
}

/// Creates the collision form of flat four-cornered `sheets`, their corners in turn, every face of material 0.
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

/// Reads `characters` and `profiles` as a tree's `character_desc` and `npc_profile` files, including nothing.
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

/// Lends `game`'s inventory for a change at its current tick, beside the registry the change writes.
pub(crate) fn edit_inventory(game: &mut GameState) -> (InventoryMut<'_>, &mut ObjectRegistry) {
  let inventory: InventoryMut<'_> = InventoryMut {
    config: &game.static_data.inventory,
    items: &game.static_data.items,
    stores: &mut game.world.stores.inventory,
    tick: game.progress.time.get_tick(),
  };

  (inventory, &mut game.world.objects)
}

/// Lends `state`'s configs to change, as a test sets its game up before anything shares them.
///
/// # Panics
///
/// Panics when the configs are shared already, as with a save context made from them.
pub fn static_data_mut(state: &mut GameState) -> &mut GameStaticData {
  Arc::get_mut(&mut state.static_data).expect("the test game's configs, shared with nothing yet")
}

/// Stands the player of `state` on foot with its feet at `position`, looking along `+z`, every store as a new game's.
pub fn stand_player(state: &mut GameState, position: Vec3) {
  let eye: Vec3 = position + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );
}

/// Has `state` read its creatures and props through `visuals` and step what the game steps beside its loop on `pool`,
/// as a played game does.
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

/// Puts the save `body` in place of `state`.
///
/// # Errors
///
/// Returns an error when the save does not read or load.
///
/// # Panics
///
/// Panics when the save does not read back whole.
pub(crate) fn load_body(state: &mut GameState, body: &[u8]) -> XrfResult<()> {
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(body)?;

  assert!(notes.is_empty(), "{notes:?}");

  state.load_saved(saved)
}
