use std::sync::Arc;
use std::time::Duration;

use uuid::Uuid;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_spawn::{
  ClsId, GraphHeader, GraphLevel, GraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnGraphsChunk, SpawnPatrolsChunk,
  U32Bytes,
};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slots::FormationSlots;
use crate::locomotion::locomotion::Locomotion;
use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::locomotion::locomotion_context::LocomotionContext;
use crate::navigation::navigation::Navigation;
use crate::navigation::navigation_context::NavigationContext;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_command_context::PatrolCommandContext;
use crate::patrol::patrol_context::PatrolContext;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::patrol::patrol_routes::PatrolRoutes;

/// Level the test creatures and patrols stand on.
pub(crate) const LEVEL: u8 = 108;

/// Level of the patrol `far`.
pub(crate) const OTHER_LEVEL: u8 = 118;

/// Level graph node of every test patrol point.
pub(crate) const POINT_VERTEX: u32 = 40;

/// Test `system.ltx`: a stalker walking by its speeds section, a dog by its velocities, a stalker naming a speeds
/// section that does not exist and a monster whose velocity is no list of numbers.
pub(crate) const SYSTEM_LTX: &str = "\
[stalker]
movement_speeds = stalker_speeds

[stalker_speeds]
free_stand_walk_forward = 1.1
free_stand_run_forward = 3.0

[dog]
Velocity_WalkFwdNormal = 1.45, 2.5, 2.5, 0.5, 1.0
Velocity_RunFwdNormal = 6.5, 4.0, 4.0, 0.5, 1.0

[ghost]
movement_speeds = missing_speeds

[snork]
Velocity_WalkFwdNormal = fast

[wpn_knife]
visual = knife
";

/// Reads the settings of [`SYSTEM_LTX`], with the issues found.
pub(crate) fn read_config() -> (LocomotionConfig, ConfigIssues) {
  let file: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM_LTX).expect("the test system.ltx reads");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: LocomotionConfig = LocomotionConfig::read(&file, &mut issues);

  (config, issues)
}

