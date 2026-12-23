use std::sync::Arc;

use xrf_game_alife::AlifeSettings;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_graph::GamePatrols;
use xrf_game_loop::{LoopSpans, LoopStepper};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_game_state::fixtures::fixture_falls::{creature_shapes, knock_down};
use xrf_game_state::fixtures::fixture_states::{
  LEVEL, STALKERS, STEP, patrol_state, play_on, record, stand_player, static_data_mut,
};
use xrf_game_state::{GameCommand, GameLaunchCommand, GameLevelVisuals, GameState, GameStaticData, GameWorldCommand};
use xrf_job::testing::create_test_pool;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_spawn::{ClsId, Patrol, PatrolLink, PatrolPoint, SpawnPatrolsChunk};
use xrf_testing::SyntheticNoise;

use crate::crowd_level::CrowdLevel;
use crate::crowd_person::CrowdPerson;
use crate::crowd_save::CrowdSave;

/// Where one group of a crowd goes round, in cells of the level: the middle of its ground, and how far from it its
/// patrol's points and its members' places lie.
struct CrowdRoute {
  column: u32,
  row: u32,
  reach: u32,
}

/// A game with everybody of a crowd online and sent round a patrol, stepped until all have their ways.
pub(crate) struct CrowdScene {
  stepper: LoopStepper<GameState>,
  creatures: Vec<ObjectId>,
}

impl CrowdScene {
  /// Points of a patrol.
  const POINTS: u32 = 6;

  /// Ticks the crowd walks before anything is timed: its first ways are searched over many, and a packed one closes up.
  const SETTLE_TICKS: usize = 1_000;

  /// Threads falls step on, as many as the game gives its own work on a common machine.
  const WORKERS: usize = 6;

  /// `count` creatures in tens, each ten walking a patrol of its own over a few hundred metres of `level`.
  pub(crate) fn walking(level: &CrowdLevel, count: u16) -> Self {
    let routes: Vec<CrowdRoute> = (0..u32::from(count).div_ceil(10))
      .map(|route| CrowdRoute {
        column: Self::pick(route, 1, 256, CrowdLevel::SIDE - 256),
        row: Self::pick(route, 2, 256, CrowdLevel::SIDE - 256),
        reach: 200,
      })
      .collect();

    Self::new(level, count, &routes)
  }

  /// `count` creatures in eight throngs, each going round within one yard of `level`, everybody in another's way.
  pub(crate) fn packed(level: &CrowdLevel, count: u16) -> Self {
    let routes: Vec<CrowdRoute> = (0..8)
      .map(|route| CrowdRoute {
        column: (4 + route * 3) * CrowdLevel::YARD + CrowdLevel::YARD / 2,
        row: 16 * CrowdLevel::YARD + CrowdLevel::YARD / 2,
        reach: 14,
      })
      .collect();

    Self::new(level, count, &routes)
  }

