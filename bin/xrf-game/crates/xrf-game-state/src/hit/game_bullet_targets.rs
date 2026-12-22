use std::sync::Arc;

use xrf_game_ballistics::{BodyRayHit, BulletTarget, BulletTargets};
use xrf_game_body::{BodyModelCache, BodyRay, CreatureBody};
use xrf_game_movement::Knockdown;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::{Mat4, Vec3};

use crate::body::creature_poser::CreaturePoser;
use crate::body::fallen_poses::FallenPoses;

/// The bodies bullets meet at a tick: every online creature with a body, posed as [`CreaturePoser`] tells, only once a
/// line passes within its bind pose's reach.
pub(crate) struct GameBulletTargets<'a> {
  pub(crate) poser: CreaturePoser<'a>,
  pub(crate) body_models: &'a BodyModelCache,
  pub(crate) knockdowns: &'a Store<Knockdown, Persistent>,
  pub(crate) fallen_poses: &'a FallenPoses,
  pub(crate) objects: &'a ObjectRegistry,
}

impl BulletTargets for GameBulletTargets<'_> {
  fn cast_ray(&self, start: Vec3, line: Vec3, skipped: Option<ObjectId>) -> Vec<BodyRayHit> {
    let range: f32 = line.length();

    if range <= 0.0 {
      return Vec::new();
    }

    let ray: BodyRay = BodyRay {
      start,
      direction: line / range,
      range,
    };
    let mut hits: Vec<BodyRayHit> = Vec::new();

    for (id, body) in self.poser.bodies.get_bodies().iter() {
      if Some(id) == skipped {
        continue;
      }

      let Some(record) = self.objects.get_records().get(id) else {
        continue;
      };

      if !Self::is_within(ray, record.position, body.model.get_reach()) {
        continue;
      }

      hits.extend(self.cast_creature(id, body, ray));
    }

    hits
  }
}

impl GameBulletTargets<'_> {
  /// Whether `ray` passes within `reach` of `center`.
  fn is_within(ray: BodyRay, center: Vec3, reach: f32) -> bool {
    let BodyRay {
      start,
      direction,
      range,
    } = ray;
    let along: f32 = (center - start).dot(direction).clamp(0.0, range);

    (start + direction * along).distance_squared(center) <= reach * reach
  }

  /// The bone shapes of creature `id` the ray meets.
  fn cast_creature(&self, id: ObjectId, body: &CreatureBody, ray: BodyRay) -> Vec<BodyRayHit> {
    let down: Option<&Knockdown> = self.knockdowns.get(id);
    let lying: Option<&Arc<[Mat4]>> = down
      .filter(|down| !down.is_rising())
      .and_then(|_| self.fallen_poses.find(id, self.knockdowns.get_changed_tick(id)));
    let posed: Vec<Mat4> = match lying {
      Some(_) => Vec::new(),
      None => self.poser.find_bones(self.objects, id, down).unwrap_or_default(),
    };
    let bones: &[Mat4] = lying.map_or(&posed, |bones| &**bones);

    body
      .model
      .cast_ray(bones, ray)
      .into_iter()
      .map(|(index, distance)| {
        let hit_box = &body.model.get_boxes()[index];

        BodyRayHit {
          target: BulletTarget {
            object: id,
            bone: u16::try_from(hit_box.bone).unwrap_or(u16::MAX),
          },
          distance,
          material: self.body_models.find_material(&hit_box.material),
          center: hit_box.get_center(&bones[hit_box.bone]),
        }
      })
      .collect()
  }
}
