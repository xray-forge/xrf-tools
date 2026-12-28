use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::{NavigationFilter, NavigationLeg, NavigationLocation, NavigationMesh};

use crate::goal::move_goal::MoveGoal;
use crate::goal::move_status::MoveStatus;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::path::leg_request::LegRequest;
use crate::path::path_agent::PathAgent;
use crate::path::path_progress::PathProgress;
use crate::path::path_step::PathStep;
use crate::path::path_turn::PathTurn;
use crate::path::path_view::PathView;

/// Way of a creature to its goal, and the state of its walk (Unreal `UPathFollowingComponent`).
///
/// It holds the next turns, each walked to in a straight line. After them comes the goal or, on a longer way, the next
/// leg, which is searched before the turns run out.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct PathFollower {
  #[state(required)]
  pub goal: MoveGoal,
  #[state(required)]
  pub status: MoveStatus,
  /// Turns not yet reached, the nearest first, at most [`Self::MOST_TURNS`].
  pub turns: Vec<PathTurn>,
  /// Whether the goal follows the last turn in a straight line; otherwise another leg does.
  pub is_complete: bool,
  /// Engine-space position on the ground at which the goal is reached; `None` without any near it.
  pub end: Option<Vec3>,
  /// Position of the goal when the turns were searched.
  pub searched_position: Vec3,
  /// Place in the queue for the next leg; `None` while it needs none.
  pub leg_request: Option<LegRequest>,
  /// Last progress of the creature; `None` while its way makes it stand.
  pub progress: Option<PathProgress>,
}

impl PathFollower {
  /// Most turns kept. A leg with more is cut there, and the next one goes on from it.
  pub const MOST_TURNS: usize = 16;

  /// Number of turns left at which the next leg is requested.
  const TURNS_TO_EXTEND: usize = 2;

  /// Most metres a creature walks straight toward its goal while no way is searched yet.
  const BLIND_DISTANCE: f32 = 10.0;

  /// Share of the distance left that a goal may move while the way still counts as leading to it.
  const GOAL_TOLERANCE: f32 = 0.1;

  /// Metres from its goal at which a creature stops. Any closer, rounding alone would turn it about.
  const STANDING_DISTANCE: f32 = 0.001;

  /// Metres a creature must cover, in any direction, to make progress. One that only shuffles about does not.
  const PROGRESS_DISTANCE: f32 = 0.3;

  /// Ticks without progress after which a creature is blocked.
  const PATIENCE: u64 = 50;

  /// Ticks between searches for another way while a creature stays blocked.
  const DETOUR_INTERVAL: u64 = 100;

  /// Creates the way to `goal`: straight there when it is near and in sight, failed when none leads there, else
  /// straight toward it until a leg is searched.
  pub(crate) fn new(goal: MoveGoal, view: PathView<'_>, filter: NavigationFilter<'_>) -> Self {
    let mut path: Self = Self {
      status: MoveStatus::Moving,
      end: goal.locate(view.mesh),
      ..Self::failed(goal)
    };

    path.restart(view, filter);

    path
  }

  /// Creates the failed way to `goal`, as on a level without a mesh.
  pub(crate) fn failed(goal: MoveGoal) -> Self {
    Self {
      goal,
      status: MoveStatus::Failed,
      turns: Vec::new(),
      is_complete: false,
      end: None,
      searched_position: goal.position,
      leg_request: None,
      progress: None,
    }
  }

  /// Changes the goal to `goal`, keeping the way when the goal moved little for the distance left or is still in sight
  /// of the last turn.
  ///
  /// Otherwise another way is requested, and the turns held are walked until it is searched.
  pub(crate) fn retarget(&mut self, goal: MoveGoal, view: PathView<'_>, filter: NavigationFilter<'_>) {
    let is_failed: bool = self.status == MoveStatus::Failed;
    let moved: f32 = goal.position.distance(self.searched_position);
    let left: f32 = Self::measure(view.body.position, goal.position).length();

    self.goal = goal;
    self.end = goal.locate(view.mesh);

    if is_failed || self.leg_request.is_some_and(|request| request.is_restart) {
      self.restart(view, filter);

      return;
    }

    self.status = MoveStatus::Moving;

    if moved <= left * Self::GOAL_TOLERANCE {
      return;
    }

    if self.is_complete && self.leads_from_last_turn(view) {
      self.searched_position = goal.position;

      return;
    }

    self.restart(view, filter);
  }

