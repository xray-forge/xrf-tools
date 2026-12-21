use std::sync::Arc;

use xrf_game_graph::{GamePatrol, GamePatrolLink, GamePatrolPoint};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slots::FormationSlots;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::navigation::move_request::MoveRequest;
use crate::navigation::move_status::MoveStatus;
use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_command_context::PatrolCommandContext;
use crate::patrol::patrol_context::PatrolContext;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route::PatrolRoute;
use crate::patrol::patrol_route_type::PatrolRouteType;

/// Patrol route followers, a game loop system and a goal source: each following creature walks a spawn patrol from
/// its nearest point, asking navigation to move it to one point at a time at its walking speed. Once a point is
/// reached it walks on by a link drawn by weight, never straight back while another leads on; at a dead end its route
/// type says whether it turns back or stops. A squad's first member walks the route, its other members following in
/// formation slots. It keeps no state: the routes live in the world's navigation stores, the patrols in the game's
/// static data, lent by its contexts. xray16: `CPatrolPathManager`.
#[derive(Clone, Copy, Debug)]
pub struct PatrolRoutes;

impl PatrolRoutes {
  /// Random domain of the next point drawn at a fork.
  const NEXT_POINT_DOMAIN: u64 = RandomAddress::domain("navigation.patrol.next_point");

  /// Takes `command`, writing nothing when it is refused.
  pub fn apply(command: PatrolCommand, context: PatrolCommandContext<'_>) -> Result<(), PatrolError> {
    match command {
      PatrolCommand::Follow {
        object,
        patrol,
        route_type,
      } => Self::follow(object, &patrol, route_type, context),
      PatrolCommand::Stop { object } => Self::stop(object, context),
    }
  }

  /// Walks on every follower whose point navigation reached, in id order, each fork drawn from the game's seed, the
  /// follower and the tick; ends the follow of one whose walk ended or failed.
  pub fn step(time: &LoopTime, PatrolContext { patrols, stores, seed }: PatrolContext<'_>) {
    let tick: u64 = time.tick;
    let followers: Vec<ObjectId> = stores.routes.iter().map(|(id, _)| id).collect();
    let mut ended: Vec<ObjectId> = Vec::new();

    for id in followers {
      match stores.statuses.get(id).copied() {
        Some(MoveStatus::Reached) => {}
        Some(MoveStatus::Failed) => {
          ended.push(id);

          continue;
        }
        Some(MoveStatus::Moving) | None => continue,
      }

      let Some(route) = stores.routes.get(id) else {
        continue;
      };
      let mut random: RandomStream = RandomStream::new(
        seed,
        RandomAddress {
          domain: Self::NEXT_POINT_DOMAIN,
          entity: id.get_raw(),
          step: tick,
          ordinal: 0,
        },
      );
      // The walk goes on at the speed it started at.
      let next: Option<(u32, &GamePatrolPoint, f32)> = patrols.get(&route.patrol).and_then(|patrol| {
        let next: u32 = Self::pick_next(patrol, route, &mut random)?;

        Some((
          next,
          patrol.points.get(usize::try_from(next).ok()?)?,
          stores.requests.get(id)?.speed,
        ))
      });
      let Some((next, point, speed)) = next else {
        ended.push(id);

        continue;
      };

      if let Some(mut route) = stores.routes.get_mut(id, tick) {
        let previous: u32 = route.point;

        route.previous = Some(previous);
        route.point = next;
      }

      stores.request_move(id, Self::create_request(point, speed), tick);
    }

    for id in ended {
      stores.routes.remove(id);
      stores.abort_move(id);
    }
  }

