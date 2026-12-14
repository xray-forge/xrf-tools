use xrf_game_animation::CreatureMotion;
use xrf_game_ballistics::{BodyRayHit, BulletTarget, BulletTargets};
use xrf_game_body::{CreatureBodies, CreatureBody, HitBoxCache, PoseClip, PoseSampler};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::{Mat4, Vec3};

/// The bodies bullets meet at a tick: every online creature with a body, stood at its record's place and posed at the
/// motion the loop recorded, or at its binds without one. A creature is posed only once a line passes within its bind
/// pose's reach.
pub(crate) struct GameBulletTargets<'a> {
  pub(crate) bodies: &'a CreatureBodies,
  pub(crate) hit_boxes: &'a HitBoxCache,
  pub(crate) motions: &'a Store<CreatureMotion, Online>,
  pub(crate) objects: &'a ObjectRegistry,
  /// The tick the skeletons pose at.
  pub(crate) time: LoopTime,
}

impl BulletTargets for GameBulletTargets<'_> {
  fn cast_ray(&self, (start, line): (Vec3, Vec3), skipped: Option<ObjectId>) -> Vec<BodyRayHit> {
    let range: f32 = line.length();

    if range <= 0.0 {
      return Vec::new();
    }

    let ray: (Vec3, Vec3, f32) = (start, line / range, range);
    let mut hits: Vec<BodyRayHit> = Vec::new();

    for (id, body) in self.bodies.get_bodies().iter() {
      if Some(id) == skipped {
        continue;
      }

      let Some(record) = self.objects.get_records().get(id) else {
        continue;
      };

      if !Self::is_within(ray, (record.position, body.hit_boxes.get_reach())) {
        continue;
      }

      hits.extend(self.cast_creature((id, body), record, ray));
    }

    hits
  }
}

impl GameBulletTargets<'_> {
  /// Whether the line from `start` heading unit `direction`, `range` long, passes within `reach` of `center`.
  fn is_within((start, direction, range): (Vec3, Vec3, f32), (center, reach): (Vec3, f32)) -> bool {
    let along: f32 = (center - start).dot(direction).clamp(0.0, range);

    (start + direction * along).distance_squared(center) <= reach * reach
  }

  /// How creature `id` is posed at this tick: its recorded motion's clips and how far it played, its binds without one.
  fn get_sampler(&self, id: ObjectId) -> PoseSampler<'_> {
    let Some(motion): Option<&CreatureMotion> = self.motions.get(id) else {
      return PoseSampler::default();
    };

    PoseSampler {
      clips: motion
        .get_motions()
        .into_iter()
        .map(|(name, fallback)| PoseClip { name, fallback })
        .collect(),
      played: motion.get_played((self.time.tick, self.time.step)),
    }
  }

  /// The bone shapes of creature `id` standing as `record` places it the ray meets.
  fn cast_creature(
    &self,
    (id, body): (ObjectId, &CreatureBody),
    record: &ObjectRecord,
    ray: (Vec3, Vec3, f32),
  ) -> Vec<BodyRayHit> {
    let bones: Vec<Mat4> = body
      .hit_boxes
      .pose(&self.get_sampler(id), (record.position, record.direction));

    body
      .hit_boxes
      .cast_ray(&bones, ray)
      .into_iter()
      .map(|(index, distance)| {
        let hit_box = &body.hit_boxes.get_boxes()[index];

        BodyRayHit {
          target: BulletTarget {
            object: id,
            bone: u16::try_from(hit_box.bone).unwrap_or(u16::MAX),
          },
          distance,
          material: self.hit_boxes.find_material(&hit_box.material),
          center: hit_box.get_center(&bones[index]),
        }
      })
      .collect()
  }
}
