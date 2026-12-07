use xrf_game_objects::{ObjectId, ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::formation::formation_slot::FormationSlot;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::patrol::patrol_route::PatrolRoute;

/// Creatures' movement goals and progress in the game world: each patrol follower's route, each formation follower's
/// slot, each object's move request and how it stood at navigation's last step, and the move target locomotion moves
/// it toward. Goal sources write the requests, navigation the statuses and targets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavigationStores {
  /// Each patrol follower's place on its patrol. xray16: `CPatrolPathManager`.
  pub routes: Store<PatrolRoute>,
  /// Each formation follower's place behind its commander.
  pub slots: Store<FormationSlot>,
  /// Move requests by object, written by goal sources.
  pub requests: Store<MoveRequest>,
  /// Status of each request at navigation's last step; none for a request made since.
  pub statuses: Store<MoveStatus>,
  /// Move targets by object, set by navigation.
  pub targets: Store<MoveTarget>,
}

impl NavigationStores {
  /// Asks to move object `id` as `request` says at `tick`, replacing any request it had (Unreal `RequestMove`). Its
  /// status is cleared, so the new request is never read as reached before a step judged it.
  pub fn request_move(&mut self, id: ObjectId, request: MoveRequest, tick: u64) {
    self.requests.insert(id, request, tick);
    self.statuses.remove(id);
  }

  /// Drops object `id`'s request and status, leaving it where it stands (Unreal `AbortMove`).
  pub fn abort_move(&mut self, id: ObjectId) {
    self.requests.remove(id);
    self.statuses.remove(id);
  }

  /// Forgets every row of objects released or taken offline, as X-Ray drops a walk when its object goes offline. A
  /// follower of a commander gone offline or released loses its slot at the next formation step, which finds the
  /// commander's request gone.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      routes,
      slots,
      requests,
      statuses,
      targets,
    } = self;

    routes.forget_offline(lifecycle);
    routes.forget(lifecycle);
    slots.forget_offline(lifecycle);
    slots.forget(lifecycle);
    requests.forget_offline(lifecycle);
    requests.forget(lifecycle);
    statuses.forget_offline(lifecycle);
    statuses.forget(lifecycle);
    targets.forget_offline(lifecycle);
    targets.forget(lifecycle);
  }
}

impl StateDigest for NavigationStores {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      routes,
      slots,
      requests,
      statuses,
      targets,
    } = self;

    routes.digest(hasher);
    slots.digest(hasher);
    requests.digest(hasher);
    statuses.digest(hasher);
    targets.digest(hasher);
  }
}