/// Creates a graph of one vertex on [`LEVEL`] and one on [`OTHER_LEVEL`].
pub(crate) fn graph() -> GameGraph {
  let vertex = |level: u8| GraphVertex {
    level_point: Vector3d::new(0.0, 0.0, 0.0),
    game_point: Vector3d::new(0.0, 0.0, 0.0),
    level_id: level,
    level_vertex_id: POINT_VERTEX,
    vertex_type: U32Bytes(0, 0, 0, 0),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: 0,
    level_points_count: 0,
  };
  let level = |id: u8, name: &str| GraphLevel {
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
    levels: vec![level(LEVEL, "near"), level(OTHER_LEVEL, "far")],
    vertices: vec![vertex(LEVEL), vertex(OTHER_LEVEL)],
    edges: Vec::new(),
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  graphs.derive_layout().expect("the test graph lays out");

  GameGraph::of_spawn(&graphs).expect("the test graph reads")
}

/// Creates patrol `name` of points at `positions` on game vertex `game_vertex`, linked from each point by `links`'s
/// `(from, to)` pairs, each weighing 1.
fn patrol(name: &str, positions: &[Vec3], game_vertex: u16, links: &[(u32, u32)]) -> Patrol {
  Patrol {
    name: String::from(name),
    points: positions
      .iter()
      .enumerate()
      .map(|(index, position)| PatrolPoint {
        name: format!("wp{index:02}"),
        position: Vector3d::new(position.x, position.y, position.z),
        flags: 0,
        level_vertex_id: POINT_VERTEX,
        game_vertex_id: game_vertex,
      })
      .collect(),
    links: links
      .iter()
      .map(|(from, to)| PatrolLink {
        index: *from,
        links: vec![(*to, 1.0)],
      })
      .collect(),
  }
}

/// Creates the test patrols on [`LEVEL`] unless said: `loop`, a 10 m square walked round; `fork`, a point linked to two
/// others that each lead back; `line`, three points 10 m apart linked both ways; `lone`, one point with no links;
/// `empty`, no points; `far`, one point on [`OTHER_LEVEL`].
pub(crate) fn patrols() -> GamePatrols {
  let origin: Vec3 = Vec3::ZERO;

  GamePatrols::of_spawn(&SpawnPatrolsChunk {
    patrols: vec![
      patrol(
        "loop",
        &[
          origin,
          Vec3::new(10.0, 0.0, 0.0),
          Vec3::new(10.0, 2.0, 10.0),
          Vec3::new(0.0, 0.0, 10.0),
        ],
        0,
        &[(0, 1), (1, 2), (2, 3), (3, 0)],
      ),
      patrol(
        "fork",
        &[origin, Vec3::new(10.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 10.0)],
        0,
        &[(0, 1), (0, 2), (1, 0), (2, 0)],
      ),
      patrol(
        "line",
        &[origin, Vec3::new(10.0, 0.0, 0.0), Vec3::new(20.0, 0.0, 0.0)],
        0,
        &[(0, 1), (1, 0), (1, 2), (2, 1)],
      ),
      patrol("lone", &[Vec3::new(5.0, 0.0, 0.0)], 0, &[]),
      patrol("empty", &[], 0, &[]),
      patrol("far", &[origin], 1, &[]),
    ],
  })
}

/// No neighbour across a test grid node's edge: past its nodes.
const NO_LINK: u32 = (1 << 23) - 1;

/// Creates the test navigation grid of one-metre cells from the origin, four columns along x by two rows along z,
/// heights in thousandths of a metre:
///
/// - node 0, cell (0, 0): flat at 0;
/// - nodes 1 and 2, cell (0, 1): two floors, flat at 0 and at 3;
/// - node 3, cell (1, 0): rising half a metre a metre along x, 0.5 at its centre;
/// - node 4, cell (2, 0): flat at 1.
///
/// Cell (3, 0) and the rest of row 1 hold none. Nodes 0, 3 and 4 link along x, and node 0 to the lower floor along z.
pub(crate) fn navigation_grid() -> NavigationGrid {
  let flat: u16 = Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal();
  let node = |column: u32, row: u32, height: u16, plane: u16, links: [u32; 4]| LevelAiNode {
    links,
    high_cover: [0; 4],
    low_cover: [0; 4],
    plane,
    packed_xz: column * 2 + row,
    packed_y: height,
    light: 0,
  };
  let nodes: [LevelAiNode; 5] = [
    node(0, 0, 0, flat, [NO_LINK, 1, 3, NO_LINK]),
    node(0, 1, 0, flat, [NO_LINK, NO_LINK, NO_LINK, 0]),
    node(0, 1, 3_000, flat, [NO_LINK; 4]),
    node(
      1,
      0,
      500,
      Vector3d::new(-0.5, 1.0, 0.0).to_compressed_normal(),
      [0, NO_LINK, 4, NO_LINK],
    ),
    node(2, 0, 1_000, flat, [3, NO_LINK, NO_LINK, NO_LINK]),
  ];
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: nodes.len() as u32,
    size: 1.0,
    size_y: 65.535,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(3.0, 65.535, 1.0),
    },
    guid: Uuid::nil(),
  };
  let packed: LevelAiNodes = LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes).expect("the test nodes pack");

  NavigationGrid::new(header, packed).expect("the test grid reads")
}

/// Creates the patrol followers over the test patrols, graph and settings.
pub(crate) fn patrol_routes() -> PatrolRoutes {
  let (config, _): (LocomotionConfig, ConfigIssues) = read_config();

  PatrolRoutes::new(Arc::new(patrols()), Arc::new(graph()), Arc::new(config))
}

/// Creates the formation slots over the test settings.
pub(crate) fn formation_slots() -> FormationSlots {
  let (config, _): (LocomotionConfig, ConfigIssues) = read_config();

  FormationSlots::new(Arc::new(config))
}

/// Creates the locomotion over the test settings.
pub(crate) fn locomotion() -> Locomotion {
  let (config, _): (LocomotionConfig, ConfigIssues) = read_config();

  Locomotion::new(Arc::new(config))
}

/// Creates an online living creature of `section` and `class` at `position` on `level` in `objects`.
pub(crate) fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId, position: Vec3, level: u8) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class,
        position,
        direction: Vec3::ZERO,
        game_vertex: Some(0),
        level_vertex: Some(0),
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::ByDistance,
      },
      Some(level),
    )
    .expect("an id");

  objects.set_creature(id, ObjectCreature { health: 1.0 });
  objects.bring_online(id, 0);

  id
}

