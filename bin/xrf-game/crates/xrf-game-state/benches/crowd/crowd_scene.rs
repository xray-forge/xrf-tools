use std::sync::Arc;

use xrf_game_alife::AlifeSettings;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_graph::{GamePatrolBuilder, GamePatrolLink, GamePatrolPoint, GamePatrols};
use xrf_game_loop::{LoopSpans, LoopStepper};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_game_state::fixtures::fixture_falls::{creature_shapes, knock_down};
use xrf_game_state::fixtures::fixture_states::{
  LEVEL, STALKERS, STEP, patrol_state, play_on, record, stand_player, static_data_mut, world_command,
};
use xrf_game_state::{
  GameAttackCommand, GameCommand, GameLaunchCommand, GameLevelVisuals, GameState, GameStaticData, GameWorldCommand,
};
use xrf_game_weapons::WeaponState;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_testing::SyntheticNoise;

use crate::crowd_gear::CrowdGear;
use crate::crowd_level::CrowdLevel;
use crate::crowd_person::CrowdPerson;
use crate::crowd_save::CrowdSave;

/// Area one group of a crowd patrols, in cells of the level: its middle and its half side.
struct CrowdRoute {
  column: u32,
  row: u32,
  reach: u32,
}

/// Game with every creature of a crowd online on a patrol, stepped until all have their paths.
pub(crate) struct CrowdScene {
  stepper: LoopStepper<GameState>,
  creatures: Vec<ObjectId>,
}

impl CrowdScene {
  /// Points per patrol.
  const POINTS: u32 = 6;

  /// Ticks the crowd walks before anything is timed: the first path searches spread over many ticks, and a packed crowd
  /// closes up.
  const SETTLE_TICKS: usize = 1_000;

  /// Ticks in which every creature ordered to attack has its rifle drawn.
  const DRAW_TICKS: usize = 300;

  /// Threads that step falls, as many as the game uses on a common machine.
  const WORKERS: usize = 6;

  /// Creates `count` creatures in groups of ten, each group on its own patrol over a few hundred metres of `level`.
  pub(crate) fn walking(level: &CrowdLevel, count: u16) -> Self {
    Self::new(level, count, &Self::spread_routes(count), false)
  }

  /// Creates the crowd of [`Self::walking`] with health, each creature wearing gear and carrying a pack.
  pub(crate) fn carrying(level: &CrowdLevel, count: u16) -> Self {
    Self::new(level, count, &Self::spread_routes(count), true)
  }

  /// Creates `count` creatures in eight throngs, each patrolling within one yard of `level`, so all block each other.
  pub(crate) fn packed(level: &CrowdLevel, count: u16) -> Self {
    let routes: Vec<CrowdRoute> = (0..8)
      .map(|route| CrowdRoute {
        column: (4 + route * 3) * CrowdLevel::YARD + CrowdLevel::YARD / 2,
        row: 16 * CrowdLevel::YARD + CrowdLevel::YARD / 2,
        reach: 14,
      })
      .collect();

    Self::new(level, count, &routes, false)
  }

