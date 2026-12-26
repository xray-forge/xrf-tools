#![expect(
  unsafe_code,
  reason = "answers Steam Audio's ray tracing callbacks through the raw pointers it passes them"
)]

use std::ffi::c_void;
use std::ops::ControlFlow;
use std::slice;

use audionimbus_sys::{IPLHit, IPLMaterial, IPLRay, IPLVector3};
use xrf_geometry::{Facing, Ray, TraceHit, Tracer};
use xrf_math::glam::Vec3;

use crate::scene::host::audio_scene_mesh::AudioSceneMesh;

/// Ray queries of a Steam Audio custom scene, traced by the scene mesh's own tracer in the game's space.
///
/// A ray hits a face from either side, as in Steam Audio's own scene, and skips faces that sound passes through.
pub(crate) struct SceneRays {
  mesh: AudioSceneMesh,
  /// Materials of the mesh in Steam Audio's form; a hit points at its face's material.
  materials: Vec<IPLMaterial>,
}

impl SceneRays {
  const MISS: IPLHit = IPLHit {
    distance: f32::INFINITY,
    triangleIndex: -1,
    objectIndex: -1,
    materialIndex: -1,
    normal: IPLVector3 { x: 0.0, y: 0.0, z: 0.0 },
    material: std::ptr::null_mut(),
  };

  /// Creates the rays of a mesh that must pass [`AudioSceneMesh::is_valid`], which `TracedScene` checks.
  pub(crate) fn new(mesh: AudioSceneMesh) -> Self {
    let materials: Vec<IPLMaterial> = mesh
      .materials
      .iter()
      .map(|material| IPLMaterial {
        absorption: material.absorption,
        scattering: material.scattering,
        transmission: material.transmission,
      })
      .collect();

    Self { mesh, materials }
  }

  /// Closest-hit callback of Steam Audio; `user` is the scene's `SceneRays`.
  pub(crate) unsafe extern "C" fn closest_hit(
    ray: *const IPLRay,
    min: f32,
    max: f32,
    hit: *mut IPLHit,
    user: *mut c_void,
  ) {
    // SAFETY: Steam Audio passes the scene's user data, a `SceneRays` the scene outlives, a ray and a hit to write.
    unsafe { hit.write((*user.cast::<Self>()).get_closest_hit(&*ray, min, max)) }
  }

  /// Any-hit callback of Steam Audio; `user` is the scene's `SceneRays`.
  pub(crate) unsafe extern "C" fn any_hit(
    ray: *const IPLRay,
    min: f32,
    max: f32,
    occluded: *mut u8,
    user: *mut c_void,
  ) {
    // SAFETY: as in `closest_hit`, with an answer to write.
    unsafe { occluded.write(u8::from((*user.cast::<Self>()).is_occluded(&*ray, min, max))) }
  }

  /// Batched form of [`Self::closest_hit`] for `count` rays.
  pub(crate) unsafe extern "C" fn batched_closest_hit(
    count: i32,
    rays: *const IPLRay,
    mins: *const f32,
    maxes: *const f32,
    hits: *mut IPLHit,
    user: *mut c_void,
  ) {
    let count: usize = usize::try_from(count).unwrap_or(0);

    // Steam Audio hands an empty batch over with null arrays, which no slice may hold.
    if count == 0 || hits.is_null() {
      return;
    }

    // SAFETY: Steam Audio passes `count` rays, ranges and hits to write, and the scene's user data.
    let (this, rays, mins, maxes, hits) = unsafe {
      (
        &*user.cast::<Self>(),
        slice::from_raw_parts(rays, count),
        slice::from_raw_parts(mins, count),
        slice::from_raw_parts(maxes, count),
        slice::from_raw_parts_mut(hits, count),
      )
    };

    for (index, hit) in hits.iter_mut().enumerate() {
      *hit = this.get_closest_hit(&rays[index], mins[index], maxes[index]);
    }
  }

  /// Batched form of [`Self::any_hit`] for `count` rays.
  pub(crate) unsafe extern "C" fn batched_any_hit(
    count: i32,
    rays: *const IPLRay,
    mins: *const f32,
    maxes: *const f32,
    occluded: *mut u8,
    user: *mut c_void,
  ) {
    let count: usize = usize::try_from(count).unwrap_or(0);

    // As in `batched_closest_hit`.
    if count == 0 || occluded.is_null() {
      return;
    }

    // SAFETY: as in `batched_closest_hit`, with answers to write.
    let (this, rays, mins, maxes, occluded) = unsafe {
      (
        &*user.cast::<Self>(),
        slice::from_raw_parts(rays, count),
        slice::from_raw_parts(mins, count),
        slice::from_raw_parts(maxes, count),
        slice::from_raw_parts_mut(occluded, count),
      )
    };

    for (index, answer) in occluded.iter_mut().enumerate() {
      *answer = u8::from(this.is_occluded(&rays[index], mins[index], maxes[index]));
    }
  }

  /// Returns the nearest face that stops sound along `ray`, from `min` to `max` of its origin, or a miss.
  fn get_closest_hit(&self, ray: &IPLRay, min: f32, max: f32) -> IPLHit {
    let mut nearest: Option<TraceHit> = None;

    if min < max {
      self
        .mesh
        .tracer
        .for_each_hit_facing(&Self::get_ray(ray, min, max), Facing::Both, |hit| {
          if self.is_wall(hit.face) && nearest.is_none_or(|best| hit.distance < best.distance) {
            nearest = Some(hit);
          }
        });
    }

    let Some(hit) = nearest else {
      return Self::MISS;
    };
    let material: u32 = self.mesh.face_materials[hit.face as usize];
    let normal: Vec3 = self.mesh.tracer.get_triangle(hit.face).get_normal();

    IPLHit {
      distance: min + hit.distance,
      triangleIndex: i32::try_from(hit.face).unwrap_or(-1),
      objectIndex: 0,
      materialIndex: i32::try_from(material).unwrap_or(-1),
      // Flipping `z` also swaps two corners of a face, so the game face's normal maps to the Steam Audio face's.
      normal: IPLVector3 {
        x: normal.x,
        y: normal.y,
        z: -normal.z,
      },
      material: (&raw const self.materials[material as usize]).cast_mut(),
    }
  }

  /// Returns whether a face that stops sound lies along `ray`, from `min` to `max` of its origin. A ray with an empty
  /// range counts as occluded, as Steam Audio asks.
  fn is_occluded(&self, ray: &IPLRay, min: f32, max: f32) -> bool {
    if max < min {
      return true;
    }

    let mut is_occluded: bool = false;

    self
      .mesh
      .tracer
      .try_for_each_hit_facing(&Self::get_ray(ray, min, max), Facing::Both, |hit| {
        is_occluded = self.is_wall(hit.face);

        if is_occluded {
          ControlFlow::Break(())
        } else {
          ControlFlow::Continue(())
        }
      });

    is_occluded
  }

  fn is_wall(&self, face: u32) -> bool {
    self.mesh.face_materials[face as usize] != AudioSceneMesh::OPEN
  }

  /// Returns the game-space ray from `min` to `max` along a Steam Audio ray, whose direction is a unit vector.
  fn get_ray(ray: &IPLRay, min: f32, max: f32) -> Ray {
    let direction: Vec3 = Self::convert_vector(ray.direction);

    Ray::new(Self::convert_vector(ray.origin) + direction * min, direction, max - min)
  }

  /// Converts a vector from Steam Audio's space to the game's by flipping `z`, as `SteamSpace` does.
  fn convert_vector(vector: IPLVector3) -> Vec3 {
    Vec3::new(vector.x, vector.y, -vector.z)
  }
}
