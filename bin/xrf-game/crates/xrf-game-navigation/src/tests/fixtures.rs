use std::f32::consts::PI;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use xray_spawn::ClsId;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_graph::{
  GamePatrolBuilder, GamePatrolLink, GamePatrolPoint, GamePatrols, GraphVertex, GraphVertexId, LevelId, WorldGraph,
  WorldGraphBuilder,
};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching,
};
use xrf_math::glam::{Vec3, Vec3Swizzles};
use xrf_navigation_mesh::NavigationMesh;
use xrf_navigation_mesh::fixtures::FloorPlan;

use crate::config::navigation_config::NavigationConfig;
use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_context::CrowdContext;
use crate::crowd::crowd_member::CrowdMember;
use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slots::FormationSlots;
use crate::give_way::give_way_context::GiveWayContext;
use crate::give_way::give_way_planner::GiveWayPlanner;
use crate::give_way::give_way_stats::GiveWayStats;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_request::MoveRequest;
use crate::goal::move_source::MoveSource;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_command_context::PatrolCommandContext;
use crate::patrol::patrol_context::PatrolContext;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::patrol::patrol_routes::PatrolRoutes;
use crate::planning::path_context::PathContext;
use crate::planning::path_planner::PathPlanner;
use crate::planning::path_planner_stats::PathPlannerStats;
use crate::planning::path_request::PathRequest;
use crate::state::navigation_stores::NavigationStores;
use crate::steering::steering::Steering;
use crate::steering::steering_context::SteeringContext;
use crate::steering::steering_output::SteeringOutput;

/// Level the test creatures and patrols stand on.
pub(crate) static LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(0, "near"));

/// Level of the patrol `far`.
pub(crate) static OTHER_LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(1, "far"));

/// Creates a graph of one vertex on [`LEVEL`] and one on [`OTHER_LEVEL`].
pub(crate) fn graph() -> WorldGraph {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for name in ["near", "far"] {
    let level: LevelId = builder.add_level(name, &format!("level_{name}"));

    builder.add_vertex(GraphVertex {
      level,
      level_point: Vec3::ZERO,
      game_point: Vec3::ZERO,
      kind: [0; 4],
    });
  }

  builder.build().expect("the test graph builds")
}

/// Adds patrol `name` of points at `positions` on graph vertex `game_vertex`, linked by the `(from, to)` pairs of
/// `links`, each weighing 1.
fn add_patrol(patrols: &mut GamePatrols, name: &str, positions: &[Vec3], game_vertex: u32, links: &[(u32, u32)]) {
  let mut patrol: GamePatrolBuilder = GamePatrolBuilder::default();

  for (index, position) in positions.iter().enumerate() {
    patrol.add_point(GamePatrolPoint {
      name: format!("wp{index:02}"),
      position: *position,
      game_vertex: Some(GraphVertexId::of_index(game_vertex)),
    });
  }

  for (from, to) in links {
    patrol.add_link(*from, GamePatrolLink { to: *to, weight: 1.0 });
  }

  patrols.add(String::from(name), patrol).expect("the test patrol builds");
}

/// Creates the test patrols, on [`LEVEL`] unless noted:
///
/// - `loop`: a 10 m square walked round;
/// - `fork`: a point linked to two others that each lead back;
/// - `line`: three points 10 m apart linked both ways;
/// - `lone`: one point without links;
/// - `empty`: no points;
/// - `far`: one point on [`OTHER_LEVEL`].
pub(crate) fn patrols() -> GamePatrols {
  let origin: Vec3 = Vec3::ZERO;
  let mut patrols: GamePatrols = GamePatrols::default();

  add_patrol(
    &mut patrols,
    "loop",
    &[
      origin,
      Vec3::new(10.0, 0.0, 0.0),
      Vec3::new(10.0, 2.0, 10.0),
      Vec3::new(0.0, 0.0, 10.0),
    ],
    0,
    &[(0, 1), (1, 2), (2, 3), (3, 0)],
  );
  add_patrol(
    &mut patrols,
    "fork",
    &[origin, Vec3::new(10.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 10.0)],
    0,
    &[(0, 1), (0, 2), (1, 0), (2, 0)],
  );
  add_patrol(
    &mut patrols,
    "line",
    &[origin, Vec3::new(10.0, 0.0, 0.0), Vec3::new(20.0, 0.0, 0.0)],
    0,
    &[(0, 1), (1, 0), (1, 2), (2, 1)],
  );
  add_patrol(&mut patrols, "lone", &[Vec3::new(5.0, 0.0, 0.0)], 0, &[]);
  add_patrol(&mut patrols, "empty", &[], 0, &[]);
  add_patrol(&mut patrols, "far", &[origin], 1, &[]);

  patrols
}

