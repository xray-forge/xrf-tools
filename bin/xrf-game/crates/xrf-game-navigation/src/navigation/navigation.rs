use std::convert::Infallible;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectTable, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation_context::NavigationContext;

/// Navigation, a game loop system: turns each online object's move request into a move target for locomotion and
/// reports how the request stands. The path is a straight line to the goal, and a request is reached within its
/// acceptance radius. Goal sources request and abort moves and read their statuses, lent by the game state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Navigation {
  /// Move requests by object, written by goal sources.
  requests: ObjectTable<MoveRequest>,
  /// Status of each request at the last step; none for a request made since.
  statuses: ObjectTable<MoveStatus>,
}

impl Navigation {
  /// Asks to move object `id` as `request` says, replacing any request it had (Unreal `RequestMove`). Its status is
  /// cleared, so the new request is never read as reached before a step judged it.
  pub fn request_move(&mut self, id: ObjectId, request: MoveRequest) {
    self.requests.insert(id, request);
    self.statuses.remove(id);
  }

  /// Drops object `id`'s request and status, leaving it where it stands (Unreal `AbortMove`).
  pub fn abort_move(&mut self, id: ObjectId) {
    self.requests.remove(id);
    self.statuses.remove(id);
  }

  /// Returns object `id`'s request; `None` without one.
  pub fn get_request(&self, id: ObjectId) -> Option<&MoveRequest> {
    self.requests.get(id)
  }

  /// Returns how object `id`'s request stood at the last step; `None` without a request or before a step judged it.
  pub fn get_status(&self, id: ObjectId) -> Option<MoveStatus> {
    self.statuses.get(id).copied()
  }

  pub fn get_requests(&self) -> &ObjectTable<MoveRequest> {
    &self.requests
  }

  pub fn get_statuses(&self) -> &ObjectTable<MoveStatus> {
    &self.statuses
  }

  /// Returns whether an object standing at `place` has reached `request`'s goal, measured in the level's plane: the
  /// object stands on the ground, which a goal placed above or below it need not touch.
  fn judge(place: &ObjectPlace, request: &MoveRequest) -> MoveStatus {
    let offset: Vec3 = place.position - request.goal;

    if offset.x * offset.x + offset.z * offset.z <= request.acceptance_radius * request.acceptance_radius {
      MoveStatus::Reached
    } else {
      MoveStatus::Moving
    }
  }
}

impl StateDigest for Navigation {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { requests, statuses } = self;

    requests.digest(hasher);
    statuses.digest(hasher);
  }
}

impl LoopSystem for Navigation {
  /// No external commands: goal sources request its moves.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = NavigationContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Writes each request's target and status in id order, and drops the targets and statuses of objects with no
  /// request. A request of an object with no place, or of a dead creature, which stays where it fell, fails.
  fn step(&mut self, _: &LoopTime, NavigationContext { objects, locomotion }: NavigationContext<'_>) -> XrfResult<()> {
    let Self { requests, statuses } = self;

    statuses.retain(|id, _| requests.contains(id));
    locomotion.retain_targets(|id| requests.contains(id));

    for (id, request) in requests.iter() {
      let is_dead: bool = objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature| creature.health <= 0.0);
      let Some(place) = objects.get_place(id).filter(|_| !is_dead) else {
        statuses.insert(id, MoveStatus::Failed);
        locomotion.clear_target(id);

        continue;
      };

      statuses.insert(id, Self::judge(&place, request));
      locomotion.set_target(
        id,
        MoveTarget {
          position: request.goal,
          speed: request.speed,
          level_vertex: request.level_vertex,
        },
      );
    }

    Ok(())
  }

  /// Drops the rows of objects released or taken offline, as X-Ray drops a walk when its object goes offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { requests, statuses } = self;

    requests.forget_offline(lifecycle);
    requests.forget(lifecycle);
    statuses.forget_offline(lifecycle);
    statuses.forget(lifecycle);
  }
}
