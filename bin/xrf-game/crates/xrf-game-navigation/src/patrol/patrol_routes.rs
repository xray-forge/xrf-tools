use std::sync::Arc;

use xrf_game_graph::{GamePatrol, GamePatrolLink, GamePatrolPoint};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::formation::formation_context::FormationContext;
use crate::formation::formation_slots::FormationSlots;
use crate::goal::move_goal::MoveGoal;
use crate::goal::move_status::MoveStatus;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::patrol::patrol_change_context::PatrolChangeContext;
use crate::patrol::patrol_context::PatrolContext;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route::PatrolRoute;
use crate::patrol::patrol_route_type::PatrolRouteType;

/// Goal source and game loop system that walks creatures along patrols, one point at a time at their walking
/// speed (`CPatrolPathManager`).
///
/// A creature starts at the nearest point. At each point it reaches it draws the next link by weight, never straight
/// back while another leads on. At a dead end its route type decides whether it turns back or stops. A squad's first
/// member walks the route, and the others follow in formation slots.
///
/// It keeps no state: the routes live in the world's navigation stores.
#[derive(Clone, Copy, Debug)]
pub struct PatrolRoutes;

impl PatrolRoutes {
  /// Random domain of the next point drawn at a fork.
  const NEXT_POINT_DOMAIN: u64 = RandomAddress::domain("navigation.patrol.next_point");

  /// Walks on every follower that reached its point, in id order, and ends the follow of one whose walk ended or
  /// failed.
  ///
  /// Each fork is drawn from the game's seed, the follower and the tick. A follower moved by a stronger source keeps
  /// its route unchanged.
  pub fn step(time: &LoopTime, PatrolContext { patrols, stores, seed }: PatrolContext<'_>) {
    let tick: u64 = time.tick;
    let followers: Vec<ObjectId> = stores.routes.iter().map(|(id, _)| id).collect();
    let mut ended: Vec<ObjectId> = Vec::new();

    for id in followers {
      let Some(route) = stores.routes.get(id) else {
        continue;
      };

      match stores.get_status(id, &route.goal) {
        Some(MoveStatus::Reached) => {}
        Some(MoveStatus::Failed) => {
          ended.push(id);

          continue;
        }
        Some(MoveStatus::Moving) | None => continue,
      }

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
      let next: Option<PatrolRoute> = patrols.get(&route.patrol).and_then(|patrol| {
        let next: u32 = Self::pick_next(patrol, route, &mut random)?;
        let point: &GamePatrolPoint = patrol.get_point(next)?;

        let is_stop: bool = !Self::leads_on(patrol, next, Some(route.point), route.route_type);

        Some(PatrolRoute {
          point: next,
          previous: Some(route.point),
          goal: Self::create_goal(point, route.goal.speed, is_stop),
          ..route.clone()
        })
      });

      match next {
        Some(next) => {
          stores.routes.insert(id, next, tick);
        }
        None => ended.push(id),
      }
    }

    for id in ended {
      stores.routes.remove(id);
    }
  }

  /// Returns the index of `patrol`'s point nearest `position` in a straight line, the first of equals, or `None` for a
  /// patrol without points.
  pub fn find_nearest(patrol: &GamePatrol, position: Vec3) -> Option<u32> {
    let mut nearest: Option<(usize, f32)> = None;

    for (index, point) in patrol.get_points().iter().enumerate() {
      let distance: f32 = point.position.distance_squared(position);

      if nearest.is_none_or(|(_, nearest)| distance < nearest) {
        nearest = Some((index, distance));
      }
    }

    nearest.and_then(|(index, _)| u32::try_from(index).ok())
  }

