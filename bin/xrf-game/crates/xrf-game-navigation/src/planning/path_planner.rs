use xrf_collections::HashSet;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_stance::CrowdStance;
use crate::goal::move_source::MoveSource;
use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_follower::PathFollower;
use crate::path::path_leg::PathLeg;
use crate::path::path_view::PathView;
use crate::planning::path_context::PathContext;
use crate::planning::path_planner_stats::PathPlannerStats;
use crate::planning::path_request::PathRequest;
use crate::search::path_search::PathSearch;

/// Game loop system that keeps the path of every walking creature: starts and retargets it, checks it now and then, and
/// searches the legs requested.
///
/// It keeps no state: paths and their place in the queue are rows of the world's navigation stores, so a loaded game
/// goes on as the saved one.
#[derive(Clone, Copy, Debug)]
pub struct PathPlanner;

impl PathPlanner {
  /// Nodes and regions searches may expand in a tick. The search that crosses it is the tick's last.
  pub const SEARCH_BUDGET: usize = 4096;

  /// Ticks between two checks of a path against the ground. A tenth of the creatures are checked each tick.
  const CHECK_INTERVAL: u64 = 10;

  /// Metres left to a body that stands on the goal.
  const ARRIVAL_GAP: f32 = 0.4;

  /// Keeps the path of each requested creature, then searches the legs requested, until the budget is spent.
  ///
  /// A stronger source's leg goes first, then the longest waiting, then the lowest id. On a level without a grid every
  /// path fails. Returns the counts of the searches.
  pub fn step(time: &LoopTime, mut context: PathContext<'_>) -> PathPlannerStats {
    let tick: u64 = time.tick;
    let requests: &[PathRequest] = context.requests;

    let Some(grid) = context.navigation_grid else {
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

    let occupied: HashSet<u32> = context.crowd.find_occupied_nodes();
    let planned: PlannedTick<'_> = PlannedTick {
      tick,
      grid,
      occupied: &occupied,
    };

    for request in requests {
      Self::keep(&mut context, request, planned);
    }

    Self::search(&mut context, planned)
  }

  /// Brings the path of `request`'s creature up to its goal, writing its row only when that changes it.
  fn keep(context: &mut PathContext<'_>, request: &PathRequest, planned: PlannedTick<'_>) {
    let PathRequest { id, goal, .. } = *request;
    let Some(place) = context.objects.get_place(id) else {
      return;
    };
    let view: PathView<'_> = PathView {
      grid: planned.grid,
      place: &place,
      tick: planned.tick,
    };
    let Some(path) = context.paths.get(id) else {
      let filter: NavigationFilter<'_> = planned.find_filter(context.crowd, id);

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

    let is_goal_taken: bool = is_checked && Self::is_goal_taken(context, request, view);
    let filter: NavigationFilter<'_> = planned.find_filter(context.crowd, id);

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
  fn is_goal_taken(context: &PathContext<'_>, request: &PathRequest, view: PathView<'_>) -> bool {
    let last_stretch: Option<NavigationLocation> = context
      .paths
      .get(request.id)
      .filter(|path| path.is_complete && path.turns.is_empty())
      .and_then(|path| path.end);
    let Some((body, end)) = context.crowd.get(request.id).zip(last_stretch) else {
      return false;
    };
    let position: Vec3 = view.place.position;
    let to_end: f32 = end.position.distance(position);

    context
      .crowd
      .find_beside(end.position, body.radius, 0.0)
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
    let PlannedTick { tick, grid, .. } = planned;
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
    let mut search: PathSearch<'_> = PathSearch::new(grid);

    // The requests are in id order, which a stable sort keeps among equals.
    queue.sort_by_key(|queued| (queued.source, queued.since));

    for QueuedSearch { id, .. } in queue {
      if search.get_expanded() >= Self::SEARCH_BUDGET {
        break;
      }

      let (Some(place), Some(mut path)) = (context.objects.get_place(id), context.paths.get_mut(id, tick)) else {
        continue;
      };
      let from: Option<NavigationLocation> = path.find_leg_start(PathView {
        grid,
        place: &place,
        tick,
      });
      let leg: Option<PathLeg> = from
        .zip(path.end)
        .and_then(|(from, end)| search.find_leg(from, end, planned.find_filter(context.crowd, id)));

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
  grid: &'a NavigationGrid,
  /// Nodes under still bodies.
  occupied: &'a HashSet<u32>,
}

impl<'a> PlannedTick<'a> {
  /// Returns the cost of crossing the map for `id`, by its body in `crowd`.
  fn find_filter(self, crowd: &Crowd, id: ObjectId) -> NavigationFilter<'a> {
    NavigationFilter {
      grid: self.grid,
      occupied: self.occupied,
      radius: crowd.get(id).map_or(0.0, |body| body.radius),
    }
  }
}

/// Creature waiting for a leg of its path.
struct QueuedSearch {
  id: ObjectId,
  source: MoveSource,
  since: u64,
}
