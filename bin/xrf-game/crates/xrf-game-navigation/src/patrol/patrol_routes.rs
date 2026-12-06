use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_graph::{GameGraph, GamePatrol, GamePatrolLink, GamePatrolPoint, GamePatrols};
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectLifecycle, ObjectRecord, ObjectTable, StateDigest, StateHasher,
};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::formation::formation_context::FormationContext;
use crate::locomotion::locomotion_config::LocomotionConfig;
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
/// formation slots. xray16: `CPatrolPathManager`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatrolRoutes {
  routes: ObjectTable<PatrolRoute>,
  patrols: Arc<GamePatrols>,
  graph: Arc<GameGraph>,
  config: Arc<LocomotionConfig>,
}

impl PatrolRoutes {
  /// Random domain of the next point drawn at a fork.
  const NEXT_POINT_DOMAIN: u64 = RandomAddress::domain("navigation.patrol.next_point");

  /// Creates followers of `patrols`, placed on levels by `graph`, walking at the speeds of `config`.
  pub fn new(patrols: Arc<GamePatrols>, graph: Arc<GameGraph>, config: Arc<LocomotionConfig>) -> Self {
    Self {
      routes: ObjectTable::default(),
      patrols,
      graph,
      config,
    }
  }

  /// Returns each follower's route.
  pub fn get_routes(&self) -> &ObjectTable<PatrolRoute> {
    &self.routes
  }

  /// Returns the patrols it follows.
  pub fn get_patrols(&self) -> &GamePatrols {
    &self.patrols
  }

