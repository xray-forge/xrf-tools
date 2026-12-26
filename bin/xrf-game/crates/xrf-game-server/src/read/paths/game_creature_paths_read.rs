use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopStepper, LoopTime};
use xrf_game_movement::Mover;
use xrf_game_navigation::{CrowdBody, LocomotionSettings, MoveRequest, MoveStatus, NavigationStores, PathFollower};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::game_read::GameRead;
use crate::read::paths::game_creature_path::GameCreaturePath;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;
use crate::read::paths::game_creature_paths_report::GameCreaturePathsReport;

/// Creature paths read: every creature sent somewhere counted by how it gets on, and up to `rows` of them nearest the
/// player with their ways. It walks the paths once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameCreaturePathsRead {
  pub rows: usize,
}

impl GameCreaturePathsRead {
  /// The panel's read.
  pub const PANEL: Self = Self {
    rows: GameAlifeRead::PANEL.rows,
  };

  /// The drawing's read, whose ways are looked at from afar.
  pub const DRAWN: Self = Self {
    rows: GameAlifeRead::MOST_ROWS as usize,
  };

  /// Gap in metres to another within which that one stands beside a creature.
  const BESIDE_GAP: f32 = 0.5;

  /// Finds how a creature on `path` that `request` moves gets on at `tick`.
  fn find_state(path: &PathFollower, request: Option<MoveRequest>, tick: u64) -> GameCreaturePathState {
    if request == Some(MoveRequest::Hold) {
      return GameCreaturePathState::Held;
    }

    match path.status {
      MoveStatus::Failed => GameCreaturePathState::Failed,
      MoveStatus::Reached => GameCreaturePathState::Arrived,
      MoveStatus::Moving if path.is_blocked(tick) => GameCreaturePathState::Blocked,
      MoveStatus::Moving if path.leg_request.is_some() && path.turns.is_empty() => GameCreaturePathState::Searching,
      MoveStatus::Moving => GameCreaturePathState::Walking,
    }
  }

  /// Finds who stands nearest to creature `id`'s body at `position`, a step from it at most.
  fn find_beside(state: &GameState, id: ObjectId, position: Vec3) -> Option<ObjectId> {
    let body: &CrowdBody = state.level.crowd.get(id)?;
    let measure = |other: &CrowdBody| (other.position - position).with_y(0.0).length() - other.radius;

    state
      .level
      .crowd
      .find_beside(position, body.radius, Self::BESIDE_GAP)
      .filter(|other| other.id != id)
      .min_by(|a, b| measure(a).total_cmp(&measure(b)).then(a.id.cmp(&b.id)))
      .map(|other| other.id)
  }

  /// Reads the path of the creature `near` names at `time`.
  fn read_path(state: &GameState, near: GameAlifeNear, time: &LoopTime) -> Option<GameCreaturePath> {
    let GameAlifeNear { id, squared } = near;
    let record: &ObjectRecord = state.world.objects.get_records().get(id)?;
    let navigation: &NavigationStores = &state.world.stores.navigation;
    let path: &PathFollower = navigation.paths.get(id)?;
    let way: Vec<Vec3> = state
      .level
      .navigation_grid
      .as_ref()
      .map(|grid| path.find_way_ahead(grid, record.position, f32::INFINITY))
      .unwrap_or_default();
    let request: Option<MoveRequest> = state.find_move(id, time);
    let path_state: GameCreaturePathState = Self::find_state(path, request, time.tick);

    Some(GameCreaturePath {
      id,
      name: record.name.clone(),
      distance_m: squared.sqrt(),
      source: match request {
        Some(MoveRequest::Go { source, .. }) => Some(source.get_name()),
        Some(MoveRequest::Hold) | None => None,
      },
      state: path_state,
      speed_m_per_s: state
        .world
        .stores
        .movers
        .get(id)
        .map_or(0.0, |mover: &Mover| mover.get_velocity().with_y(0.0).length()),
      asked_speed_m_per_s: path.goal.speed,
      left_m: path
        .is_complete
        .then(|| way.windows(2).map(|ends| ends[0].distance(ends[1])).sum()),
      blocked_ticks: path
        .progress
        .filter(|_| path_state == GameCreaturePathState::Blocked)
        .map(|progress| time.tick - progress.since),
      gives_way_to: navigation
        .give_ways
        .get(id)
        .map(|give_way| give_way.rank)
        .filter(|asker| *asker != id)
        .map(ObjectId::get_raw),
      beside: Self::find_beside(state, id, record.position).map(ObjectId::get_raw),
      position_m: record.position.to_array(),
      goal_m: path.goal.position.to_array(),
      radius_m: state
        .level
        .crowd
        .get(id)
        .map_or(LocomotionSettings::DEFAULT_RADIUS, |body| body.radius),
      way,
    })
  }
}

impl GameRead for GameCreaturePathsRead {
  type Report = GameCreaturePathsReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameCreaturePathsReport {
    let state: &GameState = stepper.get_state();
    let time: &LoopTime = stepper.get_time();
    let navigation: &NavigationStores = &state.world.stores.navigation;
    // Without a record of the player nothing is nearer than anything, so ids order the list.
    let from: Option<Vec3> = state
      .world
      .objects
      .get_records()
      .get(state.world.player)
      .map(|record| record.position);
    let mut report: GameCreaturePathsReport = GameCreaturePathsReport {
      giving_way: navigation.give_ways.len(),
      ..GameCreaturePathsReport::default()
    };
    let mut weighed: Vec<GameAlifeNear> = Vec::new();

    for (id, path) in navigation.paths.iter() {
      let Some(record) = state.world.objects.get_records().get(id) else {
        continue;
      };

      report.count(Self::find_state(path, state.find_move(id, time), time.tick));

      if let Some(request) = path.leg_request {
        report.waiting_legs += 1;
        report.longest_wait_ticks = report.longest_wait_ticks.max(time.tick.saturating_sub(request.since));
      }

      weighed.push(GameAlifeNear {
        id,
        squared: from.map_or(0.0, |from| record.position.distance_squared(from)),
      });
    }

    report.nearest = GameAlifeNear::keep_nearest(weighed, self.rows)
      .into_iter()
      .filter_map(|near| Self::read_path(state, near, time))
      .collect();
    report
  }

  fn describe(report: GameCreaturePathsReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