/// Creates an online squad on [`LEVEL`] at the origin of `members` in order, the first its commander.
pub(crate) fn create_squad(objects: &mut ObjectRegistry, members: &[ObjectId]) -> ObjectId {
  let squad: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from("squad"),
        name: String::from("squad"),
        class: ClsId::OnOffS,
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: Some(0),
        level_vertex: Some(0),
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::Group,
      },
      Some(LEVEL),
    )
    .expect("an id");

  assert!(objects.form_group(squad, None));

  for member in members {
    assert!(objects.join_group(squad, *member));
  }

  objects.bring_online(squad, 0);

  squad
}

/// The goal, navigation and locomotion layers over a registry, stepped as the game state steps them: patrol,
/// formation, navigation, then locomotion, each followed by the hand-off of what the registry did.
pub(crate) struct World {
  pub(crate) objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  pub(crate) time: LoopTime,
  pub(crate) patrol_routes: PatrolRoutes,
  pub(crate) formation_slots: FormationSlots,
  pub(crate) navigation: Navigation,
  pub(crate) locomotion: Locomotion,
}

impl World {
  /// Seed of the test game.
  pub(crate) const SEED: u64 = 7;

  /// Creates the layers over the test data with a player at the origin of [`LEVEL`], ten milliseconds a tick.
  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = create(&mut objects, "actor", ClsId::SActor, Vec3::ZERO, LEVEL);

    Self {
      objects,
      player,
      time: LoopTime::new(Duration::from_millis(10)),
      patrol_routes: patrol_routes(),
      formation_slots: formation_slots(),
      navigation: Navigation::default(),
      locomotion: locomotion(),
    }
  }

  /// Applies `command` as the game state routes it.
  pub(crate) fn apply(&mut self, command: PatrolCommand) -> LoopOutcome<PatrolError> {
    let outcome: LoopOutcome<PatrolError> = self.patrol_routes.apply(
      command,
      PatrolCommandContext {
        objects: &self.objects,
        player: self.player,
        navigation: &mut self.navigation,
        formation: &mut self.formation_slots,
      },
    );

    self.apply_deferred();

    outcome
  }

  /// Applies a follow of `object` along `patrol` under `route_type`.
  pub(crate) fn follow(
    &mut self,
    object: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
  ) -> LoopOutcome<PatrolError> {
    self.apply(PatrolCommand::Follow {
      object: object.get_raw(),
      patrol: String::from(patrol),
      route_type,
    })
  }

  /// Steps the layers one tick.
  pub(crate) fn step(&mut self) {
    self
      .patrol_routes
      .step(
        &self.time,
        PatrolContext {
          seed: Self::SEED,
          navigation: &mut self.navigation,
        },
      )
      .expect("the patrol steps");
    self.apply_deferred();
    self.step_formation();
    self
      .navigation
      .step(
        &self.time,
        NavigationContext {
          objects: &self.objects,
          locomotion: &mut self.locomotion,
        },
      )
      .expect("navigation steps");
    self.apply_deferred();
    self
      .locomotion
      .step(
        &self.time,
        LocomotionContext {
          objects: &mut self.objects,
          navigation_grid: None,
        },
      )
      .expect("locomotion steps");
    self.apply_deferred();
    self.time.tick += 1;
  }

  /// Steps the formation slots alone, then hands on what the registry did.
  pub(crate) fn step_formation(&mut self) {
    self
      .formation_slots
      .step(
        &self.time,
        FormationContext {
          objects: &self.objects,
          navigation: &mut self.navigation,
        },
      )
      .expect("the formation steps");
    self.apply_deferred();
  }

  /// Hands what the registry did to every layer.
  pub(crate) fn apply_deferred(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    self.patrol_routes.apply_deferred(&lifecycle);
    self.formation_slots.apply_deferred(&lifecycle);
    self.navigation.apply_deferred(&lifecycle);
    self.locomotion.apply_deferred(&lifecycle);
  }

  /// Returns where `id` stands.
  pub(crate) fn get_position(&self, id: ObjectId) -> Vec3 {
    self.objects.get_records().get(id).expect("a record").position
  }
}