  /// Returns the index of `patrol`'s point nearest `position` by straight distance, the first of equals; `None` for a
  /// patrol of no points.
  pub fn find_nearest(patrol: &GamePatrol, position: Vec3) -> Option<u32> {
    let mut nearest: Option<(usize, f32)> = None;

    for (index, point) in patrol.points.iter().enumerate() {
      let distance: f32 = point.position.distance_squared(position);

      if nearest.is_none_or(|(_, nearest)| distance < nearest) {
        nearest = Some((index, distance));
      }
    }

    nearest.and_then(|(index, _)| u32::try_from(index).ok())
  }

  /// Picks the point after `route`'s on `patrol`: one of its links leading elsewhere than the point before, drawn by
  /// weight from `random`. With none, `Continue` takes the first link, back if that is where it leads, and `Stop` or a
  /// point with no links ends the walk with `None`.
  pub fn pick_next(patrol: &GamePatrol, route: &PatrolRoute, random: &mut RandomStream) -> Option<u32> {
    let links: &[GamePatrolLink] = patrol.get_links(route.point);
    let is_onward = |link: &&GamePatrolLink| Some(link.to) != route.previous;
    let total: f32 = links.iter().filter(is_onward).map(|link| link.weight).sum();

    if !links.iter().any(|link| is_onward(&link)) {
      return match route.route_type {
        PatrolRouteType::Continue => links.first().map(|link| link.to),
        PatrolRouteType::Stop => None,
      };
    }

    // As X-Ray draws it: the first link whose running weight reaches a draw below the total.
    let chosen: f32 = random.next_f32() * total;
    let mut sum: f32 = 0.0;
    let mut last: Option<u32> = None;

    for link in links.iter().filter(is_onward) {
      sum += link.weight;
      last = Some(link.to);

      if sum >= chosen {
        return last;
      }
    }

    last
  }

  /// Starts object `object` following `patrol` under `route_type` once every check passes, writing nothing otherwise.
  /// A squad's first member, its commander, follows as a lone creature does; the other members take formation slots
  /// behind it in member order, dropping any route of their own.
  fn follow(
    object: u64,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolCommandContext<'_>,
  ) -> Result<(), PatrolError> {
    let PatrolCommandContext {
      config,
      patrols,
      graph,
      stores,
      objects,
      player,
      tick,
    } = context;
    let id: ObjectId = ObjectId::of_raw(object)
      .filter(|id| objects.get_records().contains(*id))
      .ok_or(PatrolError::ObjectNotFound { object })?;

    if id == player {
      return Err(PatrolError::Player { object });
    }

    let members: &[ObjectId] = objects.get_group_members(id);
    let commander: ObjectId = if objects.get_groups().contains(id) {
      *members.first().ok_or(PatrolError::EmptySquad { object })?
    } else {
      id
    };

    Self::start(
      commander,
      patrol,
      route_type,
      PatrolCommandContext {
        config,
        patrols,
        graph,
        stores: &mut *stores,
        objects,
        player,
        tick,
      },
    )?;

    if let Some((_, followers)) = members.split_first() {
      for follower in followers.iter().copied() {
        if stores.routes.remove(follower).is_some() {
          stores.abort_move(follower);
        }
      }

      FormationSlots::assign(
        commander,
        followers,
        FormationContext {
          config,
          stores,
          objects,
        },
        tick,
      );
    }

    Ok(())
  }

