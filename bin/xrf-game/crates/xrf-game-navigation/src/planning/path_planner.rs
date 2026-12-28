use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::{
  NavigationFilter, NavigationLeg, NavigationLocation, NavigationMesh, NavigationObstacles, NavigationPathSearch,
};

use crate::crowd::crowd_body::CrowdBody;
use crate::crowd::crowd_stance::CrowdStance;
use crate::goal::move_source::MoveSource;
use crate::path::path_follower::PathFollower;
use crate::path::path_view::PathView;
use crate::planning::path_context::PathContext;
use crate::planning::path_planner_stats::PathPlannerStats;
use crate::planning::path_request::PathRequest;

/// Game loop system that keeps the path of every walking creature: starts and retargets it, checks it now and then, and
/// searches the legs requested.
///
/// It keeps no state: paths and their place in the queue are rows of the world's navigation stores, so a loaded game
/// goes on as the saved one.
#[derive(Clone, Copy, Debug)]
pub struct PathPlanner;

impl PathPlanner {
  /// Portals and clusters searches may expand in a tick. The search that crosses it is the tick's last.
  pub const SEARCH_BUDGET: usize = 4096;

  /// Ticks between two checks of a path against the ground. A tenth of the creatures are checked each tick.
  const CHECK_INTERVAL: u64 = 10;

  /// Metres left to a body that stands on the goal.
  const ARRIVAL_GAP: f32 = 0.4;

  /// Keeps the path of each requested creature, then searches the legs requested, until the budget is spent.
  ///
  /// A stronger source's leg goes first, then the longest waiting, then the lowest id. On a level without a mesh every
  /// path fails. Returns the counts of the searches.
  pub fn step(time: &LoopTime, mut context: PathContext<'_>) -> PathPlannerStats {
    let tick: u64 = time.tick;
    let requests: &[PathRequest] = context.requests;

    let Some(mesh) = context.navigation_mesh else {
      for PathRequest { id, goal, .. } in requests {
        if context.paths.get(*id).is_none_or(|path| path.goal != *goal) {
          context.paths.insert(*id, PathFollower::failed(*goal), tick);
        }
      }

      return PathPlannerStats::default();
    };

    if requests.is_empty() {
      return PathPlannerStats::default();
    }

    let obstacles: NavigationObstacles = context.crowd.list_obstacles();
    let planned: PlannedTick<'_> = PlannedTick {
      tick,
      mesh,
      obstacles: &obstacles,
    };

    for request in requests {
      Self::keep(&mut context, request, planned);
    }

    Self::search(&mut context, planned)
  }

  /// Brings the path of `request`'s creature up to its goal, writing its row only when that changes it.
  fn keep(context: &mut PathContext<'_>, request: &PathRequest, planned: PlannedTick<'_>) {
    let PathRequest { id, goal, .. } = *request;
    let Some(body) = context.crowd.get(id) else {
      return;
    };
    let view: PathView<'_> = planned.view(body);
    let filter: NavigationFilter<'_> = planned.create_filter(body);
    let Some(path) = context.paths.get(id) else {
      context
        .paths
        .insert(id, PathFollower::new(goal, view, filter), view.tick);

      return;
    };
    let is_moved: bool = path.goal != goal;
    let is_checked: bool = (view.tick + id.get_raw()).is_multiple_of(Self::CHECK_INTERVAL);
    let is_detour: bool = path.needs_detour(view.tick);

    if !is_moved && !is_checked && !is_detour && !path.needs_leg() {
      return;
    }

    let is_goal_taken: bool = is_checked && Self::is_goal_taken(context, request, body);

    context
      .paths
      .update_if_changed(id, view.tick, |path: &mut PathFollower| {
        if is_moved {
          path.retarget(goal, view, filter);
        }

        if is_checked {
          path.check(view, filter, is_goal_taken);
        }

        if is_detour {
          path.restart(view, filter);
        }

        path.extend(view.tick);
      });
  }

  /// Returns whether another body standing still leaves no room at the goal, which `request`'s creature goes straight
  /// to and is beside.
  fn is_goal_taken(context: &PathContext<'_>, request: &PathRequest, body: &CrowdBody) -> bool {
    let last_stretch: Option<Vec3> = context
      .paths
      .get(request.id)
      .filter(|path| path.is_complete && path.turns.is_empty())
      .and_then(|path| path.end);
    let Some(end) = last_stretch else {
      return false;
    };
    let position: Vec3 = body.position;
    let to_end: f32 = end.distance(position);

    context
      .crowd
      .find_beside(end, body.radius, 0.0)
      .filter(|other| {
        other.id != body.id
          && match other.stance {
            CrowdStance::Standing => true,
            CrowdStance::Player => other.is_still(),
            CrowdStance::Walking | CrowdStance::GivingWay => false,
          }
      })
      .any(|other| to_end.min(other.position.distance(position)) <= body.radius + other.radius + Self::ARRIVAL_GAP)
  }

  /// Searches the requested legs until the tick's budget is spent.
  fn search(context: &mut PathContext<'_>, planned: PlannedTick<'_>) -> PathPlannerStats {
    let PlannedTick { tick, mesh, .. } = planned;
    let mut queue: Vec<QueuedSearch> = context
      .requests
      .iter()
      .filter_map(|request| {
        Some(QueuedSearch {
          id: request.id,
          source: request.source,
          since: context.paths.get(request.id)?.leg_request?.since,
        })
      })
      .collect();

    if queue.is_empty() {
      return PathPlannerStats::default();
    }

    let queued: usize = queue.len();
    let mut searches: usize = 0;
    let mut search: NavigationPathSearch<'_> = NavigationPathSearch::new(mesh);

    // The requests are in id order, which a stable sort keeps among equals.
    queue.sort_by_key(|queued| (queued.source, queued.since));

    for QueuedSearch { id, .. } in queue {
      if search.get_expanded() >= Self::SEARCH_BUDGET {
        break;
      }

      let (Some(body), Some(mut path)) = (context.crowd.get(id), context.paths.get_mut(id, tick)) else {
        continue;
      };
      let from: Option<NavigationLocation> = path.find_leg_start(planned.view(body));
      let leg: Option<NavigationLeg> = from
        .zip(path.find_end_ground(mesh))
        .and_then(|(from, end)| search.find_leg(from, end, planned.create_filter(body)));

      path.take_leg(leg);
      searches += 1;
    }

    PathPlannerStats {
      searches,
      expanded: search.get_expanded(),
      waiting: queued - searches,
    }
  }
}

/// Inputs shared by every path planned in a tick.
#[derive(Clone, Copy)]
struct PlannedTick<'a> {
  tick: u64,
  mesh: &'a NavigationMesh,
  /// Bodies that stand still.
  obstacles: &'a NavigationObstacles,
}

impl<'a> PlannedTick<'a> {
  /// Returns what the path of `body` is planned by.
  fn view(self, body: &'a CrowdBody) -> PathView<'a> {
    PathView {
      mesh: self.mesh,
      body,
      tick: self.tick,
    }
  }

  /// Creates the costs of crossing the mesh for `body`.
  fn create_filter(self, body: &CrowdBody) -> NavigationFilter<'a> {
    NavigationFilter {
      radius: body.radius,
      obstacles: self.obstacles,
    }
  }
}

/// Creature waiting for a leg of its path.
struct QueuedSearch {
  id: ObjectId,
  source: MoveSource,
  since: u64,
}
