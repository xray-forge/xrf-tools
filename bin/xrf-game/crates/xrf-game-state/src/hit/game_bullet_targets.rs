use std::sync::Arc;

use xrf_game_ballistics::{BodyPart, BodyRayHit, BodySweepHit, BulletTarget, BulletTargets};
use xrf_game_body::{BodyModelCache, BodyRay, CreatureBody, HitBox};
use xrf_game_movement::Knockdown;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::{Mat4, Vec3};

use crate::body::creature_poser::CreaturePoser;
use crate::body::fallen_poses::FallenPoses;

/// Bodies bullets, projectiles and strikes can hit at a tick: every online creature with a body, posed by
/// [`CreaturePoser`] only when a line passes within reach of its bind pose.
pub(crate) struct GameBulletTargets<'a> {
  pub(crate) poser: CreaturePoser<'a>,
  pub(crate) body_models: &'a BodyModelCache,
  pub(crate) knockdowns: &'a Store<Knockdown, Persistent>,
  pub(crate) fallen_poses: &'a FallenPoses,
  pub(crate) objects: &'a ObjectRegistry,
}

impl BulletTargets for GameBulletTargets<'_> {
  fn cast_ray(&self, start: Vec3, line: Vec3, skipped: Option<ObjectId>) -> Vec<BodyRayHit> {
    let Some(ray) = Self::find_ray(start, line) else {
      return Vec::new();
    };

    self
      .find_in_reach(ray, 0.0, skipped)
      .flat_map(|(id, body)| self.cast_creature(id, body, ray))
      .collect()
  }

  fn sweep_sphere(&self, start: Vec3, radius: f32, motion: Vec3, skipped: Option<ObjectId>) -> Option<BodySweepHit> {
    let ray: BodyRay = Self::find_ray(start, motion)?;

    self
      .find_in_reach(ray, radius, skipped)
      .filter_map(|(id, body)| self.read_bones(id, |bones| body.model.sweep_sphere(bones, ray, radius)))
      .map(|(distance, normal)| BodySweepHit { distance, normal })
      .min_by(|hit, other| hit.distance.total_cmp(&other.distance))
  }

  fn list_parts(&self, start: Vec3, radius: f32, skipped: Option<ObjectId>) -> Vec<BodyPart> {
    let point: BodyRay = BodyRay {
      start,
      direction: Vec3::Z,
      range: 0.0,
    };

    self
      .find_in_reach(point, radius, skipped)
      .flat_map(|(id, body)| {
        self.read_bones(id, |bones| {
          body
            .model
            .get_boxes()
            .iter()
            .filter_map(|hit_box| {
              Some(BodyPart {
                target: Self::get_target(id, hit_box),
                center: hit_box.get_center(bones.get(hit_box.bone)?),
              })
            })
            .collect::<Vec<BodyPart>>()
        })
      })
      .collect()
  }
}

impl GameBulletTargets<'_> {
  /// Returns the ray from `start` along `line`, as long as it; `None` for a line without a length.
  fn find_ray(start: Vec3, line: Vec3) -> Option<BodyRay> {
    let range: f32 = line.length();

    (range > 0.0).then(|| BodyRay {
      start,
      direction: line / range,
      range,
    })
  }

  /// Returns the creatures whose bodies may come within `margin` metres of `ray`, in id order, but not `skipped`.
  fn find_in_reach(
    &self,
    ray: BodyRay,
    margin: f32,
    skipped: Option<ObjectId>,
  ) -> impl Iterator<Item = (ObjectId, &CreatureBody)> {
    self.poser.bodies.get_bodies().iter().filter(move |(id, body)| {
      Some(*id) != skipped
        && self
          .objects
          .get_records()
          .get(*id)
          .is_some_and(|record| Self::is_within(ray, record.position, body.model.get_reach() + margin))
    })
  }

  /// Returns whether `ray` passes within `reach` of `center`.
  fn is_within(ray: BodyRay, center: Vec3, reach: f32) -> bool {
    let BodyRay {
      start,
      direction,
      range,
    } = ray;
    let along: f32 = (center - start).dot(direction).clamp(0.0, range);

    (start + direction * along).distance_squared(center) <= reach * reach
  }

  /// Returns what `read` finds in the engine-space bones of creature `id`, as it stands, lies or rises at the tick.
  fn read_bones<T>(&self, id: ObjectId, read: impl FnOnce(&[Mat4]) -> T) -> T {
    let down: Option<&Knockdown> = self.knockdowns.get(id);
    let lying: Option<&Arc<[Mat4]>> = down
      .filter(|down| !down.is_rising())
      .and_then(|_| self.fallen_poses.find(id, self.knockdowns.get_changed_tick(id)));

    match lying {
      Some(bones) => read(bones),
      None => read(&self.poser.find_bones(self.objects, id, down).unwrap_or_default()),
    }
  }

  /// Returns `hit_box` of creature `id` as a target.
  fn get_target(id: ObjectId, hit_box: &HitBox) -> BulletTarget {
    BulletTarget {
      object: id,
      bone: u16::try_from(hit_box.bone).unwrap_or(u16::MAX),
    }
  }

  /// Returns the bone shapes of creature `id` that `ray` hits.
  fn cast_creature(&self, id: ObjectId, body: &CreatureBody, ray: BodyRay) -> Vec<BodyRayHit> {
    self.read_bones(id, |bones| {
      body
        .model
        .cast_ray(bones, ray)
        .into_iter()
        .map(|(index, distance)| {
          let hit_box = &body.model.get_boxes()[index];

          BodyRayHit {
            target: Self::get_target(id, hit_box),
            distance,
            material: self.body_models.find_material(&hit_box.material),
            center: hit_box.get_center(&bones[hit_box.bone]),
          }
        })
        .collect()
    })
  }
}
