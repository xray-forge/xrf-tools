use xrf_collections::HashSet;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;
use crate::crowd::crowd_stance::CrowdStance;
use crate::give_way::give_way::GiveWay;
use crate::give_way::give_way_context::GiveWayContext;
use crate::give_way::way_ahead::WayAhead;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_status::MoveStatus;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_follower::PathFollower;
use crate::state::navigation_stores::NavigationStores;

/// Sends creatures aside for those they block, a goal source and game loop system. One blocked for half a second asks
/// everyone standing on its next metres, and those walking there who come after it in the order of ids, to stand off
/// its way for a while; where one asked has no room, it stands off that one's way itself. Avoidance alone leaves two
/// groups meeting in a doorway jammed.
#[derive(Clone, Copy, Debug)]
pub struct GiveWayPlanner;

impl GiveWayPlanner {
  /// Ticks between two times a creature asks.
  const ASK_INTERVAL: u64 = 10;

  /// Ticks one asked stands aside; one in the way again after them is asked anew.
  const HOLD_TICKS: u64 = 200;

  /// Length in metres of the way kept clear.
  const WAY_LENGTH: f32 = 5.0;

  /// Gap in metres to the way within which a body blocks it.
  const BLOCKING_GAP: f32 = 0.07;

  /// Gap in metres to the way of a place to stand aside.
  const CLEAR_GAP: f32 = 0.1;

  /// Steps from node to node within which a place to stand aside is looked for, 14 m on a shipped map.
  const MOST_STEPS: usize = 20;

  /// Nodes looked at in a tick for places to stand aside: the search that crosses it is the tick's last.
  const SEARCH_BUDGET: usize = 2048;

  /// Ends the rows whose time is over at the tick of `time`, then lets the blocked ask, the longest blocked first.
  pub fn step(time: &LoopTime, context: GiveWayContext<'_>) {
    let tick: u64 = time.tick;
    let ended: Vec<ObjectId> = context
      .stores
      .give_ways
      .iter()
      .filter(|(_, give_way)| give_way.until <= tick)
      .map(|(id, _)| id)
      .collect();

    for id in ended {
      context.stores.give_ways.remove(id);
    }

    let Some(grid) = context.navigation_grid else {
      return;
    };
    let mut blocked: Vec<BlockedCreature> = context
      .stores
      .paths
      .iter()
      .filter(|(id, path)| (tick + id.get_raw()).is_multiple_of(Self::ASK_INTERVAL) && path.is_blocked(tick))
      .filter_map(|(id, path)| {
        Some(BlockedCreature {
          since: path.progress?.since,
          id,
        })
      })
      .collect();

    blocked.sort_unstable();

    let mut search: GiveWaySearch<'_> = GiveWaySearch {
      context,
      grid,
      tick,
      looked_at: 0,
    };

    for BlockedCreature { id, .. } in blocked {
      if search.looked_at >= Self::SEARCH_BUDGET {
        break;
      }

      search.clear_way(id);
    }
  }
}

/// A creature blocked on its way, in the order they ask.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct BlockedCreature {
  since: u64,
  id: ObjectId,
}

/// A place one makes way at or to, and how wide that one is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TakenSpot {
  position: Vec3,
  radius: f32,
}

impl TakenSpot {
  /// Whether a body of `radius` at `position` leaves room for it.
  fn fits(self, position: Vec3, radius: f32) -> bool {
    (self.position - position).with_y(0.0).length() > self.radius + radius
  }
}

/// The places to stand aside looked for in one tick.
struct GiveWaySearch<'a> {
  context: GiveWayContext<'a>,
  grid: &'a NavigationGrid,
  tick: u64,
  /// Nodes looked at so far.
  looked_at: usize,
}

