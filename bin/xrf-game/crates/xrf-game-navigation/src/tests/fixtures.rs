use std::sync::Arc;
use std::time::Duration;

use uuid::Uuid;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching,
};
use xrf_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_spawn::{
  ClsId, GraphHeader, GraphLevel, GraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnGraphsChunk, SpawnPatrolsChunk,
  U32Bytes,
};

use crate::config::navigation_config::NavigationConfig;
use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slots::FormationSlots;
use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::navigation::move_goal::MoveGoal;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::navigation::navigation_raycast::NavigationRaycast;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_command_context::PatrolCommandContext;
use crate::patrol::patrol_context::PatrolContext;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::patrol::patrol_routes::PatrolRoutes;
use crate::state::navigation_stores::NavigationStores;
use crate::steering::steering::Steering;
use crate::steering::steering_context::SteeringContext;
use crate::steering::steering_output::SteeringOutput;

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
    plane,
    ..grid_node(column * 2 + row, height, links)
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

  create_grid(&nodes, Vec3::ZERO, 4, 2)
}

/// Creates a grid of one-metre cells from the origin, three along x by three along z, each flat at its height by
/// column then row, in thousandths of a metre, and linked across its four sides. Node `column * 3 + row` is its cell's.
pub(crate) fn square_grid(heights: [[u16; 3]; 3]) -> NavigationGrid {
  create_field(Vec3::ZERO, 3, 3, |column, row| heights[column as usize][row as usize])
}

/// Creates a flat grid at the ground of every test patrol and squad: from 5 m before the origin to 35 m past it along x
/// and 15 m along z.
pub(crate) fn ground_grid() -> NavigationGrid {
  create_field(Vec3::new(-5.0, 0.0, -5.0), 41, 21, |_, _| 0)
}

/// Creates a grid of one-metre cells from `origin`, `columns` along x by `rows` along z, each flat at its `height` by
/// column and row, in thousandths of a metre, and linked across its four sides.
fn create_field(origin: Vec3, columns: u8, rows: u8, height: impl Fn(u32, u32) -> u16) -> NavigationGrid {
  let (width, depth): (u32, u32) = (u32::from(columns), u32::from(rows));
  let nodes: Vec<LevelAiNode> = (0..width * depth)
    .map(|index: u32| {
      let (column, row): (u32, u32) = (index / depth, index % depth);
      let links: [u32; 4] = [
        if column > 0 { index - depth } else { NO_LINK },
        if row + 1 < depth { index + 1 } else { NO_LINK },
        if column + 1 < width { index + depth } else { NO_LINK },
        if row > 0 { index - 1 } else { NO_LINK },
      ];

      grid_node(index, height(column, row), links)
    })
    .collect();

  create_grid(&nodes, origin, columns, rows)
}

/// Creates a flat node at `height` in packed cell `cell`.
fn grid_node(cell: u32, height: u16, links: [u32; 4]) -> LevelAiNode {
  LevelAiNode {
    links,
    high_cover: [0; 4],
    low_cover: [0; 4],
    plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
    packed_xz: cell,
    packed_y: height,
    light: 0,
  }
}

/// Creates the grid of `nodes` over `columns` by `rows` one-metre cells from `origin`, heights to 65.535 m over it.
fn create_grid(nodes: &[LevelAiNode], origin: Vec3, columns: u8, rows: u8) -> NavigationGrid {
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: nodes.len() as u32,
    size: 1.0,
    size_y: 65.535,
    bounds: Aabb {
      min: Vector3d::new(origin.x, origin.y, origin.z),
      max: Vector3d::new(
        origin.x + f32::from(columns - 1),
        origin.y + 65.535,
        origin.z + f32::from(rows - 1),
      ),
    },
    guid: Uuid::nil(),
  };
  let packed: LevelAiNodes = LevelAiNodes::from_nodes(LevelAiVersion::CsCop, nodes).expect("the test nodes pack");

  NavigationGrid::new(header, packed).expect("the test grid reads")
}

