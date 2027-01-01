use xrf_game_ballistics::BulletTargets;
use xrf_game_inventory::InventoryMut;
use xrf_game_loop::LoopTime;
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::state::game_look_candidate::GameLookCandidate;
use crate::state::game_look_target::GameLookTarget;
use crate::state::game_searchable_holder::GameSearchableHolder;
use crate::state::game_state::GameState;

impl GameState {
  /// Reach of the use key along the crosshair's ray, in metres (`RQ.range < 2.0f` in `CActor::shedule_Update`).
  pub(crate) const USE_REACH: f32 = 2.0;

  /// Largest distance of a takeable item from the view ray, in metres (`CActor::PickupModeUpdate_COD`). Also the radius
  /// of the ball that represents a holder without bone shapes, such as a box.
  pub(crate) const RAY_RADIUS: f32 = 1.0;

  /// Distance in metres a solid face may be in front of an item without hiding it, because an item lies on the face
  /// under it.
  const SIGHT_MARGIN: f32 = 0.1;

  /// Returns what `creature` looks at from its body's eye, as X-Ray's actor finds the target of its use key; `None`
  /// without a body.
  ///
  /// The first target is one of `holders` met by the crosshair's ray within `USE_REACH` and before any solid face: a
  /// body by its posed bone shapes, others by a ball of `RAY_RADIUS`. A creature not in `holders` hides what is behind
  /// it.
  ///
  /// Otherwise it is the free-standing takeable item nearest the ray, within pickup reach and `RAY_RADIUS`, unless a
  /// solid face hides it (`PickupModeUpdate_COD`, `CanPickItem`). A projectile, such as a grenade about to explode, is
  /// no such item. Passable faces hide nothing.
  pub(crate) fn find_looked_at(&self, creature: ObjectId, holders: &[GameSearchableHolder]) -> Option<GameLookTarget> {
    let camera: &MovementCamera = self.world.stores.character_bodies.get(creature)?.get_camera();
    let eye: Vec3 = camera.position;
    let forward: Vec3 = camera.get_forward().try_normalize()?;

    if let Some(holder) = self.find_holder_looked_at(creature, eye, forward, holders) {
      return Some(GameLookTarget::Holder(holder));
    }

    self.find_item_looked_at(eye, forward).map(GameLookTarget::Item)
  }

  /// Returns the creatures' bodies as they stand or lie at `time`, as targets.
  ///
  /// The steps that also change a store of the world lend the same parts one by one.
  pub(crate) fn lend_bodies(&self, time: LoopTime) -> GameBulletTargets<'_> {
    GameBulletTargets {
      poser: CreaturePoser {
        bodies: &self.world.stores.bodies,
        motions: &self.world.stores.animation.motions,
        time,
      },
      body_models: self.caches.get_body_models(),
      knockdowns: &self.world.stores.knockdowns,
      fallen_poses: self.caches.get_fallen_poses(),
      objects: &self.world.objects,
    }
  }

  /// Returns whether the entity of `record` is a takeable item.
  fn is_takeable(&self, record: &ObjectRecord) -> bool {
    self
      .static_data
      .items
      .get(&record.entity)
      .is_some_and(|item| item.can_take)
  }

  /// Returns the holder the ray from the `eye` of `creature` along unit `forward` meets first, if the first thing met
  /// is one of `holders`. The creature's own body is ignored.
  fn find_holder_looked_at(
    &self,
    creature: ObjectId,
    eye: Vec3,
    forward: Vec3,
    holders: &[GameSearchableHolder],
  ) -> Option<ObjectId> {
    let wall: f32 = self
      .cast_sight(eye, forward * Self::USE_REACH)
      .unwrap_or(Self::USE_REACH);
    let bodies = self
      .lend_bodies(self.progress.time.get_loop_time())
      .cast_ray(eye, forward * wall, Some(creature))
      .into_iter()
      .map(|hit| GameLookCandidate {
        object: hit.target.object,
        distance: hit.distance,
      });
    let balls = holders
      .iter()
      .filter(|offered| self.world.stores.bodies.get(offered.holder).is_none())
      .filter_map(|offered| {
        let distance: f32 = Self::meet_ball(eye, forward, offered.position)?;

        (distance <= wall).then_some(GameLookCandidate {
          object: offered.holder,
          distance,
        })
      });
    let met: ObjectId = GameLookCandidate::find_nearest(bodies.chain(balls))?;

    holders.iter().any(|offered| offered.holder == met).then_some(met)
  }

  /// Returns the free-standing takeable item nearest the ray from `eye` along unit `forward`, unless a solid face hides
  /// it. As in X-Ray, a hidden nearest item is not replaced by the next one.
  fn find_item_looked_at(&self, eye: Vec3, forward: Vec3) -> Option<ObjectId> {
    let objects: &ObjectRegistry = &self.world.objects;
    let off_ray = |item: ObjectId| -> Option<GameLookCandidate> {
      let record: &ObjectRecord = objects.get_records().get(item)?;
      let offset: Vec3 = record.position - eye;
      let along: f32 = offset.dot(forward);
      let distance: f32 = (offset - forward * along).length();
      let is_near: bool = along >= 0.0 && offset.length() <= InventoryMut::PICKUP_REACH && distance <= Self::RAY_RADIUS;

      (is_near
        && objects.get_parent(item).is_none()
        && self.is_takeable(record)
        && !self.world.stores.projectiles.contains(item))
      .then_some(GameLookCandidate { object: item, distance })
    };
    let nearest: ObjectId =
      GameLookCandidate::find_nearest(objects.get_online().iter().filter_map(|(id, _)| off_ray(id)))?;
    let position: Vec3 = objects.get_records().get(nearest)?.position;
    let line: Vec3 = position - eye;
    let range: f32 = line.length();
    let is_hidden: bool = range > Self::SIGHT_MARGIN
      && self
        .cast_sight(eye, line)
        .is_some_and(|met| met < range - Self::SIGHT_MARGIN);

    (!is_hidden).then_some(nearest)
  }

  /// Returns the distance along `line` from `eye` to the first solid face. `None` without one, and for a ray the
  /// physics refuses as too long, which then hides nothing.
  fn cast_sight(&self, eye: Vec3, line: Vec3) -> Option<f32> {
    self.level.physics.cast_solid_ray(eye, line).ok().flatten()
  }

  /// Returns the distance along unit `forward` from `eye` to the `RAY_RADIUS` ball round `center`, zero from inside it;
  /// `None` for a ball missed or behind the eye.
  fn meet_ball(eye: Vec3, forward: Vec3, center: Vec3) -> Option<f32> {
    let offset: Vec3 = center - eye;
    let along: f32 = offset.dot(forward);
    let off_squared: f32 = offset.length_squared() - along * along;
    let radius_squared: f32 = Self::RAY_RADIUS * Self::RAY_RADIUS;

    if off_squared > radius_squared || (along < 0.0 && offset.length_squared() > radius_squared) {
      return None;
    }

    Some((along - (radius_squared - off_squared).sqrt()).max(0.0))
  }
}
