use std::sync::Arc;
use std::time::Duration;

use xrf_game_animation::{CreatureHitBoxes, CreatureMotion, CreatureMotions};
use xrf_game_ballistics::{BodyRayHit, BulletTarget, BulletTargets};
use xrf_game_navigation::Navigation;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::{Mat4, Vec3};

use crate::hit::game_hit_boxes::GameHitBoxes;

/// The bodies bullets meet at a tick: every online creature with shapes and a motion, its skeleton posed at the motion
/// the loop recorded and stood where it is drawn, its record's place plus its squad's display offset until it
/// navigates. A creature is posed only once a line passes within its bind pose's reach.
pub(crate) struct GameBulletTargets<'a> {
  pub(crate) hit_boxes: &'a GameHitBoxes,
  pub(crate) motions: &'a CreatureMotions,
  pub(crate) objects: &'a ObjectRegistry,
  pub(crate) navigation: &'a Navigation,
  /// The tick and its length the skeletons pose at.
  pub(crate) clock: (u64, Duration),
}

impl BulletTargets for GameBulletTargets<'_> {
  fn cast_ray(&self, (start, line): (Vec3, Vec3), skipped: Option<ObjectId>) -> Vec<BodyRayHit> {
    let range: f32 = line.length();

    if range <= 0.0 {
      return Vec::new();
    }

    let ray: (Vec3, Vec3, f32) = (start, line / range, range);
    let mut hits: Vec<BodyRayHit> = Vec::new();

    for (id, (hit_boxes, offset)) in self.hit_boxes.iter() {
      if Some(id) == skipped {
        continue;
      }

      let Some((motion, record)) = self.motions.get_motion(id).zip(self.objects.get_records().get(id)) else {
        continue;
      };
      let position: Vec3 = self.get_position((id, record), *offset);

      if !Self::is_within(ray, (position, hit_boxes.get_reach())) {
        continue;
      }

      hits.extend(self.cast_creature((id, hit_boxes), (motion, (position, record.direction)), ray));
    }

    hits
  }
}

impl GameBulletTargets<'_> {
  /// Where creature `id` stands for a hit: its record's place, and its display offset while nothing navigates it.
  fn get_position(&self, (id, record): (ObjectId, &ObjectRecord), offset: Vec3) -> Vec3 {
    if self.navigation.get_request(id).is_some() {
      record.position
    } else {
      record.position + offset
    }
  }

  /// Whether the line from `start` heading unit `direction`, `range` long, passes within `reach` of `center`.
  fn is_within((start, direction, range): (Vec3, Vec3, f32), (center, reach): (Vec3, f32)) -> bool {
    let along: f32 = (center - start).dot(direction).clamp(0.0, range);

    (start + direction * along).distance_squared(center) <= reach * reach
  }

  /// The bone shapes of creature `id` playing `motion` at `place` the ray meets.
  fn cast_creature(
    &self,
    (id, hit_boxes): (ObjectId, &Arc<CreatureHitBoxes>),
    (motion, place): (&CreatureMotion, (Vec3, Vec3)),
    ray: (Vec3, Vec3, f32),
  ) -> Vec<BodyRayHit> {
    let bones: Vec<Mat4> = hit_boxes.pose(motion, self.clock, place);

    hit_boxes
      .cast_ray(&bones, ray)
      .into_iter()
      .map(|(index, distance)| {
        let hit_box = &hit_boxes.get_boxes()[index];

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
