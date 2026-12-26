use std::ops::ControlFlow;

use xrf_math::glam::Vec3;

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::tracer::trace_hit::TraceHit;
use crate::triangle::triangle::Triangle;

/// Ray and box queries over a fixed set of triangles, as in the engine's collision database (`CDB`). Each face is named
/// by its index in the given triangles.
///
/// Every ray test is [`Triangle::cross`]. The order a query visits faces in depends on the implementation, but is the
/// same on every run.
pub trait Tracer {
  /// Returns the number of triangles.
  fn get_face_count(&self) -> usize;

  /// Returns a face's corners.
  ///
  /// # Panics
  ///
  /// Panics when the tracer holds no such face.
  fn get_triangle(&self, face: u32) -> Triangle;

  /// Visits every face whose front a ray meets within its range: the engine's ray query under `OPT_CULL` with all
  /// results.
  fn for_each_hit(&self, ray: &Ray, visit: impl FnMut(TraceHit)) {
    self.for_each_hit_facing(ray, Facing::Front, visit);
  }

  /// Visits every face a ray meets within its range from the sides `facing` names: the engine's ray query with all
  /// results, under `OPT_CULL` for [`Facing::Front`] and without it for [`Facing::Both`].
  fn for_each_hit_facing(&self, ray: &Ray, facing: Facing, mut visit: impl FnMut(TraceHit)) {
    self.try_for_each_hit_facing(ray, facing, |hit| {
      visit(hit);
      ControlFlow::Continue(())
    });
  }

  /// Visits as [`Self::for_each_hit_facing`] does until the visitor breaks, in the tracer's order. This suits a query
  /// that one hit can settle, such as a shadow ray.
  fn try_for_each_hit_facing(&self, ray: &Ray, facing: Facing, visit: impl FnMut(TraceHit) -> ControlFlow<()>);

  /// Visits as [`Self::for_each_hit`] does for many rays at once, each hit with its ray's index in `rays`. This is
  /// faster where the rays run close together, such as a set of points' rays toward one light.
  fn for_each_packet_hit(&self, rays: &[Ray], visit: impl FnMut(usize, TraceHit));

  /// Visits every face overlapping or touching the box centred at `center` that reaches `half` along each axis: the
  /// engine's box query under `OPT_FULL_TEST`.
  fn for_each_face_in_box(&self, center: Vec3, half: Vec3, visit: impl FnMut(u32));

  /// Returns the nearest face whose front a ray meets within its range: the engine's ray query under
  /// `OPT_ONLYNEAREST | OPT_CULL`.
  fn get_nearest_hit(&self, ray: &Ray) -> Option<TraceHit>;

  /// Returns whether a ray meets any face within its range, from either side: the engine's ray query under
  /// `OPT_ONLYFIRST`.
  fn is_blocked(&self, ray: &Ray) -> bool;

  /// Returns the face that the line through `point` along `direction` crosses nearest the point, within `reach` either
  /// way and from either side.
  ///
  /// This finds the face a surface lies on, whatever its winding, before a face stacked a little above or below it.
  fn get_face_nearest_along(&self, point: Vec3, direction: Vec3, reach: f32) -> Option<u32>;
}