  /// Returns the game graph placing patrols on levels.
  pub fn get_graph(&self) -> &GameGraph {
    &self.graph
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
    &mut self,
    object: u64,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolCommandContext<'_>,
  ) -> Result<(), PatrolError> {
    let PatrolCommandContext {
      objects,
      player,
      navigation,
      formation,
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

    self.start(
      commander,
      patrol,
      route_type,
      PatrolCommandContext {
        objects,
        player,
        navigation: &mut *navigation,
        formation: &mut *formation,
      },
    )?;

    if let Some((_, followers)) = members.split_first() {
      for follower in followers.iter().copied() {
        if self.routes.remove(follower).is_some() {
          navigation.abort_move(follower);
        }
      }

      formation.assign(commander, followers, FormationContext { objects, navigation });
    }

    Ok(())
  }

  /// Starts creature `id` following `patrol` under `route_type` once every check passes, writing nothing otherwise; a
  /// formation slot it held is released.
  fn start(
    &mut self,
    id: ObjectId,
    patrol: &str,
    route_type: PatrolRouteType,
    context: PatrolCommandContext<'_>,
  ) -> Result<(), PatrolError> {
    let PatrolCommandContext {
      objects,
      navigation,
      formation,
      ..
    } = context;
    let object: u64 = id.get_raw();
    let creature: &ObjectCreature = objects
      .get_creatures()
      .get(id)
      .ok_or(PatrolError::NotCreature { object })?;

    if !objects.is_online(id) {
      return Err(PatrolError::Offline { object });
    }

    if creature.health <= 0.0 {
      return Err(PatrolError::Dead { object });
    }

    if let Some(holder) = objects.get_parent(id) {
      return Err(PatrolError::Held {
        object,
        holder: holder.get_raw(),
      });
    }

    let game_patrol: &GamePatrol = self.patrols.get(patrol).ok_or_else(|| PatrolError::PatrolNotFound {
      patrol: String::from(patrol),
    })?;
    let first: &GamePatrolPoint = game_patrol.points.first().ok_or_else(|| PatrolError::PatrolEmpty {
      patrol: String::from(patrol),
    })?;
    let level: Option<u8> = self.graph.get_vertex(first.game_vertex).map(|vertex| vertex.level);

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
    let settings: &LocomotionSettings = self.config.get(&record.section).ok_or_else(|| PatrolError::NoSpeed {
      object,
      section: record.section.clone(),
    })?;
    let (start, point): (u32, &GamePatrolPoint) = Self::find_nearest(game_patrol, record.position)
      .and_then(|start| Some((start, game_patrol.points.get(usize::try_from(start).ok()?)?)))
      .ok_or_else(|| PatrolError::PatrolEmpty {
        patrol: String::from(patrol),
      })?;

    formation.release(id, navigation);
    self.routes.insert(
      id,
      PatrolRoute {
        patrol: Arc::from(patrol),
        point: start,
        previous: None,
        route_type,
      },
    );
    navigation.request_move(id, Self::create_request(point, settings.max_walk_speed));

    Ok(())
  }

  /// Ends object `object`'s follow or formation slot and its move request; for a squad, its commander's follow and
  /// every slot behind it.
  fn stop(&mut self, object: u64, context: PatrolCommandContext<'_>) -> Result<(), PatrolError> {
    let PatrolCommandContext {
      objects,
      navigation,
      formation,
      ..
    } = context;
    let id: ObjectId = ObjectId::of_raw(object).ok_or(PatrolError::NotFollowing { object })?;

    if objects.get_groups().contains(id) {
      let Some(commander) = objects.get_group_members(id).first().copied() else {
        return Err(PatrolError::NotFollowing { object });
      };
      let is_following: bool = self.routes.remove(commander).is_some();
      let released: usize = formation.release_followers(commander, navigation);

      if !is_following && released == 0 {
        return Err(PatrolError::NotFollowing { object });
      }

      navigation.abort_move(commander);

      return Ok(());
    }

    let is_following: bool = self.routes.remove(id).is_some();

    if !formation.release(id, navigation) && !is_following {
      return Err(PatrolError::NotFollowing { object });
    }

    navigation.abort_move(id);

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

impl StateDigest for PatrolRoutes {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      routes,
      // Read once from the spawn and configs at the game's start and shared, never written during a game.
      patrols: _,
      graph: _,
      config: _,
    } = self;

    routes.digest(hasher);
  }
}

impl LoopSystem for PatrolRoutes {
  type Command = PatrolCommand;
  type Error = PatrolError;
  type CommandContext<'a> = PatrolCommandContext<'a>;
  type Context<'a> = PatrolContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: PatrolCommand, context: PatrolCommandContext<'_>) -> LoopOutcome<PatrolError> {
    let result: Result<(), PatrolError> = match command {
      PatrolCommand::Follow {
        object,
        patrol,
        route_type,
      } => self.follow(object, &patrol, route_type, context),
      PatrolCommand::Stop { object } => self.stop(object, context),
    };

    match result {
      Ok(()) => LoopOutcome::Taken,
      Err(error) => LoopOutcome::Refused(error),
    }
  }

  /// Walks on every follower whose point navigation reached, in id order, each fork drawn from the game's seed, the
  /// follower and the tick; ends the follow of one whose walk ended or failed.
  fn step(&mut self, time: &LoopTime, PatrolContext { seed, navigation }: PatrolContext<'_>) -> XrfResult<()> {
    let Self { routes, patrols, .. } = self;
    let mut ended: Vec<ObjectId> = Vec::new();

    for (id, route) in routes.iter_mut() {
      match navigation.get_status(id) {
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
          step: time.tick,
          ordinal: 0,
        },
      );
      // The walk goes on at the speed it started at.
      let next: Option<(u32, &GamePatrolPoint, f32)> = patrols.get(&route.patrol).and_then(|patrol| {
        let next: u32 = Self::pick_next(patrol, route, &mut random)?;

        Some((
          next,
          patrol.points.get(usize::try_from(next).ok()?)?,
          navigation.get_request(id)?.speed,
        ))
      });
      let Some((next, point, speed)) = next else {
        ended.push(id);

        continue;
      };

      route.previous = Some(route.point);
      route.point = next;
      navigation.request_move(id, Self::create_request(point, speed));
    }

    for id in ended {
      routes.remove(id);
      navigation.abort_move(id);
    }

    Ok(())
  }

  /// Drops the routes of objects released or taken offline, as X-Ray drops a walk when its object goes offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.routes.forget_offline(lifecycle);
    self.routes.forget(lifecycle);
  }
}
