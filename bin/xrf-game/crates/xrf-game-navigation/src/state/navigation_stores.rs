use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Store};

use crate::formation::formation_slot::FormationSlot;
use crate::give_way::give_way::GiveWay;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::path::path_follower::PathFollower;
use crate::patrol::patrol_route::PatrolRoute;
use crate::planning::path_request::PathRequest;

/// Movement goals and progress of creatures in the game world: a row of each goal source that sends them, and their
/// paths.
///
/// Each source writes only its own rows, and the planner and steering write the paths, which a new follow drops.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct NavigationStores {
  /// Place of each patrol follower on its patrol (`CPatrolPathManager`).
  pub routes: Store<PatrolRoute, Online>,
  /// Place of each formation follower behind its commander.
  pub slots: Store<FormationSlot, Online>,
  /// Creatures standing aside for another.
  pub give_ways: Store<GiveWay, Online>,
  /// Way of each creature to the goal it last walked to, kept while it is held.
  pub paths: Store<PathFollower, Online>,
}

impl NavigationStores {
  /// Returns the status of creature `id`'s walk to `goal` after the last step.
  ///
  /// Returns `None` while it walks to another goal or has not set out, as when a stronger source moves it.
  pub fn get_status(&self, id: ObjectId, goal: &MoveGoal) -> Option<MoveStatus> {
    self
      .paths
      .get(id)
      .filter(|path| path.goal == *goal)
      .map(|path| path.status)
  }

  /// Returns the goal of creature `id`'s strongest source, or `None` for one no source moves.
  ///
  /// Making way comes first, then the formation slot, then the patrol.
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

  /// Removes every row of creature `id`, which died or came back to life.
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

  /// Removes every row of objects released or taken offline, as X-Ray drops a walk when its object goes offline.
  ///
  /// A follower whose commander is gone loses its slot at the next formation step.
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
