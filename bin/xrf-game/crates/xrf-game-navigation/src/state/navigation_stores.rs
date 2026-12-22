use xrf_game_archive::Archived;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_world::{Online, Store};

use crate::formation::formation_slot::FormationSlot;
use crate::navigation::move_goal::MoveGoal;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::path_follower::PathFollower;
use crate::patrol::patrol_route::PatrolRoute;

/// Creatures' movement goals and progress in the game world: the rows of each goal source, a patrol follower's route
/// and a formation follower's slot, which hold where they send it, and each moving creature's path to the goal it walks
/// to. Only a source writes its row and only steering a path, so none overwrites another's.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct NavigationStores {
  /// Each patrol follower's place on its patrol. xray16: `CPatrolPathManager`.
  pub routes: Store<PatrolRoute, Online>,
  /// Each formation follower's place behind its commander.
  pub slots: Store<FormationSlot, Online>,
  /// Each creature's way to the goal it last walked to, kept while it is held.
  pub paths: Store<PathFollower, Online>,
}

impl NavigationStores {
  /// Returns how creature `id`'s walk to `goal` stands after the last step; `None` while it walks to another goal or
  /// has not set out, as when a stronger source moves it.
  pub fn get_status(&self, id: ObjectId, goal: &MoveGoal) -> Option<MoveStatus> {
    self
      .paths
      .get(id)
      .filter(|path| path.goal == *goal)
      .map(|path| path.status)
  }

  /// Ends every row of creature `id`, as its death does.
  pub fn end(&mut self, id: ObjectId) {
    let Self { routes, slots, paths } = self;

    routes.remove(id);
    slots.remove(id);
    paths.remove(id);
  }

  /// Forgets every row of objects released or taken offline, as X-Ray drops a walk when its object goes offline. A
  /// follower of a commander gone offline or released loses its slot at the next formation step, which finds the
  /// commander's route gone.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { routes, slots, paths } = self;

    routes.forget(lifecycle);
    slots.forget(lifecycle);
    paths.forget(lifecycle);
  }
}
