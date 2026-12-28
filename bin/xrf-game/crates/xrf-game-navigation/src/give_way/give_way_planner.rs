use xrf_collections::HashSet;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::{NavigationLocation, NavigationMesh, NavigationRaycast};

use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;
use crate::crowd::crowd_stance::CrowdStance;
use crate::give_way::give_way::GiveWay;
use crate::give_way::give_way_context::GiveWayContext;
use crate::give_way::give_way_stats::GiveWayStats;
use crate::give_way::way_ahead::WayAhead;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_status::MoveStatus;
use crate::path::path_follower::PathFollower;
use crate::state::navigation_stores::NavigationStores;

/// Goal source and game loop system that sends creatures aside for those they block.
///
/// A creature blocked for half a second asks those standing on its next metres to stand aside for a while, and those
/// walking there with a higher rank. When one asked has no room, the blocked creature makes way for it instead.
/// Avoidance alone leaves two groups that meet in a doorway jammed.
#[derive(Clone, Copy, Debug)]
pub struct GiveWayPlanner;

impl GiveWayPlanner {
  /// Ticks between two requests of a blocked creature.
  const ASK_INTERVAL: u64 = 10;

  /// Ticks a creature asked stands aside. One in the way again afterwards is asked anew.
  const HOLD_TICKS: u64 = 200;

  /// Metres of the way ahead kept clear.
  const WAY_LENGTH: f32 = 5.0;

  /// Gap in metres to the way within which a body blocks it.
  const BLOCKING_GAP: f32 = 0.07;

  /// Gap in metres to the way of a place to stand aside.
  const CLEAR_GAP: f32 = 0.1;

  /// Metres between two places tried to stand aside.
  const SPACING: f32 = 0.7;

  /// Most steps from place to place, 14 m in all.
  const MOST_STEPS: usize = 20;

  /// Places a tick may visit to find room to stand aside. The search that crosses it is the tick's last.
  const SEARCH_BUDGET: usize = 2048;

  /// Ends the rows whose time is over, then clears the way of the blocked, the longest blocked first. Returns the
  /// counts of the searches.
  pub fn step(time: &LoopTime, context: GiveWayContext<'_>) -> GiveWayStats {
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

    let Some(mesh) = context.navigation_mesh else {
      return GiveWayStats::default();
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
      mesh,
      tick,
      stats: GiveWayStats {
        waiting: blocked.len(),
        ..GiveWayStats::default()
      },
    };

    for BlockedCreature { id, .. } in blocked {
      if search.stats.visited >= Self::SEARCH_BUDGET {
        break;
      }

      search.clear_way(id);
      search.stats.blocked += 1;
      search.stats.waiting -= 1;
    }

    search.stats
  }
}

/// Creature blocked on its way, in the order they ask.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct BlockedCreature {
  since: u64,
  id: ObjectId,
}

/// Place where a creature makes way, and that creature's radius.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TakenSpot {
  position: Vec3,
  radius: f32,
}

impl TakenSpot {
  /// Returns whether a body of `radius` at `position` leaves room for this one.
  fn fits(self, position: Vec3, radius: f32) -> bool {
    (self.position - position).with_y(0.0).length() > self.radius + radius
  }
}

/// Place tried to stand aside, by its steps along x and z from the body asked.
#[derive(Clone, Copy, Debug)]
struct SpotTried {
  column: i32,
  row: i32,
  location: NavigationLocation,
}

impl SpotTried {
  /// Steps to the places beside one.
  const SIDES: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
}

/// Search of one tick for places to stand aside.
struct GiveWaySearch<'a> {
  context: GiveWayContext<'a>,
  mesh: &'a NavigationMesh,
  tick: u64,
  stats: GiveWayStats,
}