impl GiveWaySearch<'_> {
  /// Asks those on the way of blocked creature `id` to stand aside or, where one has no room, sends it off the way of
  /// the first of them.
  fn clear_way(&mut self, id: ObjectId) {
    let crowd: &Crowd = self.context.crowd;
    let Some((asker, way)) = crowd.get(id).zip(self.find_way(id)) else {
      return;
    };
    let rank: ObjectId = self.find_rank(id);
    // The way may lead down a ledge, so those near it are looked for on the floor of each of its points.
    let mut asked: Vec<&CrowdBody> = way
      .points
      .iter()
      .flat_map(|point| crowd.find_near(*point, GiveWayPlanner::WAY_LENGTH))
      .filter(|body| body.id != id && self.may_ask(rank, body))
      .filter(|body| !way.is_clear_of(body.position, body.radius, GiveWayPlanner::BLOCKING_GAP))
      .collect();

    asked.sort_unstable_by_key(|body| body.id);
    asked.dedup_by_key(|body| body.id);

    let mut cornered: Option<ObjectId> = None;

    for body in asked {
      if !self.send_aside(body, asker, &way, rank) {
        cornered = cornered.or(Some(body.id));
      }
    }

    if let Some(cornered) = cornered
      && let Some((body, way)) = crowd.get(cornered).zip(self.find_way(cornered))
    {
      self.send_aside(asker, body, &way, rank);
    }
  }

  /// Whether one ranked `rank` may ask `body` to stand aside.
  fn may_ask(&self, rank: ObjectId, body: &CrowdBody) -> bool {
    match body.stance {
      CrowdStance::Player => false,
      CrowdStance::Standing => true,
      CrowdStance::Walking | CrowdStance::GivingWay => self.find_rank(body.id) > rank,
    }
  }

  /// Has `body` stand aside of `asker`'s `way` with `rank`; false where it has no room to, or is stuck on its way
  /// there. One that already makes way for a stronger rank keeps to that, and one that does for this rank keeps its
  /// place while that is off the way and it gets on toward it.
  fn send_aside(&mut self, body: &CrowdBody, asker: &CrowdBody, way: &WayAhead, rank: ObjectId) -> bool {
    let tick: u64 = self.tick;
    let until: u64 = tick + GiveWayPlanner::HOLD_TICKS;
    let stores: &mut NavigationStores = self.context.stores;
    let is_stuck: bool = stores.paths.get(body.id).is_some_and(|path| path.is_blocked(tick));

    if let Some(give_way) = stores.give_ways.get(body.id)
      && (give_way.rank < rank
        || give_way.rank == rank
          && !is_stuck
          && way.is_clear_of(give_way.goal.position, body.radius, GiveWayPlanner::CLEAR_GAP))
    {
      stores
        .give_ways
        .update_if_changed(body.id, tick, |give_way: &mut GiveWay| give_way.until = until);

      return !is_stuck;
    }

    let Some(spot) = self.find_spot(body, asker, way, rank) else {
      return false;
    };
    let is_kept: bool = self
      .context
      .stores
      .give_ways
      .get(body.id)
      .is_some_and(|give_way| give_way.goal.level_vertex == Some(spot.level_vertex));
    let give_way: GiveWay = GiveWay {
      goal: MoveGoal {
        position: spot.position,
        level_vertex: Some(spot.level_vertex),
        speed: self.find_speed(body.id, asker.id),
        acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
        is_stop: true,
      },
      until,
      rank: self.find_rank(body.id).min(rank),
    };

    self.context.stores.give_ways.insert(body.id, give_way, tick);

    !(is_stuck && is_kept)
  }

  /// Finds the nearest place for `body` to stand off `way` that it walks to without passing `asker`; `None` with none
  /// near. A place of one ranked after `rank` will do, as that one is asked aside in turn.
  fn find_spot(
    &mut self,
    body: &CrowdBody,
    asker: &CrowdBody,
    way: &WayAhead,
    rank: ObjectId,
  ) -> Option<NavigationLocation> {
    let start: u32 = body.level_vertex?;
    let taken: Vec<TakenSpot> = self.list_taken(body);
    let mut seen: HashSet<u32> = HashSet::from_iter([start]);
    let mut ring: Vec<u32> = vec![start];

    for _ in 0..=GiveWayPlanner::MOST_STEPS {
      let mut next: Vec<u32> = Vec::new();

      for node in ring {
        let location: NavigationLocation = self.grid.get_node_location(node)?;
        let is_past_asker: bool =
          Self::measure(location.position, asker.position) < body.radius + asker.radius && node != start;

        self.looked_at += 1;

        if is_past_asker {
          continue;
        }

        if way.is_clear_of(location.position, body.radius, GiveWayPlanner::CLEAR_GAP)
          && taken.iter().all(|spot| spot.fits(location.position, body.radius))
          && self.is_free(location.position, body, rank)
        {
          return Some(location);
        }

        next.extend(
          self
            .grid
            .get_links(node)
            .into_iter()
            .flatten()
            .filter(|link| seen.insert(*link)),
        );
      }

      ring = next;
    }

    None
  }

  /// Lists the places within `body`'s search that others stand aside at or are on their way to.
  fn list_taken(&self, body: &CrowdBody) -> Vec<TakenSpot> {
    let GiveWayContext { crowd, stores, .. } = &self.context;
    let reach: f32 = GiveWayPlanner::MOST_STEPS as f32 * self.grid.get_cell_size() + body.radius;

    stores
      .give_ways
      .iter()
      .filter(|(id, _)| *id != body.id)
      .filter_map(|(id, give_way)| {
        Some(TakenSpot {
          position: give_way.goal.position,
          radius: crowd.get(id)?.radius,
        })
      })
      .filter(|spot| !spot.fits(body.position, reach))
      .collect()
  }

  /// Whether `body` fits at `position` beside the others, but for those walking ranked after `rank`.
  fn is_free(&self, position: Vec3, body: &CrowdBody, rank: ObjectId) -> bool {
    self
      .context
      .crowd
      .find_beside(position, body.radius, 0.0)
      .all(|other| other.id == body.id || other.stance > CrowdStance::Standing && self.find_rank(other.id) > rank)
  }

  /// Returns the next stretch of creature `id`'s way; `None` for one going nowhere.
  fn find_way(&self, id: ObjectId) -> Option<WayAhead> {
    let body: &CrowdBody = self.context.crowd.get(id)?;
    let path: &PathFollower = self.context.stores.paths.get(id)?;

    (path.status == MoveStatus::Moving).then(|| WayAhead {
      points: path.find_way_ahead(self.grid, body.position, GiveWayPlanner::WAY_LENGTH),
      radius: body.radius,
    })
  }

  /// Returns whose place creature `id` has in the order of who gives way.
  fn find_rank(&self, id: ObjectId) -> ObjectId {
    self
      .context
      .stores
      .give_ways
      .get(id)
      .map_or(id, |give_way| give_way.rank)
  }

  /// Returns the speed creature `id` makes way for `asker` at: as fast as that one goes, from its own walk to its run.
  fn find_speed(&self, id: ObjectId, asker: ObjectId) -> f32 {
    let speed: f32 = self.context.stores.paths.get(asker).map_or(0.0, |path| path.goal.speed);

    self
      .context
      .objects
      .get_records()
      .get(id)
      .and_then(|record| self.context.config.locomotion.get(&record.section))
      .map_or(0.0, |settings| {
        speed.max(settings.max_walk_speed).min(settings.max_run_speed)
      })
  }

  /// Returns the distance in the level's plane.
  fn measure(from: Vec3, to: Vec3) -> f32 {
    (to - from).with_y(0.0).length()
  }
}