/// Creates the flat ground of every test patrol and squad, from -5 m to 35 m along x and to 15 m along z.
pub(crate) fn create_ground() -> NavigationMesh {
  create_field(Vec3::new(-5.0, 0.0, -5.0), 41, 21, |_, _| Some(0.0))
}

/// Creates flat ground of one-metre cells from the origin as drawn: a line is a row along z, a letter a column along x,
/// and `#` a cell without ground.
pub(crate) fn draw_ground(lines: &[&str]) -> NavigationMesh {
  let columns: u32 = lines.iter().map(|line| line.len()).max().unwrap_or(0) as u32;

  create_field(Vec3::ZERO, columns, lines.len() as u32, |column, row| {
    (lines[row as usize].as_bytes()[column as usize] != b'#').then_some(0.0)
  })
}

/// Creates ground of one-metre cells, `columns` along x by `rows` along z, the first one's middle at `origin`.
///
/// `get_height` returns a cell's height by column and row in metres, or `None` for no ground. Lower ground beside a
/// ledge is linked downwards.
pub(crate) fn create_field(
  origin: Vec3,
  columns: u32,
  rows: u32,
  get_height: impl Fn(u32, u32) -> Option<f32>,
) -> NavigationMesh {
  let (_, mesh) = FloorPlan::new(columns, rows, get_height)
    .place(origin.xz() - 0.5, 1.0)
    .with_drops()
    .build();

  mesh
}

/// Creates the navigation configs of a stalker, a dog and the wider giant.
pub(crate) fn config() -> NavigationConfig {
  let create = |walk: f32, run: f32, acceleration: f32, rotation_rate: f32, radius: f32| LocomotionSettings {
    max_walk_speed: walk,
    max_run_speed: run,
    acceleration,
    rotation_rate,
    radius,
  };

  NavigationConfig {
    locomotion: Arc::new(BTreeMap::from([
      (String::from("stalker"), create(1.1, 3.0, 4.0, PI, 0.35)),
      (String::from("dog"), create(1.45, 6.5, 2.5, 2.5, 0.3)),
      (String::from("giant"), create(1.3, 4.0, 4.0, 2.5, 0.6)),
    ])),
  }
}

/// Creates an online living creature of `section` and `class` at `position` on `level` in `objects`.
pub(crate) fn create(
  objects: &mut ObjectRegistry,
  section: &str,
  class: ClsId,
  position: Vec3,
  level: LevelId,
) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class,
        position,
        direction: Vec3::ZERO,
        game_vertex: Some(GraphVertexId::of_index(0)),
        placement: None,
        story_id: None,
        switching: ObjectSwitching::ByDistance,
      },
      Some(level),
    )
    .expect("an id");

  objects.set_creature(id, ObjectCreature { health: 1.0 });
  objects.bring_online(id, 0);

  id
}

/// Creates an online squad of `members` on [`LEVEL`] at the origin, the first its commander.
pub(crate) fn create_squad(objects: &mut ObjectRegistry, members: &[ObjectId]) -> ObjectId {
  let squad: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from("squad"),
        name: String::from("squad"),
        class: ClsId::OnOffS,
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: Some(GraphVertexId::of_index(0)),
        placement: None,
        story_id: None,
        switching: ObjectSwitching::Group,
      },
      Some(*LEVEL),
    )
    .expect("an id");

  assert!(objects.form_group(squad, None));

  for member in members {
    assert!(objects.join_group(squad, *member));
  }

  objects.bring_online(squad, 0);

  squad
}

