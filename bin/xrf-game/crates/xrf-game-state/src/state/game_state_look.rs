use xrf_game_ballistics::BulletTargets;
use xrf_game_inventory::InventoryMut;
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
  /// How far from the eye the crosshair's ray finds what the use key acts on, in metres: X-Ray's actor looks at what
  /// its ray meets nearer than this (`CActor::shedule_Update`'s `RQ.range < 2.0f`).
  pub(crate) const USE_REACH: f32 = 2.0;

  /// How far an item may lie off the view ray and still be taken, in metres (`CActor::PickupModeUpdate_COD`); also the
  /// radius of the ball a holder with no bone shapes, as a box, is met by.
  pub(crate) const RAY_RADIUS: f32 = 1.0;

  /// How far short of an item a solid face may stand and still not hide it, in metres, as an item lies on the face
  /// under it.
  const SIGHT_MARGIN: f32 = 0.1;

  /// What `creature` looks at now from its body's eye, given the holders it may search (`holders`), as X-Ray's actor
  /// finds what its use key acts on. First what the crosshair's ray meets within `USE_REACH`, short of the first solid
  /// face: a holder offered is searched, a body by its posed bone shapes and one without them by a `RAY_RADIUS` ball
  /// round its place, while a creature not offered hides what stands behind it. Else the free-standing takeable item
  /// nearest the ray within pickup reach and `RAY_RADIUS` off it, unless a solid face stands between the eye and it
  /// (`PickupModeUpdate_COD`, `CanPickItem`). Passable faces are seen through. `None` without a body.
  pub(crate) fn find_looked_at(&self, creature: ObjectId, holders: &[GameSearchableHolder]) -> Option<GameLookTarget> {
    let camera: &MovementCamera = self.world.stores.character_bodies.get(creature)?.get_camera();
    let eye: Vec3 = camera.position;
    let forward: Vec3 = camera.get_forward().try_normalize()?;

    if let Some(holder) = self.find_holder_looked_at(creature, eye, forward, holders) {
      return Some(GameLookTarget::Holder(holder));
    }

    self.find_item_looked_at(eye, forward).map(GameLookTarget::Item)
  }

  /// Lends the bodies of the creatures as they stand and lie now to a ray.
  pub(crate) fn lend_bodies(&self) -> GameBulletTargets<'_> {
    GameBulletTargets {
      poser: CreaturePoser {
        bodies: &self.world.stores.bodies,
        motions: &self.world.stores.animation.motions,
        time: self.progress.time.get_loop_time(),
      },
      body_models: self.caches.get_body_models(),
      knockdowns: &self.world.stores.knockdowns,
      fallen_poses: self.caches.get_fallen_poses(),
      objects: &self.world.objects,
    }
  }

  /// Returns whether `record` is of an item section that may be taken.
  fn is_takeable(&self, record: &ObjectRecord) -> bool {
    self
      .static_data
      .items
      .get(&record.section)
      .is_some_and(|item| item.can_take)
  }

  /// The holder of `holders` that the ray from `creature`'s `eye` along unit `forward` meets first, if what it meets
  /// first is one; `creature`'s own body never stands in its way.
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
      .lend_bodies()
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

  /// The free-standing takeable item nearest the ray from `eye` along unit `forward`, within pickup reach and
  /// `RAY_RADIUS` off it, when no solid face hides it; X-Ray tries no other once the nearest is hidden.
  fn find_item_looked_at(&self, eye: Vec3, forward: Vec3) -> Option<ObjectId> {
    let objects: &ObjectRegistry = &self.world.objects;
    let off_ray = |item: ObjectId| -> Option<GameLookCandidate> {
      let record: &ObjectRecord = objects.get_records().get(item)?;
      let offset: Vec3 = record.position - eye;
      let along: f32 = offset.dot(forward);
      let distance: f32 = (offset - forward * along).length();
      let is_near: bool = along >= 0.0 && offset.length() <= InventoryMut::PICKUP_REACH && distance <= Self::RAY_RADIUS;

      (is_near && objects.get_parent(item).is_none() && self.is_takeable(record))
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

  /// How far along `line` from `eye` the first solid face stands; `None` without one, and for a ray the engine refuses
  /// past its range, which then hides nothing.
  fn cast_sight(&self, eye: Vec3, line: Vec3) -> Option<f32> {
    self.level.physics.cast_solid_ray(eye, line).ok().flatten()
  }

  /// How far along the ray from `eye` along unit `forward` it enters the `RAY_RADIUS` ball round `center`, zero from
  /// within it; `None` for a ball it misses or one behind the eye.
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