  /// Checks the way ahead of a creature, which may have been moved off it.
  ///
  /// Skips the next turn when the one after is in sight at no more cost, and requests another way when the next is out
  /// of sight. A creature beside its goal counts as arrived while `is_goal_taken`, and walks on once the goal is free.
  pub(crate) fn check(&mut self, view: PathView<'_>, filter: NavigationFilter<'_>, is_goal_taken: bool) {
    if self.status == MoveStatus::Failed {
      return;
    }

    if self.is_complete && self.turns.is_empty() {
      if is_goal_taken {
        self.status = MoveStatus::Reached;

        return;
      }

      if self.is_beside_goal(view.body.position) {
        self.status = MoveStatus::Moving;
      }
    }

    let Some(from) = view.body.location else {
      self.fail();

      return;
    };
    let Some(next) = self.get_point(0) else {
      return;
    };
    let Some(cost) = filter.measure_walk(view.mesh, from, next) else {
      self.restart(view, filter);

      return;
    };

    if self.turns.first().is_some_and(|turn| turn.landing.is_none())
      && let Some(after) = self.get_point(1)
      && let Some(past) = filter.measure_walk(view.mesh, from, after)
      && (past <= cost
        || Self::measure_onward(view.mesh, next, after, filter).is_none_or(|onward| past <= cost + onward))
    {
      self.turns.remove(0);
    }
  }

  /// Returns the extra cost in metres of a straight walk from the ground at `from` to `to`, or `None` when it does not
  /// get there.
  fn measure_onward(mesh: &NavigationMesh, from: Vec3, to: Vec3, filter: NavigationFilter<'_>) -> Option<f32> {
    filter.measure_walk(mesh, mesh.find_standing(from)?, to)
  }

  /// Returns whether a creature blocked for long looks for another way at `tick`.
  pub(crate) fn needs_detour(&self, tick: u64) -> bool {
    self
      .progress
      .is_some_and(|progress| tick > progress.since && (tick - progress.since).is_multiple_of(Self::DETOUR_INTERVAL))
  }

  /// Returns whether the creature has made no progress for long at `tick` though its way leads on.
  pub fn is_blocked(&self, tick: u64) -> bool {
    self.status == MoveStatus::Moving
      && self
        .progress
        .is_some_and(|progress| progress.since + Self::PATIENCE <= tick)
  }

  /// Returns the progress of the creature of `view` as it goes on by `step`.
  pub(crate) fn find_progress(&self, view: PathView<'_>, step: &PathStep) -> Option<PathProgress> {
    if step.status != MoveStatus::Moving || step.way == Vec3::ZERO && step.landing.is_none() {
      return None;
    }

    let position: Vec3 = view.body.position;

    self
      .progress
      .filter(|progress| Self::measure(progress.position, position).length() < Self::PROGRESS_DISTANCE)
      .or(Some(PathProgress {
        position,
        since: view.tick,
      }))
  }

  /// Returns the next `length` metres of the known way from `position`: its turns, those under a ledge included, and
  /// the end of the stretch.
  pub fn find_way_ahead(&self, position: Vec3, length: f32) -> Vec<Vec3> {
    let mut points: Vec<Vec3> = vec![position];
    let mut from: Vec3 = position;
    let mut left: f32 = length;

    for index in 0..=self.turns.len() {
      let Some(to) = self.get_point(index) else {
        break;
      };
      let way: Vec3 = Self::measure(from, to);
      let distance: f32 = way.length();

      if distance >= left {
        points.push(from + way * (left / distance));

        break;
      }

      let landing: Option<Vec3> = self.turns.get(index).and_then(|turn| turn.landing);

      points.push(to);
      points.extend(landing);
      left -= distance;
      from = landing.unwrap_or(to);
    }

    points
  }

  /// Requests the next leg at `tick` when few turns are left and the goal is further.
  pub(crate) fn extend(&mut self, tick: u64) {
    if self.needs_leg() {
      self.leg_request = Some(LegRequest {
        since: tick,
        is_restart: false,
      });
    }
  }

