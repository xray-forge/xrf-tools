use std::ops::ControlFlow;

use xrf_math::glam::Vec3;

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::tracer::trace_hit::TraceHit;

/// A tracer's walk over the faces under the boxes a ray reaches, and the ray queries of [`crate::Tracer`] answered
/// from it alike for every tree: each face tested as [`crate::Triangle::cross`] tests it, the nearest hit narrowing the
/// reach the walk tests boxes within.
pub(crate) trait FaceWalk {
  /// Visits each face `ray` crosses from the sides `facing` names, under a box the ray reaches within a reach the
  /// visitor may shorten, in the tree's order, until the visitor returns true. A hit past the shortened reach may come.
  fn walk(&self, ray: &Ray, facing: Facing, visit: impl FnMut(TraceHit, &mut f32) -> bool);

  /// [`crate::Tracer::try_for_each_hit_facing`].
  fn walk_hits(&self, ray: &Ray, facing: Facing, mut visit: impl FnMut(TraceHit) -> ControlFlow<()>) {
    self.walk(ray, facing, |hit, _| visit(hit).is_break());
  }

  /// [`crate::Tracer::get_nearest_hit`]: a nearer hit replaces the kept one and shortens the reach.
  fn walk_nearest_hit(&self, ray: &Ray) -> Option<TraceHit> {
    let mut nearest: Option<TraceHit> = None;

    self.walk(ray, Facing::Front, |hit, reach| {
      if nearest.is_none_or(|best| hit.distance < best.distance) {
        nearest = Some(hit);
        *reach = hit.distance;
      }

      false
    });

    nearest
  }

  /// [`crate::Tracer::is_blocked`]: the walk ends at the first face met.
  fn walk_is_blocked(&self, ray: &Ray) -> bool {
    let mut is_blocked: bool = false;

    self.walk(ray, Facing::Both, |_, _| {
      is_blocked = true;
      is_blocked
    });

    is_blocked
  }

  /// [`crate::Tracer::get_face_nearest_along`], walked from both ends: a line grazing a face's edge can miss it from
  /// one end and cross it from the other.
  fn walk_face_nearest_along(&self, point: Vec3, direction: Vec3, reach: f32) -> Option<u32> {
    // The face the line from the far end crosses nearest the point, by how far off it.
    let nearest_to_middle = |along: Vec3| {
      let ray: Ray = Ray::new(point - along * reach, along, reach * 2.0);
      let mut nearest: Option<MiddleCrossing> = None;

      self.walk(&ray, Facing::Both, |hit, _| {
        let off: f32 = (hit.distance - reach).abs();

        if nearest.is_none_or(|best| off < best.off) {
          nearest = Some(MiddleCrossing { off, face: hit.face });
        }

        false
      });

      nearest
    };

    [direction, -direction]
      .into_iter()
      .filter_map(nearest_to_middle)
      .min_by(|first, second| first.off.total_cmp(&second.off))
      .map(|middle| middle.face)
  }
}

/// A face a line crosses, by how far its crossing lies off the line's middle.
#[derive(Clone, Copy, Debug)]
struct MiddleCrossing {
  off: f32,
  face: u32,
}
