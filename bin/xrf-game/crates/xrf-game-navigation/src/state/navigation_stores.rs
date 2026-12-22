use xrf_game_archive::Archived;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_world::{Online, Store};

use crate::formation::formation_slot::FormationSlot;
use crate::give_way::give_way::GiveWay;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::path::path_follower::PathFollower;
use crate::patrol::patrol_route::PatrolRoute;
use crate::planning::path_request::PathRequest;

/// Creatures' movement goals and progress in the game world: the rows of each goal source, a patrol follower's route, a
/// formation follower's slot and one's making way for another, which hold where they send it, and each moving
/// creature's path to the goal it walks to. Only a source writes its row, and only the planner and steering a path, so
/// none overwrites another's.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct NavigationStores {
  /// Each patrol follower's place on its patrol. xray16: `CPatrolPathManager`.
  pub routes: Store<PatrolRoute, Online>,
  /// Each formation follower's place behind its commander.
  pub slots: Store<FormationSlot, Online>,
  /// Each creature standing aside for another it was in the way of.
  pub give_ways: Store<GiveWay, Online>,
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

  /// Returns where creature `id`'s strongest source sends it: another it makes way for, its formation slot, then its
  /// patrol; `None` for one no source moves.
  pub fn find_request(&self, id: ObjectId) -> Option<PathRequest> {
    let Self {
      routes,
      slots,
      give_ways,
      paths: _,
    } = self;
    let request = |source: MoveSource, goal: MoveGoal| PathRequest { id, source, goal };

    give_ways
      .get(id)
      .map(|give_way| request(MoveSource::GiveWay, give_way.goal))
      .or_else(|| {
        slots
          .get(id)
          .and_then(|slot| slot.goal)
          .map(|goal| request(MoveSource::Formation, goal))
      })
      .or_else(|| routes.get(id).map(|route| request(MoveSource::Patrol, route.goal)))
  }

  /// Ends every row of creature `id`, as its death does.
  pub fn end(&mut self, id: ObjectId) {
    let Self {
      routes,
      slots,
      give_ways,
      paths,
    } = self;

    routes.remove(id);
    slots.remove(id);
    give_ways.remove(id);
    paths.remove(id);
  }

  /// Forgets every row of objects released or taken offline, as X-Ray drops a walk when its object goes offline. A
  /// follower of a commander gone offline or released loses its slot at the next formation step, which finds the
  /// commander's route gone.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      routes,
      slots,
      give_ways,
      paths,
    } = self;

    routes.forget(lifecycle);
    slots.forget(lifecycle);
    give_ways.forget(lifecycle);
    paths.forget(lifecycle);
  }
}