/// Creates the goal of walking at `speed` to `position`, and standing there.
pub(crate) fn walk_to(position: Vec3, speed: f32) -> MoveGoal {
  MoveGoal {
    position,
    speed,
    acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
    is_stop: true,
  }
}

/// Goal sources, planning and steering over a registry, stepped in the order of the game: patrol, formation, the paths,
/// then every creature's steering before any moves.
///
/// Its bodies move exactly as steering asks.
pub(crate) struct World {
  pub(crate) objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  pub(crate) time: LoopTime,
  pub(crate) config: NavigationConfig,
  pub(crate) patrols: GamePatrols,
  pub(crate) graph: WorldGraph,
  pub(crate) mesh: NavigationMesh,
  pub(crate) stores: NavigationStores,
  /// Velocity of each creature at its last step.
  pub(crate) velocities: HashMap<ObjectId, Vec3>,
  pub(crate) crowd: Crowd,
  /// Work of the last planning step.
  pub(crate) path_stats: PathPlannerStats,
  /// Work of the last give-way step.
  pub(crate) give_way_stats: GiveWayStats,
}

impl World {
  /// Seed of the test game.
  pub(crate) const SEED: u64 = 7;

  /// Creates the world over the test data and its flat ground, with a player at the origin of [`LEVEL`] and ticks of
  /// ten milliseconds.
  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = create(&mut objects, "actor", ClsId::SActor, Vec3::ZERO, *LEVEL);

