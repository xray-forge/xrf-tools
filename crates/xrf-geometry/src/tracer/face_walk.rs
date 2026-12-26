use std::ops::ControlFlow;

use xrf_math::glam::Vec3;

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::tracer::trace_hit::TraceHit;

/// A tree's walk over the faces under the boxes a ray reaches, with the ray queries of [`crate::Tracer`] built on it
/// once for every tree. Each face is tested by [`crate::Triangle::cross`].
pub(crate) trait FaceWalk {
  /// Visits each face `ray` crosses from the sides `facing` names, in the tree's order, until `visit` returns true.
  ///
  /// `visit` may shorten the reach within which boxes are tested; a hit past the shortened reach may still come.
  fn walk(&self, ray: &Ray, facing: Facing, visit: impl FnMut(TraceHit, &mut f32) -> bool);

  /// Visits as [`crate::Tracer::try_for_each_hit_facing`].
  fn walk_hits(&self, ray: &Ray, facing: Facing, mut visit: impl FnMut(TraceHit) -> ControlFlow<()>) {
    self.walk(ray, facing, |hit, _| visit(hit).is_break());
  }

  /// Returns [`crate::Tracer::get_nearest_hit`]: a nearer hit replaces the kept one and shortens the reach.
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

  /// Returns [`crate::Tracer::is_blocked`], ending at the first face met.
  fn walk_is_blocked(&self, ray: &Ray) -> bool {
    let mut is_blocked: bool = false;

    self.walk(ray, Facing::Both, |_, _| {
      is_blocked = true;
      is_blocked
    });

    is_blocked
  }

  /// Returns [`crate::Tracer::get_face_nearest_along`], walking from both ends: a line grazing a face's edge can miss
  /// it from one end and cross it from the other.
  fn walk_face_nearest_along(&self, point: Vec3, direction: Vec3, reach: f32) -> Option<u32> {
    // The face crossed nearest the point, on the line from one end.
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

/// A face a line crosses, with the distance of the crossing from the line's middle.
#[derive(Clone, Copy, Debug)]
struct MiddleCrossing {
  off: f32,
  face: u32,
}