  /// Returns whether the way has yet to request the leg its last turns lead to.
  pub(crate) fn needs_leg(&self) -> bool {
    self.status != MoveStatus::Failed
      && !self.is_complete
      && self.leg_request.is_none()
      && self.turns.len() <= Self::TURNS_TO_EXTEND
  }

  /// Returns the start of the requested leg: the last turn, or the creature for a new way or with no turn left.
  pub(crate) fn find_leg_start(&self, view: PathView<'_>) -> Option<NavigationLocation> {
    if self.leg_request.is_some_and(|request| request.is_restart) {
      view.body.location
    } else {
      self.find_last_ground(view)
    }
  }

  /// Takes the requested leg, in place of the turns held or after them. `None`, when no way leads to the goal, fails
  /// the walk.
  pub(crate) fn take_leg(&mut self, leg: Option<NavigationLeg>) {
    let Some(NavigationLeg { turns, is_last }) = leg else {
      self.fail();

      return;
    };

    if self.leg_request.is_none_or(|request| request.is_restart) {
      self.turns.clear();
    }

    self.turns.extend(turns.into_iter().map(PathTurn::from));
    self.is_complete = is_last && self.turns.len() <= Self::MOST_TURNS;
    self.turns.truncate(Self::MOST_TURNS);
    self.searched_position = self.goal.position;
    self.leg_request = None;
  }

  /// Returns whether the creature stands beside its goal, which another stood on when it came.
  pub(crate) fn is_beside_goal(&self, position: Vec3) -> bool {
    self.status == MoveStatus::Reached && self.end.is_some_and(|end| !self.is_within_reach(position, end))
  }

  /// Steps `agent` along the way for `seconds` toward the next point, never past it.
  ///
  /// It goes no faster than lets it slow down in time for a sharp bend, taken at a walk, and for a goal it stops at. It
  /// stands on a failed way, on one waiting for its first leg, and at a ledge, for the caller to put it down.
  pub(crate) fn step(&self, view: PathView<'_>, agent: PathAgent<'_>, seconds: f32) -> PathStep {
    let PathAgent { velocity, settings } = agent;
    let standing = |status: MoveStatus| PathStep {
      way: Vec3::ZERO,
      speed_limit: 0.0,
      passed: 0,
      landing: None,
      status,
    };

    if self.status == MoveStatus::Failed || self.is_beside_goal(view.body.position) {
      return standing(self.status);
    }

    let position: Vec3 = view.body.position;
    let reach: f32 = (velocity.with_y(0.0).length() * seconds).max(Self::STANDING_DISTANCE);
    let is_reached = |turn: &PathTurn| Self::measure(position, turn.position).length() <= reach;
    let passed: usize = self
      .turns
      .iter()
      .take_while(|turn| turn.landing.is_none() && is_reached(turn))
      .count();

    if let Some(PathTurn {
      landing: Some(landing), ..
    }) = self.turns.get(passed).filter(|turn| is_reached(turn))
    {
      return PathStep {
        passed,
        landing: Some(*landing),
        ..standing(MoveStatus::Moving)
      };
    }

    let Some(next) = self.get_point(passed) else {
      return PathStep {
        passed,
        ..standing(MoveStatus::Moving)
      };
    };
    let is_last: bool = passed == self.turns.len();
    let status: MoveStatus = if is_last && self.is_within_reach(position, next) {
      MoveStatus::Reached
    } else {
      MoveStatus::Moving
    };
    let way: Vec3 = Self::measure(position, next);
    let distance: f32 = way.length();

    if distance <= Self::STANDING_DISTANCE {
      return PathStep {
        passed,
        ..standing(status)
      };
    }

    PathStep {
      way,
      speed_limit: self
        .find_speed_limit(position, passed, settings)
        .min(distance / seconds),
      passed,
      landing: None,
      status,
    }
  }