/// Creates the navigation configs over the test settings.
pub(crate) fn config() -> NavigationConfig {
  let (locomotion, _): (LocomotionConfig, ConfigIssues) = read_config();

  NavigationConfig {
    locomotion: Arc::new(locomotion),
  }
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

/// The goal sources and steering over a registry, stepped as the game state steps them: patrol, formation, then every
/// creature's steering before any moves, and at last a body that does exactly what steering asked.
pub(crate) struct World {
  pub(crate) objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  pub(crate) time: LoopTime,
  pub(crate) config: NavigationConfig,
  pub(crate) patrols: GamePatrols,
  pub(crate) graph: GameGraph,
  pub(crate) grid: NavigationGrid,
  pub(crate) stores: NavigationStores,
}

impl World {
  /// Seed of the test game.
  pub(crate) const SEED: u64 = 7;

  /// Creates the world over the test data and its flat ground with a player at the origin of [`LEVEL`], ten
  /// milliseconds a tick.
  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = create(&mut objects, "actor", ClsId::SActor, Vec3::ZERO, LEVEL);

    Self {
      objects,
      player,
      time: LoopTime::new(Duration::from_millis(10)),
      config: config(),
      patrols: patrols(),
      graph: graph(),
      grid: ground_grid(),
      stores: NavigationStores::default(),
    }
  }

  /// Applies `command` as the game state routes it.
  pub(crate) fn apply(&mut self, command: PatrolCommand) -> Result<(), PatrolError> {
    let result: Result<(), PatrolError> = PatrolRoutes::apply(
      command,
      PatrolCommandContext {
        config: &self.config,
        patrols: &self.patrols,
        graph: &self.graph,
        stores: &mut self.stores,
        objects: &self.objects,
        player: self.player,
        tick: self.time.tick,
      },
    );

    self.apply_deferred();

    result
  }

  /// Applies a follow of `object` along `patrol` under `route_type`.
  pub(crate) fn follow(
    &mut self,
    object: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
  ) -> Result<(), PatrolError> {
    self.apply(PatrolCommand::Follow {
      object: object.get_raw(),
      patrol: String::from(patrol),
      route_type,
    })
  }

  /// Steps the sources, steering and bodies one tick.
  pub(crate) fn step(&mut self) {
    self.step_patrols();
    self.step_formation();

    let creatures: Vec<ObjectId> = self
      .objects
      .get_creatures()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| *id != self.player)
      .collect();
    let steered: Vec<(ObjectId, SteeringOutput)> = creatures
      .into_iter()
      .filter_map(|id| {
        let request: Option<MoveRequest> = self.find_goal(id).map(MoveRequest::Go);

        Some((id, self.steer(id, request, None)?))
      })
      .collect();

    for (id, output) in steered {
      self.walk(id, output);
    }

    self.apply_deferred();
    self.time.tick += 1;
  }

  /// Steps the patrol routes alone.
  pub(crate) fn step_patrols(&mut self) {
    PatrolRoutes::step(
      &self.time,
      PatrolContext {
        patrols: &self.patrols,
        stores: &mut self.stores,
        seed: Self::SEED,
      },
    );
  }

  /// Steers `id` alone as `request` and `focus` ask, moving nothing.
  pub(crate) fn steer(
    &mut self,
    id: ObjectId,
    request: Option<MoveRequest>,
    focus: Option<Vec3>,
  ) -> Option<SteeringOutput> {
    Steering::steer(
      &self.time,
      SteeringContext {
        id,
        request,
        focus,
        config: &self.config,
        paths: &mut self.stores.paths,
        objects: &self.objects,
        navigation_grid: Some(&self.grid),
      },
    )
  }

  /// Moves `id` for a tick as `output` asks, as a body walking on the AI map does.
  pub(crate) fn walk(&mut self, id: ObjectId, SteeringOutput { velocity, heading }: SteeringOutput) {
    let place: ObjectPlace = self.objects.get_place(id).expect("a place");
    let to: Vec3 = place.position + velocity * self.time.step.as_secs_f32();
    let location: Option<NavigationLocation> = self
      .grid
      .raycast(place.position, place.level_vertex, to)
      .map(|walk: NavigationRaycast| walk.location);

    self.objects.move_to(
      id,
      ObjectPlace {
        position: location.map_or(place.position, |location| location.position),
        level_vertex: location.map_or(place.level_vertex, |location| Some(location.level_vertex)),
        direction: heading.turn_angles(place.direction),
        ..place
      },
    );
  }

  /// Returns where `id`'s sources send it, its formation slot before its patrol; `None` without either.
  pub(crate) fn find_goal(&self, id: ObjectId) -> Option<MoveGoal> {
    let slot: Option<MoveGoal> = self.stores.slots.get(id).and_then(|slot| slot.goal);

    slot.or_else(|| self.stores.routes.get(id).map(|route| route.goal))
  }

  /// Steps the formation slots alone, then hands on what the registry did.
  pub(crate) fn step_formation(&mut self) {
    FormationSlots::step(
      &self.time,
      FormationContext {
        config: &self.config,
        stores: &mut self.stores,
        objects: &self.objects,
      },
    );
    self.apply_deferred();
  }

  /// Hands what the registry did to the stores.
  pub(crate) fn apply_deferred(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    self.stores.forget(&lifecycle);
  }

  /// Returns where `id` stands.
  pub(crate) fn get_position(&self, id: ObjectId) -> Vec3 {
    self.objects.get_records().get(id).expect("a record").position
  }
}
