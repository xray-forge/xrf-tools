use xrf_math::glam::Vec3;
use xrf_math::{EPS_L, EPS_S};

use crate::lighting::sun::sun_cascade_basis::SunCascadeBasis;
use crate::lighting::sun::sun_view_ray::SunViewRay;

/// Initial distance of the engine's search for the point nearest to a side, larger than any real one.
const FAR_BEHIND: f32 = 10_000.0;

/// Depth from the near plane, in widths, over which a cascade always covers the whole view, whatever the engine's
/// placement gives.
const HELD: f32 = 0.25;

/// Margin inside the square for a held point, as a share of the width: the border that sampling needs, and a little
/// more.
const HELD_MARGIN: f32 = 0.03;

/// Placement of a sun cascade by the engine's `compute_caster_model_fixed`, corrected to hold the start of the view.
pub(crate) struct SunCascadePlacement;

impl SunCascadePlacement {
  /// Places the square of a cascade across the light and returns its centre.
  ///
  /// As in the engine, the sides behind the view move up to the start of the view's edges. The square is then moved to
  /// hold the first stretch of the view, and the edges advance to where they leave it, the start of the next cascade.
  pub(crate) fn place(
    center: Vec3,
    look: Vec3,
    rays: &mut [SunViewRay; 4],
    near: &[SunViewRay; 4],
    basis: &SunCascadeBasis,
    width: f32,
  ) -> Vec3 {
    // For a view along the light no side is behind the camera, and the edges stay in place.
    if (1.0 - look.dot(basis.light).abs()).abs() < EPS_S {
      return Self::hold(center, look, near, basis, width);
    }

    let aligned: Vec3 = Self::align(center, look, rays, basis, width);
    let held: Vec3 = Self::hold(aligned, look, near, basis, width);

    Self::advance(held, rays, basis, width);

    held
  }

  /// Moves the sides behind the view up to the nearest start of an edge, then back by the share at which an edge leaves
  /// through them.
  fn align(center: Vec3, look: Vec3, rays: &[SunViewRay; 4], basis: &SunCascadeBasis, width: f32) -> Vec3 {
    let half: f32 = width / 2.0;
    // The one or two sides behind the camera; a side counts only past `EPS_L`.
    let behind: Vec<Vec3> = basis
      .sides
      .iter()
      .copied()
      .filter(|side| look.dot(*side) > EPS_L)
      .take(2)
      .collect();
    let mut translation: Vec3 = Vec3::ZERO;

    // Move each side up to the nearest start of an edge.
    for side in &behind {
      let nearest: f32 = rays
        .iter()
        .map(|ray| Self::get_inside(*side, ray.origin, center, half))
        .fold(FAR_BEHIND, f32::min);

      translation += *side * nearest;
    }

    // An edge that leaves through a side moved up pulls that side back by its share.
    let mut push: Vec3 = Vec3::ZERO;

    for normal in &behind {
      let across: Vec3 = normal.cross(look).cross(look);
      let share: f32 = rays
        .iter()
        .map(|ray| ray.direction.dot(*normal))
        .zip(rays.iter())
        .filter(|(along, _)| *along < 0.0)
        .map(|(along, ray)| -along / ray.direction.dot(across))
        .fold(0.0, f32::max);

      if share.abs() >= EPS_S {
        push += *normal * (-normal.dot(translation) * share);
      }
    }

    center + translation + push
  }

  /// Moves the square across the light by the least that holds the view from the near plane to a depth of `HELD`
  /// widths. A slice wider than the square, as in a very wide view, is centred in it.
  fn hold(center: Vec3, look: Vec3, near: &[SunViewRay; 4], basis: &SunCascadeBasis, width: f32) -> Vec3 {
    let along_right: Vec3 = Self::hold_along(center, look, near, basis.right, width);

    Self::hold_along(along_right, look, near, basis.up, width)
  }

  fn hold_along(center: Vec3, look: Vec3, near: &[SunViewRay; 4], axis: Vec3, width: f32) -> Vec3 {
    let reach: f32 = width * HELD;
    let half: f32 = width * (0.5 - HELD_MARGIN);
    let mut least: f32 = f32::INFINITY;
    let mut most: f32 = f32::NEG_INFINITY;

    for ray in near {
      let start: f32 = axis.dot(ray.origin);
      let end: f32 = start + axis.dot(ray.direction) * reach / ray.direction.dot(look);

      least = least.min(start).min(end);
      most = most.max(start).max(end);
    }

    let at: f32 = axis.dot(center);
    let lowest: f32 = most - half;
    let highest: f32 = least + half;
    let held: f32 = if lowest > highest {
      f32::midpoint(least, most)
    } else {
      at.clamp(lowest, highest)
    };

    center + axis * (held - at)
  }

  /// Advances each edge to where it leaves the square, the start of the next cascade.
  fn advance(center: Vec3, rays: &mut [SunViewRay; 4], basis: &SunCascadeBasis, width: f32) {
    let half: f32 = width / 2.0;

    for ray in rays.iter_mut() {
      let mut nearest: f32 = 2.0 * width;

      for normal in basis.sides {
        let along: f32 = normal.dot(ray.direction);
        let mut distance: f32 = width;

        if along <= -0.1 {
          let leave: f32 = -Self::get_inside(normal, ray.origin, center, half) / along;

          distance = if leave > 0.0 || leave.abs() < EPS_S { leave } else { 0.0 };
        }

        // A ray leaves through a plane only past `EPS_L`.
        if distance > EPS_L && distance < nearest {
          nearest = distance;
        }
      }

      ray.origin += ray.direction * nearest;
    }
  }

  /// Returns the distance of the point inside a side of the square, the engine's `classify`.
  fn get_inside(normal: Vec3, point: Vec3, center: Vec3, half: f32) -> f32 {
    normal.dot(point) - normal.dot(center) + half
  }
}