  /// Starts creature `id` following `patrol` under `route_type` once every check passes, writing nothing otherwise; a
  /// formation slot it held is released.
  fn start(
    id: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolCommandContext<'_>,
  ) -> Result<(), PatrolError> {
    let objects: &ObjectRegistry = context.objects;
    let object: u64 = id.get_raw();
    let creature: &ObjectCreature = objects
      .get_creatures()
      .get(id)
      .ok_or(PatrolError::NotCreature { object })?;

    if !objects.is_online(id) {
      return Err(PatrolError::Offline { object });
    }

    if !creature.is_alive() {
      return Err(PatrolError::Dead { object });
    }

    if let Some(holder) = objects.get_parent(id) {
      return Err(PatrolError::Held {
        object,
        holder: holder.get_raw(),
      });
    }

    let (game_patrol, record): (&GamePatrol, &ObjectRecord) = Self::find_patrol(&context, id, patrol)?;
    let PatrolCommandContext {
      config, stores, tick, ..
    } = context;
    let settings: &LocomotionSettings = config
      .locomotion
      .get(&record.section)
      .ok_or_else(|| PatrolError::NoSpeed {
        object,
        section: record.section.clone(),
      })?;
    let (start, point): (u32, &GamePatrolPoint) = Self::find_nearest(game_patrol, record.position)
      .and_then(|start| Some((start, game_patrol.points.get(usize::try_from(start).ok()?)?)))
      .ok_or_else(|| PatrolError::PatrolEmpty {
        patrol: String::from(patrol),
      })?;

    FormationSlots::release(stores, id);
    stores.routes.insert(
      id,
      PatrolRoute {
        patrol: Arc::from(patrol),
        point: start,
        previous: None,
        route_type,
      },
      tick,
    );
    stores.request_move(id, Self::create_request(point, settings.max_walk_speed), tick);

    Ok(())
  }

  /// Returns `patrol` from `context`'s patrols with creature `id`'s record once the context's graph places the patrol's
  /// points on the creature's level.
  fn find_patrol<'a>(
    context: &PatrolCommandContext<'a>,
    id: ObjectId,
    patrol: &str,
  ) -> Result<(&'a GamePatrol, &'a ObjectRecord), PatrolError> {
    let PatrolCommandContext {
      patrols,
      graph,
      objects,
      ..
    } = *context;
    let object: u64 = id.get_raw();
    let game_patrol: &GamePatrol = patrols.get(patrol).ok_or_else(|| PatrolError::PatrolNotFound {
      patrol: String::from(patrol),
    })?;
    let first: &GamePatrolPoint = game_patrol.points.first().ok_or_else(|| PatrolError::PatrolEmpty {
      patrol: String::from(patrol),
    })?;
    let level: Option<u8> = graph.get_vertex(first.game_vertex).map(|vertex| vertex.level);

    if level.is_none() || level != objects.get_level(id) {
      return Err(PatrolError::OtherLevel {
        object,
        patrol: String::from(patrol),
      });
    }

    let record: &ObjectRecord = objects
      .get_records()
      .get(id)
      .ok_or(PatrolError::ObjectNotFound { object })?;

    Ok((game_patrol, record))
  }

  /// Ends object `object`'s follow or formation slot and its move request; for a squad, its commander's follow and
  /// every slot behind it.
  fn stop(object: u64, context: PatrolCommandContext<'_>) -> Result<(), PatrolError> {
    let PatrolCommandContext { stores, objects, .. } = context;
    let id: ObjectId = ObjectId::of_raw(object).ok_or(PatrolError::NotFollowing { object })?;

    if objects.get_groups().contains(id) {
      let Some(commander) = objects.get_group_members(id).first().copied() else {
        return Err(PatrolError::NotFollowing { object });
      };
      let is_following: bool = stores.routes.remove(commander).is_some();
      let released: usize = FormationSlots::release_followers(stores, commander);

      if !is_following && released == 0 {
        return Err(PatrolError::NotFollowing { object });
      }

      stores.abort_move(commander);

      return Ok(());
    }

    let is_following: bool = stores.routes.remove(id).is_some();

    if !FormationSlots::release(stores, id) && !is_following {
      return Err(PatrolError::NotFollowing { object });
    }

    stores.abort_move(id);

    Ok(())
  }

  /// Creates the request to walk to `point` at `speed`, reached within X-Ray's distance.
  fn create_request(point: &GamePatrolPoint, speed: f32) -> MoveRequest {
    MoveRequest {
      goal: point.position,
      level_vertex: point.level_vertex,
      speed,
      acceptance_radius: MoveRequest::ACCEPTANCE_RADIUS,
    }
  }
}