impl GiveWaySearch<'_> {
  /// Asks those on the way of blocked creature `id` to stand aside. When some have no room, it makes way for the first
  /// of them.
  fn clear_way(&mut self, id: ObjectId) {
    let crowd: &Crowd = self.context.crowd;
    let Some((asker, way)) = crowd.get(id).zip(self.find_way(id)) else {
      return;
    };
    let rank: ObjectId = self.find_rank(id);
    // The way may lead down a ledge, so bodies are searched on the floor of each of its points.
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

  /// Returns whether a creature ranked `rank` may ask `body` to stand aside.
  fn may_ask(&self, rank: ObjectId, body: &CrowdBody) -> bool {
    match body.stance {
      CrowdStance::Player => false,
      CrowdStance::Standing => true,
      CrowdStance::Walking | CrowdStance::GivingWay => self.find_rank(body.id) > rank,
    }
  }

  /// Makes `body` stand aside of `asker`'s `way` with `rank`, or returns `false` when it has no room to or is stuck on
  /// its way there.
  ///
  /// A body that already makes way for a stronger rank keeps to that. One that does for this rank keeps its place while
  /// that is off the way and the body gets on toward it.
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
      .is_some_and(|give_way| Self::measure(give_way.goal.position, spot) < GiveWayPlanner::SPACING);
    let give_way: GiveWay = GiveWay {
      goal: MoveGoal {
        position: spot,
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

  /// Returns the nearest place where `body` stands off `way`, walked to without passing `asker`, or `None` with none
  /// near.
  ///
  /// Places are tried round the body a step apart, each reached in a straight line from the one before. One taken by a
  /// moving creature ranked after `rank` will do, as that one is asked aside in turn.
  fn find_spot(&mut self, body: &CrowdBody, asker: &CrowdBody, way: &WayAhead, rank: ObjectId) -> Option<Vec3> {
    let start: SpotTried = SpotTried {
      column: 0,
      row: 0,
      location: body.location?,
    };
    let taken: Vec<TakenSpot> = self.list_taken(body);
    let mut seen: HashSet<(i32, i32)> = HashSet::from_iter([(start.column, start.row)]);
    let mut ring: Vec<SpotTried> = vec![start];

    for _ in 0..=GiveWayPlanner::MOST_STEPS {
      let mut next: Vec<SpotTried> = Vec::new();

      for spot in ring {
        let position: Vec3 = spot.location.position;
        let is_past_asker: bool =
          Self::measure(position, asker.position) < body.radius + asker.radius && (spot.column, spot.row) != (0, 0);

        self.stats.visited += 1;

        if is_past_asker {
          continue;
        }

        if way.is_clear_of(position, body.radius, GiveWayPlanner::CLEAR_GAP)
          && taken.iter().all(|taken| taken.fits(position, body.radius))
          && self.is_free(position, body, rank)
        {
          return Some(position);
        }

        for (columns, rows) in SpotTried::SIDES {
          let (column, row): (i32, i32) = (spot.column + columns, spot.row + rows);
          let to: Vec3 = body.position + Vec3::new(column as f32, 0.0, row as f32) * GiveWayPlanner::SPACING;

          if seen.contains(&(column, row)) {
            continue;
          }

          // A place a wall cuts off from here may still be reached from another side.
          if let NavigationRaycast {
            location,
            is_blocked: false,
          } = self.mesh.raycast(spot.location, to)
          {
            seen.insert((column, row));
            next.push(SpotTried { column, row, location });
          }
        }
      }

      ring = next;
    }

    None
  }

  /// Returns the places within `body`'s search where others stand aside or go to.
  fn list_taken(&self, body: &CrowdBody) -> Vec<TakenSpot> {
    let GiveWayContext { crowd, stores, .. } = &self.context;
    let reach: f32 = GiveWayPlanner::MOST_STEPS as f32 * GiveWayPlanner::SPACING + body.radius;
    let widest: f32 = crowd.get_widest_radius();

    stores
      .give_ways
      .iter()
      .filter(|(id, _)| *id != body.id)
      // In a crowd most rows are far off, and finding a radius costs more than this distance.
      .filter(|(_, give_way)| {
        let spot: TakenSpot = TakenSpot {
          position: give_way.goal.position,
          radius: widest,
        };

        !spot.fits(body.position, reach)
      })
      .filter_map(|(id, give_way)| {
        Some(TakenSpot {
          position: give_way.goal.position,
          radius: crowd.get(id)?.radius,
        })
      })
      .filter(|spot| !spot.fits(body.position, reach))
      .collect()
  }

  /// Returns whether `body` fits at `position` beside the others, ignoring moving ones ranked after `rank`.
  fn is_free(&self, position: Vec3, body: &CrowdBody, rank: ObjectId) -> bool {
    self
      .context
      .crowd
      .find_beside(position, body.radius, 0.0)
      .all(|other| other.id == body.id || other.stance > CrowdStance::Standing && self.find_rank(other.id) > rank)
  }

  /// Returns the next stretch of creature `id`'s way, or `None` for one going nowhere.
  fn find_way(&self, id: ObjectId) -> Option<WayAhead> {
    let body: &CrowdBody = self.context.crowd.get(id)?;
    let path: &PathFollower = self.context.stores.paths.get(id)?;

    (path.status == MoveStatus::Moving).then(|| WayAhead {
      points: path.find_way_ahead(body.position, GiveWayPlanner::WAY_LENGTH),
      radius: body.radius,
    })
  }

  /// Returns the creature whose id ranks creature `id`.
  fn find_rank(&self, id: ObjectId) -> ObjectId {
    self
      .context
      .stores
      .give_ways
      .get(id)
      .map_or(id, |give_way| give_way.rank)
  }

  /// Returns the speed at which creature `id` makes way for `asker`: that one's speed, between this one's walk and run.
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