  fn new(level: &CrowdLevel, count: u16, routes: &[CrowdRoute], is_geared: bool) -> Self {
    let mut state: GameState = patrol_state();

    state.level.physics = PhysicsWorld::with_level(&level.physics).expect("a world");
    state.level.navigation_mesh = Some(Arc::clone(&level.mesh));
    stand_player(
      &mut state,
      CrowdLevel::get_position(CrowdLevel::SIDE / 2 + 8, CrowdLevel::SIDE / 2 + 8),
    );
    play_on(
      &mut state,
      Self::create_visuals(),
      Arc::new(create_test_pool(Self::WORKERS)),
    );
    Self::set_configs(static_data_mut(&mut state));

    if is_geared {
      CrowdGear::set_configs(static_data_mut(&mut state));
    }

    state.level.contents.patrols = Arc::new(Self::create_patrols(routes));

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
        world_command(GameWorldCommand::Patrol(PatrolCommand::Follow {
          object: id.get_raw(),
          patrol: Self::name_route(index % routes.len()),
          route_type: PatrolRouteType::Continue,
        }))
      })
      .collect();

    scene.step(Vec::new());
    scene.step(follow);

    if is_geared {
      scene.step(scene.list_creatures().map(CrowdGear::give).collect());
    }

    for _ in 0..Self::SETTLE_TICKS {
      scene.step(Vec::new());
    }

    scene
  }

  /// Gives each creature of a crowd of [`Self::carrying`] a rifle, which it draws and then holds as it walks.
  pub(crate) fn arm(&mut self) {
    self.step(self.list_creatures().map(CrowdGear::give_rifle).collect());
    // Only an order to attack has a creature draw its weapon. The player here has no health, so nobody can attack it.
    self.step(self.order_attacks(self.creatures.first().copied()));

    for _ in 0..Self::DRAW_TICKS {
      self.step(Vec::new());
    }

    self.step(self.order_attacks(None));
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

  /// Returns commands that throw the first `count` creatures up and forward, each in the air for half a second.
  pub(crate) fn launch(&self, count: u16) -> Vec<GameCommand> {
    self
      .list_creatures()
      .take(usize::from(count))
      .map(|id| {
        world_command(GameWorldCommand::Launch(GameLaunchCommand {
          creature: id.get_raw(),
          forward: 2.0,
          up: 5.0,
        }))
      })
      .collect()
  }

  /// Returns commands that knock down the first `count` creatures.
  pub(crate) fn knock_down(&self, count: u16) -> Vec<GameCommand> {
    self.list_creatures().take(usize::from(count)).map(knock_down).collect()
  }

  /// Returns the number of creatures moving faster than 0.3 m/s.
  pub(crate) fn count_moving(&self) -> usize {
    let movers = &self.stepper.get_state().world.stores.movers;

    self
      .list_creatures()
      .filter(|id| movers.get(*id).is_some_and(|mover| mover.get_velocity().length() > 0.3))
      .count()
  }

  /// Returns the number of living creatures that wear all of their gear.
  pub(crate) fn count_geared(&self) -> usize {
    let state: &GameState = self.stepper.get_state();
    let objects = &state.world.objects;

    self
      .list_creatures()
      .filter(|id| objects.is_alive(*id) && state.get_inventory().list_worn(objects, *id).len() == CrowdGear::WORN)
      .count()
  }

  /// Returns the number of creatures that hold a weapon idle.
  pub(crate) fn count_armed(&self) -> usize {
    let holders = &self.stepper.get_state().world.stores.weapons.holders;

    self
      .list_creatures()
      .filter_map(|id| holders.get(id)?.hand.as_ref())
      .filter(|hand| hand.state == WeaponState::Idle)
      .count()
  }

  /// Returns the number of creatures knocked down.
  pub(crate) fn count_down(&self) -> usize {
    self.stepper.get_state().world.stores.knockdowns.len()
  }

  /// Saves the current state of the game.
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

  /// Restores the game to `save`.
  pub(crate) fn load(&mut self, save: &CrowdSave) {
    self
      .stepper
      .restore(save.tick, |state| {
        let (saved, _) = state.read_saved(&save.body)?;

        state.load_saved(saved)
      })
      .expect("loaded");
  }

  /// Returns commands that have every creature attack `target`, or end its attack for `None`.
  fn order_attacks(&self, target: Option<ObjectId>) -> Vec<GameCommand> {
    self
      .list_creatures()
      .map(|id| {
        world_command(GameWorldCommand::Attack(GameAttackCommand {
          attacker: id.get_raw(),
          target: target.map(ObjectId::get_raw),
        }))
      })
      .collect()
  }

  fn list_creatures(&self) -> impl Iterator<Item = ObjectId> {
    self.creatures.iter().copied()
  }

  /// Creates creature `index` of the crowd online on the ground of `route`, using the test game's own stalkers first.
  fn create(state: &mut GameState, index: u16, route: &CrowdRoute) -> ObjectId {
    let position: Vec3 = Self::pick_place(route, u32::from(index), 3);
    let objects = &mut state.world.objects;
    let id: ObjectId = if index < STALKERS {
      ObjectId::of_index(u32::from(index))
    } else {
      objects
        .create(record(format!("crowd_{index}"), "stalker", position), Some(*LEVEL))
        .expect("a creature")
    };
    let place: ObjectPlace = objects.get_place(id).expect("a place");

    objects.set_visual(id, ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"));
    objects.set_creature(id, ObjectCreature { health: 1.0 });
    objects.teleport_to(id, ObjectPlace { position, ..place }, TeleportCause::Pose);
    objects.bring_online(id, 0);

    id
  }

  /// Sets the creature build and a switch distance past the level's ends, so all stay online.
  fn set_configs(configs: &mut GameStaticData) {
    configs.creature_shapes = creature_shapes();
    configs.alife = AlifeSettings {
      switch_distance: 10_000.0,
      ..AlifeSettings::default()
    };
  }

  /// Returns routes for `count` creatures, one a group of ten, each over a few hundred metres of the level.
  fn spread_routes(count: u16) -> Vec<CrowdRoute> {
    (0..u32::from(count).div_ceil(10))
      .map(|route| CrowdRoute {
        column: Self::pick(route, 1, 256, CrowdLevel::SIDE - 256),
        row: Self::pick(route, 2, 256, CrowdLevel::SIDE - 256),
        reach: 200,
      })
      .collect()
  }

  /// Creates a patrol for each of `routes`.
  fn create_patrols(routes: &[CrowdRoute]) -> GamePatrols {
    let mut patrols: GamePatrols = GamePatrols::default();

    for (index, route) in routes.iter().enumerate() {
      patrols
        .add(Self::name_route(index), Self::render_patrol(index, route))
        .expect("the crowd's patrol builds");
    }

    patrols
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

  /// Renders a closed patrol of points on the ground of `route`, the crowd's route `index`.
  fn render_patrol(index: usize, route: &CrowdRoute) -> GamePatrolBuilder {
    let mut patrol: GamePatrolBuilder = GamePatrolBuilder::default();

    for point in 0..Self::POINTS {
      patrol.add_point(GamePatrolPoint {
        position: Self::pick_place(route, index as u32 * Self::POINTS + point, 5),
        name: None,
        flags: 0,
      });
      patrol.add_link(
        point,
        GamePatrolLink {
          to: (point + 1) % Self::POINTS,
          weight: 1.0,
        },
      );
    }

    patrol
  }

  fn name_route(index: usize) -> String {
    format!("route_{index:03}")
  }

  /// Returns a hashed cell on the ground of `route`, clear of the yard's walls; `salt` separates the draws of one
  /// `draw`.
  fn pick_place(route: &CrowdRoute, draw: u32, salt: u32) -> Vec3 {
    let clear = |cell: u32| cell - cell % CrowdLevel::YARD + (cell % CrowdLevel::YARD).clamp(6, CrowdLevel::YARD - 6);
    let along = |middle: u32, salt: u32| clear(Self::pick(draw, salt, middle - route.reach, middle + route.reach));

    CrowdLevel::get_position(along(route.column, salt), along(route.row, salt + 1))
  }

  fn pick(draw: u32, salt: u32, from: u32, to: u32) -> u32 {
    from + SyntheticNoise::hash(draw, salt) % (to - from)
  }
}