  /// Returns the point after `route`'s on `patrol`, drawn from `random` by weight among the links that do not lead
  /// back.
  ///
  /// Without such a link, `Continue` takes the first one and `Stop` ends the walk with `None`, as does a point without
  /// links.
  pub fn pick_next(patrol: &GamePatrol, route: &PatrolRoute, random: &mut RandomStream) -> Option<u32> {
    let links: &[GamePatrolLink] = patrol.get_links(route.point);
    let is_onward = |link: &&GamePatrolLink| Some(link.to) != route.previous;
    let total: f32 = links.iter().filter(is_onward).map(|link| link.weight).sum();

    if !Self::leads_on(patrol, route.point, route.previous, route.route_type) {
      return None;
    }

    if !links.iter().any(|link| is_onward(&link)) {
      return links.first().map(|link| link.to);
    }

    // As in X-Ray, takes the first link whose running weight reaches a draw below the total.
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

  /// Starts object `id` following `patrol` under `route_type`, from its nearest point, in place of any follow it had
  /// (`set_patrol_path` in X-Ray).
  ///
  /// A squad's first member, its commander, follows as a lone creature does. The others lose any route they had and
  /// take formation slots behind it in member order.
  ///
  /// # Errors
  ///
  /// Returns the reason it cannot follow, writing nothing.
  pub fn follow(
    id: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolChangeContext<'_>,
  ) -> Result<(), PatrolError> {
    let PatrolChangeContext {
      config,
      patrols,
      stores,
      objects,
      player,
      tick,
    } = context;
    let object: u64 = id.get_raw();

    if !objects.get_records().contains(id) {
      return Err(PatrolError::ObjectNotFound { object });
    }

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
      PatrolChangeContext {
        config,
        patrols,
        stores: &mut *stores,
        objects,
        player,
        tick,
      },
    )?;

    if let Some((_, followers)) = members.split_first() {
      Self::form_up(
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

  /// Starts creature `id` following `patrol` under `route_type` once every check passes, writing nothing otherwise.
  ///
  /// Releases any formation slot it held and drops its path, whose result may be for the very point it starts at.
  fn start(
    id: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolChangeContext<'_>,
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
    let PatrolChangeContext {
      config, stores, tick, ..
    } = context;
    let settings: &LocomotionSettings = config
      .locomotion
      .get(&record.entity)
      .ok_or_else(|| PatrolError::NoSpeed {
        object,
        entity: record.entity.clone(),
      })?;
    let (start, point): (u32, &GamePatrolPoint) = Self::find_nearest(game_patrol, record.position)
      .and_then(|start| Some((start, game_patrol.get_point(start)?)))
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
        goal: Self::create_goal(
          point,
          settings.max_walk_speed,
          !Self::leads_on(game_patrol, start, None, route_type),
        ),
      },
      tick,
    );
    stores.paths.remove(id);

    Ok(())
  }

  /// Returns `patrol`, once it is found to have points, and creature `id`'s record.
  fn find_patrol<'a>(
    context: &PatrolChangeContext<'a>,
    id: ObjectId,
    patrol: &str,
  ) -> Result<(&'a GamePatrol, &'a ObjectRecord), PatrolError> {
    let PatrolChangeContext { patrols, objects, .. } = *context;
    let object: u64 = id.get_raw();
    let game_patrol: &GamePatrol = patrols.get(patrol).ok_or_else(|| PatrolError::PatrolNotFound {
      patrol: String::from(patrol),
    })?;

    if game_patrol.get_points().is_empty() {
      return Err(PatrolError::PatrolEmpty {
        patrol: String::from(patrol),
      });
    }

    let record: &ObjectRecord = objects
      .get_records()
      .get(id)
      .ok_or(PatrolError::ObjectNotFound { object })?;

    Ok((game_patrol, record))
  }

  /// Ends the follow or formation slot of object `id` where it stands; for a squad, its commander's follow and every
  /// slot behind it. One that follows nothing is left as it is.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is neither a creature nor a squad.
  pub fn stop(id: ObjectId, context: PatrolChangeContext<'_>) -> Result<(), PatrolError> {
    let PatrolChangeContext { stores, objects, .. } = context;

    if objects.get_groups().contains(id) {
      if let Some(commander) = objects.get_group_members(id).first().copied() {
        stores.routes.remove(commander);
        FormationSlots::release_followers(stores, commander);
      }

      return Ok(());
    }

    if !objects.get_creatures().contains(id) {
      return Err(PatrolError::NotCreature { object: id.get_raw() });
    }

    stores.routes.remove(id);
    FormationSlots::release(stores, id);

    Ok(())
  }

  /// Hands the walk of `fallen`, which led `squad` and has left it, on to the member that leads the squad now.
  ///
  /// The new commander goes on to the same point at its own walking speed, in place of any walk of its own, and the
  /// others form up behind it as at an order to the squad. The walk ends when nobody is left to lead it, or the new
  /// commander cannot walk. A walk that no member followed in formation was `fallen`'s alone, and ends with it.
  pub fn succeed(fallen: ObjectId, squad: ObjectId, context: FormationContext<'_>, tick: u64) {
    let FormationContext {
      config,
      stores,
      objects,
    } = context;
    let is_squads: bool = stores.slots.iter().any(|(_, slot)| slot.commander == fallen);
    let Some(route) = stores.routes.remove(fallen).filter(|_| is_squads) else {
      return;
    };
    let Some((commander, followers)) = objects.get_group_members(squad).split_first() else {
      return;
    };
    let Some(settings) = objects
      .get_entity(*commander)
      .and_then(|entity| config.locomotion.get(entity))
    else {
      return;
    };

    FormationSlots::release(stores, *commander);
    stores.routes.insert(
      *commander,
      PatrolRoute {
        goal: MoveGoal {
          speed: settings.max_walk_speed,
          ..route.goal
        },
        ..route
      },
      tick,
    );
    stores.paths.remove(*commander);

    Self::form_up(
      *commander,
      followers,
      FormationContext {
        config,
        stores,
        objects,
      },
      tick,
    );
  }

  /// Ends any walk of their own of `followers` and gives them formation slots behind `commander`, in member order.
  fn form_up(commander: ObjectId, followers: &[ObjectId], context: FormationContext<'_>, tick: u64) {
    for follower in followers.iter().copied() {
      context.stores.routes.remove(follower);
    }

    FormationSlots::assign(commander, followers, context, tick);
  }

  /// Returns whether a walk under `route_type` goes on past point `point` of `patrol`, reached from `previous`.
  fn leads_on(patrol: &GamePatrol, point: u32, previous: Option<u32>, route_type: PatrolRouteType) -> bool {
    let links: &[GamePatrolLink] = patrol.get_links(point);

    match route_type {
      PatrolRouteType::Continue => !links.is_empty(),
      PatrolRouteType::Stop => links.iter().any(|link| Some(link.to) != previous),
    }
  }

  /// Creates the goal of walking to `point` at `speed`, stopping there when `is_stop`.
  fn create_goal(point: &GamePatrolPoint, speed: f32, is_stop: bool) -> MoveGoal {
    MoveGoal {
      position: point.position,
      speed,
      acceptance_radius: MoveGoal::ACCEPTANCE_RADIUS,
      is_stop,
    }
  }
}
