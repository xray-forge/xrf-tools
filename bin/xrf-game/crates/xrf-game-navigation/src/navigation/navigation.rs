use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;

use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation_context::NavigationContext;
use crate::state::navigation_stores::NavigationStores;

/// Navigation, a game loop system: turns each online object's move request into a move target for locomotion and
/// reports how the request stands. The path is a straight line to the goal, and a request is reached within its
/// acceptance radius. It keeps no state: goal sources request and abort moves and read their statuses in the world's
/// navigation stores, which a step writes.
#[derive(Clone, Copy, Debug)]
pub struct Navigation;

impl Navigation {
  /// Writes each request's target and status in id order, and drops the targets and statuses of objects with no
  /// request. A request of an object with no place, or of a dead creature, which stays where it fell, fails, and a
  /// failed one stays failed until a new request takes its place. A status or target equal to the one held is left
  /// unwritten, so its row keeps the tick it last changed on.
  pub fn step(time: &LoopTime, NavigationContext { stores, objects }: NavigationContext<'_>) {
    let tick: u64 = time.tick;
    let NavigationStores {
      requests,
      statuses,
      targets,
      ..
    } = stores;
    let unrequested: Vec<ObjectId> = statuses
      .iter()
      .map(|(id, _)| id)
      .chain(targets.iter().map(|(id, _)| id))
      .filter(|id| !requests.contains(*id))
      .collect();

    for id in unrequested {
      statuses.remove(id);
      targets.remove(id);
    }

    for (id, request) in requests.iter() {
      let is_dead: bool = objects
        .get_creatures()
        .get(id)
        .is_some_and(|creature| !creature.is_alive());
      let has_failed: bool = statuses.get(id) == Some(&MoveStatus::Failed);
      let Some(place) = objects.get_place(id).filter(|_| !is_dead && !has_failed) else {
        if !has_failed {
          statuses.insert(id, MoveStatus::Failed, tick);
        }

        targets.remove(id);

        continue;
      };
      let status: MoveStatus = if request.is_reached_at(place.position) {
        MoveStatus::Reached
      } else {
        MoveStatus::Moving
      };
      let target: MoveTarget = MoveTarget {
        position: request.goal,
        speed: request.speed,
        level_vertex: request.level_vertex,
      };

      if statuses.get(id) != Some(&status) {
        statuses.insert(id, status, tick);
      }

      if targets.get(id) != Some(&target) {
        targets.insert(id, target, tick);
      }
    }
  }
}