  fn new(level: &CrowdLevel, count: u16, routes: &[CrowdRoute]) -> Self {
    let mut state: GameState = patrol_state();

    state.level.physics = PhysicsWorld::with_level(&level.physics).expect("a world");
    state.level.navigation_grid = Some(level.grid.clone());
    stand_player(
      &mut state,
      CrowdLevel::get_position(CrowdLevel::SIDE / 2 + 8, CrowdLevel::SIDE / 2 + 8),
    );
    play_on(
      &mut state,
      Self::create_visuals(),
      Arc::new(create_test_pool(Self::WORKERS)),
    );
    Self::set_configs(static_data_mut(&mut state), routes);

    let creatures: Vec<ObjectId> = (0..count)
      .map(|index| Self::create(&mut state, index, &routes[usize::from(index) % routes.len()]))
      .collect();
    let mut scene: Self = Self {
      stepper: LoopStepper::new(STEP, state),
      creatures,
    };

    let follow: Vec<GameCommand> = scene
      .list_creatures()
      .enumerate()
      .map(|(index, id)| {
        GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
          object: id.get_raw(),
          patrol: Self::name_route(index % routes.len()),
          route_type: PatrolRouteType::Continue,
        }))
      })
      .collect();

    scene.step(Vec::new());
    scene.step(follow);

    for _ in 0..Self::SETTLE_TICKS {
      scene.step(Vec::new());
    }

    scene
  }

  pub(crate) fn get_tick(&self) -> u64 {
    self.stepper.get_time().tick
  }

  pub(crate) fn step(&mut self, commands: Vec<GameCommand>) {
    self.step_timed(commands, LoopSpans::untimed());
  }

  pub(crate) fn step_timed(&mut self, commands: Vec<GameCommand>, spans: LoopSpans<'_>) {
    self.stepper.step_timed(commands, spans).expect("a step");
  }

  /// The commands throwing the first `count` up and ahead, each half a second in the air.
  pub(crate) fn launch(&self, count: u16) -> Vec<GameCommand> {
    self
      .list_creatures()
      .take(usize::from(count))
      .map(|id| {
        GameCommand::World(GameWorldCommand::Launch(GameLaunchCommand {
          creature: id.get_raw(),
          forward: 2.0,
          up: 5.0,
        }))
      })
      .collect()
  }

  /// The commands knocking the first `count` down.
  pub(crate) fn knock_down(&self, count: u16) -> Vec<GameCommand> {
    self.list_creatures().take(usize::from(count)).map(knock_down).collect()
  }

  /// Creatures going faster than a slow step.
  pub(crate) fn count_moving(&self) -> usize {
    let movers = &self.stepper.get_state().world.stores.movers;

    self
      .list_creatures()
      .filter(|id| movers.get(*id).is_some_and(|mover| mover.get_velocity().length() > 0.3))
      .count()
  }

  /// Creatures off their feet.
  pub(crate) fn count_down(&self) -> usize {
    self.stepper.get_state().world.stores.knockdowns.len()
  }

  /// The game as it is, to put it back to.
  pub(crate) fn save(&self) -> CrowdSave {
    let state: &GameState = self.stepper.get_state();
    let body: Vec<u8> = state
      .take_saved()
      .encode(&state.static_data.get_state_keys())
      .expect("a save");

    CrowdSave {
      tick: self.get_tick(),
      body,
    }
  }

  /// Puts the game back to `save`.
  pub(crate) fn load(&mut self, save: &CrowdSave) {
    self
      .stepper
      .restore(save.tick, |state| {
        let (saved, _) = state.read_saved(&save.body)?;

        state.load_saved(saved)
      })
      .expect("loaded");
  }

  fn list_creatures(&self) -> impl Iterator<Item = ObjectId> {
    self.creatures.iter().copied()
  }

  /// Creates the crowd's creature `index` online on the ground of `route`, one of the test game's own while they last.
  fn create(state: &mut GameState, index: u16, route: &CrowdRoute) -> ObjectId {
    let position: Vec3 = Self::pick_place(route, u32::from(index), 3);
    let objects = &mut state.world.objects;
    let id: ObjectId = if index < STALKERS {
      ObjectId::of_index(u32::from(index))
    } else {
      objects
        .create(
          record(format!("crowd_{index}"), ClsId::AiStlS, position, index + 1),
          Some(LEVEL),
        )
        .expect("a creature")
    };
    let place: ObjectPlace = objects.get_place(id).expect("a place");

    objects.set_visual(id, ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"));
    objects.set_creature(id, ObjectCreature { health: 1.0 });
    objects.teleport_to(
      id,
      ObjectPlace {
        position,
        level_vertex: None,
        ..place
      },
      TeleportCause::Pose,
    );
    objects.bring_online(id, 0);

    id
  }

  /// Gives the crowd its routes, its build, and a switch distance past the level's ends, so all stay online.
  fn set_configs(configs: &mut GameStaticData, routes: &[CrowdRoute]) {
    configs.creature_shapes = creature_shapes();
    configs.alife = AlifeSettings {
      switch_distance: 10_000.0,
      ..AlifeSettings::default()
    };
    configs.patrols = GamePatrols::of_spawn(&SpawnPatrolsChunk {
      patrols: routes.iter().enumerate().map(Self::render_patrol).collect(),
    });
  }

  fn create_visuals() -> GameLevelVisuals {
    let mut skeletons: FixtureSkeletons = FixtureSkeletons::default();

    skeletons
      .skeletons
      .insert(String::from(FixtureSkeletons::VISUAL), CrowdPerson::render());

    GameLevelVisuals {
      skeletons: Arc::new(skeletons),
      shells: Arc::new(FixtureShells::of_fixture()),
    }
  }

  /// A patrol round points of `route`'s ground, each linked to the next and the last to the first.
  fn render_patrol((index, route): (usize, &CrowdRoute)) -> Patrol {
    Patrol {
      name: Self::name_route(index),
      points: (0..Self::POINTS)
        .map(|point| PatrolPoint {
          name: format!("wp{point:02}"),
          position: Vector3d::from(Self::pick_place(route, index as u32 * Self::POINTS + point, 5)),
          flags: 0,
          // None, so a point is looked up by where it is.
          level_vertex_id: u32::MAX,
          game_vertex_id: 0,
        })
        .collect(),
      links: (0..Self::POINTS)
        .map(|point| PatrolLink {
          index: point,
          links: vec![((point + 1) % Self::POINTS, 1.0)],
        })
        .collect(),
    }
  }

  fn name_route(index: usize) -> String {
    format!("route_{index:03}")
  }

  /// A hashed cell of `route`'s ground clear of its yard's walls, `draw` telling its draws of `salt` apart.
  fn pick_place(route: &CrowdRoute, draw: u32, salt: u32) -> Vec3 {
    let clear = |cell: u32| cell - cell % CrowdLevel::YARD + (cell % CrowdLevel::YARD).clamp(6, CrowdLevel::YARD - 6);
    let along = |middle: u32, salt: u32| clear(Self::pick(draw, salt, middle - route.reach, middle + route.reach));

    CrowdLevel::get_position(along(route.column, salt), along(route.row, salt + 1))
  }

  fn pick(draw: u32, salt: u32, from: u32, to: u32) -> u32 {
    from + SyntheticNoise::hash(draw, salt) % (to - from)
  }
}