  /// Returns the highest speed from `position` toward point `next` at which a creature with `settings` can slow down in
  /// time.
  fn find_speed_limit(&self, position: Vec3, next: usize, settings: &LocomotionSettings) -> f32 {
    let acceleration: f32 = settings.acceleration;
    // The creature slows from the goal's speed to none within this, so nothing further matters.
    let horizon: f32 = self.goal.speed * self.goal.speed / (2.0 * acceleration);
    let mut limit: f32 = f32::INFINITY;
    let mut from: Vec3 = position;
    let mut ahead: f32 = 0.0;
    let mut point: usize = next;

    while ahead <= horizon
      && let Some(at) = self.get_point(point)
    {
      let end: Vec3 = self.turns.get(point).map_or(at, PathTurn::get_end);
      let way: Vec3 = Self::measure(from, at);
      let after: Option<Vec3> = self.get_point(point + 1).map(|after| Self::measure(end, after));

      ahead += way.length();

      let passing: f32 = match after {
        Some(after) if LocomotionSettings::is_sharp_bend(way, after) => settings.max_walk_speed,
        // The leg after the last turn is not searched yet.
        None if !self.is_complete || self.goal.is_stop => 0.0,
        _ => f32::INFINITY,
      };

      limit = limit.min((passing * passing + 2.0 * acceleration * ahead).sqrt());
      from = end;
      point += 1;
    }

    limit
  }

  /// Starts the way anew from the creature.
  ///
  /// The way is complete when the goal is near and a straight walk there costs nothing more, and failed when none leads
  /// there. Otherwise it requests a leg, keeping its place in the queue. Meanwhile the creature walks the turns held
  /// or, without any, straight toward the goal as far as it gets.
  pub(crate) fn restart(&mut self, view: PathView<'_>, filter: NavigationFilter<'_>) {
    let PathView { mesh, body, tick } = view;
    let (Some(from), Some(end)) = (body.location, self.find_end_ground(mesh)) else {
      self.fail();

      return;
    };

    if !mesh.is_reachable(from.polygon, end.polygon) {
      self.fail();

      return;
    }

    let way: Vec3 = Self::measure(from.position, end.position);
    let share: f32 = (Self::BLIND_DISTANCE / way.length()).min(1.0);

    self.status = MoveStatus::Moving;
    self.is_complete = share >= 1.0 && filter.measure_walk(mesh, from, end.position) == Some(0.0);

    if self.is_complete {
      self.turns.clear();
      self.searched_position = self.goal.position;
      self.leg_request = None;

      return;
    }

    if self.turns.is_empty() {
      let position: Vec3 = mesh.raycast(from, from.position + way * share).location.position;

      if Self::measure(from.position, position).length() >= Self::PROGRESS_DISTANCE {
        self.turns.push(PathTurn {
          position,
          landing: None,
        });
      }
    }

    self.leg_request = Some(LegRequest {
      since: self.leg_request.map_or(tick, |request| request.since),
      is_restart: true,
    });
  }

  /// Fails the walk, as no way leads to the goal.
  fn fail(&mut self) {
    *self = Self::failed(self.goal);
  }

  /// Returns point `index` ahead: a turn, or after the last the goal of a complete way.
  fn get_point(&self, index: usize) -> Option<Vec3> {
    match self.turns.get(index) {
      Some(turn) => Some(turn.position),
      None if index == self.turns.len() && self.is_complete => self.end,
      None => None,
    }
  }

  /// Returns the ground of `mesh` at which the goal is reached.
  pub(crate) fn find_end_ground(&self, mesh: &NavigationMesh) -> Option<NavigationLocation> {
    self.end.and_then(|end| mesh.find_standing(end))
  }

  /// Returns the ground the last turn leads to, or the creature's with none left.
  fn find_last_ground(&self, view: PathView<'_>) -> Option<NavigationLocation> {
    match self.turns.last() {
      Some(turn) => view.mesh.find_standing(turn.get_end()),
      None => view.body.location,
    }
  }

  /// Returns whether the goal is in sight of the last turn, or of the creature with none left.
  fn leads_from_last_turn(&self, view: PathView<'_>) -> bool {
    self
      .find_last_ground(view)
      .zip(self.end)
      .is_some_and(|(from, end)| view.mesh.is_way_clear(from, end))
  }

  /// Returns whether a creature at `position` stands within the goal's acceptance radius of `end`.
  ///
  /// Heights are ignored, since the ground a creature stands on need not touch its goal.
  fn is_within_reach(&self, position: Vec3, end: Vec3) -> bool {
    Self::measure(position, end).length() <= self.goal.acceptance_radius
  }

  /// Returns the offset from `from` to `to` in the level's plane.
  fn measure(from: Vec3, to: Vec3) -> Vec3 {
    Vec3::new(to.x - from.x, 0.0, to.z - from.z)
  }
}