    Self {
      objects,
      player,
      time: LoopTime::new(Duration::from_millis(10)),
      config: config(),
      patrols: patrols(),
      graph: graph(),
      mesh: create_ground(),
      stores: NavigationStores::default(),
      velocities: HashMap::default(),
      crowd: Crowd::default(),
      path_stats: PathPlannerStats::default(),
      give_way_stats: GiveWayStats::default(),
    }
  }

  /// Creates the world over `mesh`.
  pub(crate) fn on(mesh: NavigationMesh) -> Self {
    Self { mesh, ..Self::new() }
  }

  /// Applies `command` as the game does.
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

  /// Makes `object` follow `patrol` under `route_type`.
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
    self.step_give_way();
    self.move_all(|world, id| world.stores.find_request(id));
    self.apply_deferred();
    self.time.tick += 1;
  }

  /// Steps with each of `walkers` sent to its goal, except those making way, which go aside first.
  pub(crate) fn step_sent(&mut self, walkers: &[(ObjectId, MoveGoal)]) {
    self.step_give_way();
    self.move_all(|world, id| {
      world.stores.find_request(id).or_else(|| {
        walkers
          .iter()
          .find(|(walker, _)| *walker == id)
          .map(|(_, goal)| PathRequest {
            id,
            source: MoveSource::Patrol,
            goal: *goal,
          })
      })
    });
    self.time.tick += 1;
  }

  /// Plans, steers and moves every creature but the player by the request `find` gives, if any.
  fn move_all(&mut self, find: impl Fn(&Self, ObjectId) -> Option<PathRequest>) {
    let asked: Vec<(ObjectId, Option<PathRequest>)> = self
      .objects
      .get_creatures()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| *id != self.player)
      .map(|id| (id, find(self, id)))
      .collect();
    let requests: Vec<PathRequest> = asked.iter().filter_map(|(_, request)| *request).collect();

    self.plan(&requests);

    let steered: Vec<(ObjectId, SteeringOutput)> = asked
      .into_iter()
      .filter_map(|(id, request)| {
        let request: Option<MoveRequest> =
          request.map(|PathRequest { source, goal, .. }| MoveRequest::Go { source, goal });

        Some((id, self.steer(id, request, None)?))
      })
      .collect();

    for (id, output) in steered {
      self.walk(id, output);
    }
  }

  /// Moves the player to `position`.
  pub(crate) fn move_player(&mut self, position: Vec3) {
    let place: ObjectPlace = self.objects.get_place(self.player).expect("a place");

    self.objects.move_to(self.player, ObjectPlace { position, ..place });
  }

  /// Steps only the patrol routes.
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

  /// Gathers every living creature into the crowd.
  pub(crate) fn gather(&mut self) {
    let Self {
      objects,
      player,
      velocities,
      crowd,
      ..
    } = self;

    crowd.gather(
      objects
        .get_creatures()
        .iter()
        .filter(|(id, _)| objects.is_online(*id) && objects.is_alive(*id))
        .map(|(id, _)| CrowdMember {
          id,
          velocity: velocities.get(&id).copied().unwrap_or(Vec3::ZERO),
          is_player: id == *player,
        }),
      CrowdContext {
        objects,
        config: &self.config,
        stores: &self.stores,
        navigation_mesh: Some(&self.mesh),
      },
    );
  }

  /// Steps only giving way.
  pub(crate) fn step_give_way(&mut self) {
    self.gather();

    self.give_way_stats = GiveWayPlanner::step(
      &self.time,
      GiveWayContext {
        objects: &self.objects,
        config: &self.config,
        stores: &mut self.stores,
        crowd: &self.crowd,
        navigation_mesh: Some(&self.mesh),
      },
    );
  }

  /// Keeps and searches the paths of `requests`, in id order.
  pub(crate) fn plan(&mut self, requests: &[PathRequest]) {
    self.gather();

    self.path_stats = PathPlanner::step(
      &self.time,
      PathContext {
        requests,
        paths: &mut self.stores.paths,
        crowd: &self.crowd,
        navigation_mesh: Some(&self.mesh),
      },
    );
  }

  /// Sends `id` alone to `goal` for a tick: plans its path, then steers along it.
  pub(crate) fn send(&mut self, id: ObjectId, goal: MoveGoal) -> SteeringOutput {
    let source: MoveSource = MoveSource::Patrol;

    self.plan(&[PathRequest { id, source, goal }]);

    let output: SteeringOutput = self
      .steer(id, Some(MoveRequest::Go { source, goal }), None)
      .expect("a creature");

    self.walk(id, output);
    self.time.tick += 1;

    output
  }

  /// Steers `id` alone by `request` and `focus` along its planned path, moving nothing.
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
        velocity: self.velocities.get(&id).copied().unwrap_or(Vec3::ZERO),
        config: &self.config,
        paths: &mut self.stores.paths,
        objects: &self.objects,
        crowd: &self.crowd,
        navigation_mesh: Some(&self.mesh),
      },
    )
  }

  /// Moves `id` for a tick by `output`, as a body walking on the mesh does.
  pub(crate) fn walk(
    &mut self,
    id: ObjectId,
    SteeringOutput {
      velocity,
      landing,
      heading,
    }: SteeringOutput,
  ) {
    let seconds: f32 = self.time.step.as_secs_f32();
    let place: ObjectPlace = self.objects.get_place(id).expect("a place");
    let position: Vec3 = landing
      .or_else(|| {
        let from = self.mesh.find_standing(place.position)?;

        Some(self.mesh.move_along(from, place.position + velocity * seconds).position)
      })
      .unwrap_or(place.position);

    if landing.is_none() {
      self.velocities.insert(id, (position - place.position) / seconds);
    }

    self.objects.move_to(
      id,
      ObjectPlace {
        position,
        direction: heading.turn_angles(place.direction),
        ..place
      },
    );
  }

  /// Returns the goal of `id`'s strongest source, or `None` without one.
  pub(crate) fn find_goal(&self, id: ObjectId) -> Option<MoveGoal> {
    self.stores.find_request(id).map(|request| request.goal)
  }

  /// Steps only the formation slots, then applies the registry's changes.
  pub(crate) fn step_formation(&mut self) {
    FormationSlots::step(
      &self.time,
      FormationContext {
        config: &self.config,
        stores: &mut self.stores,
        objects: &self.objects,
      },
      Some(&self.mesh),
    );
    self.apply_deferred();
  }

  /// Applies the registry's changes to the stores.
  pub(crate) fn apply_deferred(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    self.stores.forget(&lifecycle);
  }

  /// Returns the position of `id`.
  pub(crate) fn get_position(&self, id: ObjectId) -> Vec3 {
    self.objects.get_records().get(id).expect("a record").position
  }
}
