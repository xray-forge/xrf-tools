use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord};

use crate::goal::move_source::MoveSource;
use crate::goal::move_status::MoveStatus;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_follower::PathFollower;
use crate::path::path_leg::PathLeg;
use crate::path::path_view::PathView;
use crate::planning::path_context::PathContext;
use crate::planning::path_request::PathRequest;
use crate::search::path_search::PathSearch;

/// Keeps the path of every creature that goes somewhere, a game loop system: it begins one for a new goal, leads it
/// after a goal that moved, checks it now and then, and searches the legs asked for, a set number of nodes a tick. It
/// keeps no state: a path and its wait for a leg are a row of the world's navigation stores, so a game loaded with
/// searches waiting goes on as the one saved.
#[derive(Clone, Copy, Debug)]
pub struct PathPlanner;

impl PathPlanner {
  /// Nodes and regions searches may look past in a tick: the search that crosses it is the tick's last.
  pub const SEARCH_BUDGET: usize = 4096;

  /// Ticks between two checks of a path against the ground, a tenth of the creatures checked each tick.
  const CHECK_INTERVAL: u64 = 10;

  /// Distance in metres from its goal within which a creature looks who stands on it.
  const OCCUPIED_DISTANCE: f32 = 5.0;

  /// Gap in metres left to whoever stands on the goal.
  const ARRIVAL_GAP: f32 = 0.2;

  /// Keeps the path of each creature asked at the tick of `time`, then searches the legs asked for: a stronger source's
  /// first, then the longest waiting, then the lowest id. On a level without a grid every path fails.
  pub fn step(time: &LoopTime, mut context: PathContext<'_>) {
    let tick: u64 = time.tick;
    let requests: &[PathRequest] = context.requests;

    let Some(grid) = context.navigation_grid else {
      for PathRequest { id, goal, .. } in requests {
        if context.paths.get(*id).is_none_or(|path| path.goal != *goal) {
          context.paths.insert(*id, PathFollower::failed(*goal), tick);
        }
      }

      return;
    };

    for request in requests {
      if let Some(place) = context.objects.get_place(request.id) {
        Self::keep(
          &mut context,
          request,
          PathView {
            grid,
            place: &place,
            tick,
          },
        );
      }
    }

    Self::search(&mut context, grid, tick);
  }

  /// Brings the path of `request`'s creature up to its goal, writing its row only where that changes it.
  fn keep(context: &mut PathContext<'_>, request: &PathRequest, view: PathView<'_>) {
    let PathRequest { id, goal, .. } = *request;
    let Some(path) = context.paths.get(id) else {
      context.paths.insert(id, PathFollower::new(goal, view), view.tick);

      return;
    };
    let is_moved: bool = path.goal != goal;
    let is_checked: bool = (view.tick + id.get_raw()).is_multiple_of(Self::CHECK_INTERVAL);

    if !is_moved && !is_checked && !path.needs_leg() {
      return;
    }

    let is_goal_taken: bool = is_checked && Self::is_goal_taken(context, request, view);

    context
      .paths
      .update_if_changed(id, view.tick, |path: &mut PathFollower| {
        if is_moved {
          path.retarget(goal, view);
        }

        if is_checked {
          path.check(view, is_goal_taken);
        }

        path.extend(view.tick);
      });
  }

  /// Whether another creature standing still covers the goal of `request`'s creature, which stands beside it.
  fn is_goal_taken(context: &PathContext<'_>, request: &PathRequest, view: PathView<'_>) -> bool {
    let Some(end) = context
      .paths
      .get(request.id)
      .and_then(|path| path.end)
      .filter(|end| end.position.distance(view.place.position) <= Self::OCCUPIED_DISTANCE)
    else {
      return false;
    };
    let find_settings = |id: ObjectId| -> Option<&LocomotionSettings> {
      let record: &ObjectRecord = context.objects.get_records().get(id)?;

      context.config.locomotion.get(&record.section)
    };
    let Some(settings) = find_settings(request.id) else {
      return false;
    };

    context.objects.get_creatures().iter().any(|(id, _)| {
      let is_standing = |id: ObjectId| {
        context.objects.is_online(id)
          && context.objects.is_alive(id)
          && context
            .paths
            .get(id)
            .is_none_or(|path| path.status != MoveStatus::Moving)
      };

      id != request.id
        && context.objects.get_place(id).is_some_and(|other: ObjectPlace| {
          let to_end: f32 = other.position.distance(end.position);

          to_end <= Self::OCCUPIED_DISTANCE
            && is_standing(id)
            && find_settings(id).is_some_and(|other_settings| {
              to_end <= other_settings.radius
                && other.position.distance(view.place.position)
                  <= settings.radius + other_settings.radius + Self::ARRIVAL_GAP
            })
        })
    })
  }

  /// Searches the legs that the asked creatures' paths wait for at `tick` until its budget is spent.
  fn search(context: &mut PathContext<'_>, grid: &NavigationGrid, tick: u64) {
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
        .and_then(|(from, end)| search.find_leg(from, end, NavigationFilter));

      path.take_leg(leg);
    }
  }
}

/// A creature waiting for a leg of its path.
struct QueuedSearch {
  id: ObjectId,
  source: MoveSource,
  since: u64,
}
