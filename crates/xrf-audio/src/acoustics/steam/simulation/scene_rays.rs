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

/// A scene mesh answering Steam Audio's ray queries for a custom scene: each ray is turned into the game's space and
/// traced by the mesh's tracer, faces met from either side as Steam Audio's own scene meets them, and faces sound
/// passes through are skipped.
pub(crate) struct SceneRays {
  mesh: AudioSceneMesh,
  /// The mesh's materials as Steam Audio reads them; a hit points at its face's.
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

  /// Rays for a mesh [`AudioSceneMesh::is_valid`] holds, which `TracedScene` checks.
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

  /// Steam Audio's closest hit callback; `user` is the scene's `SceneRays`.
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

  /// Steam Audio's any hit callback; `user` is the scene's `SceneRays`.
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

  /// [`Self::closest_hit`] for `count` rays at once.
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

  /// [`Self::any_hit`] for `count` rays at once.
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

  /// The nearest face sound meets along `ray` between `min` and `max` from its origin, or a miss.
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
      // The space's mirror maps a game face's normal to its Steam Audio face's, whose corners swap.
      normal: IPLVector3 {
        x: normal.x,
        y: normal.y,
        z: -normal.z,
      },
      material: (&raw const self.materials[material as usize]).cast_mut(),
    }
  }

  /// Whether a face sound meets lies along `ray` between `min` and `max` from its origin. A ray whose range is empty
  /// counts as occluded, as Steam Audio asks.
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

  /// The game-space ray from `min` to `max` along a Steam Audio one, whose direction is a unit vector.
  fn get_ray(ray: &IPLRay, min: f32, max: f32) -> Ray {
    let direction: Vec3 = Self::convert_vector(ray.direction);

    Ray::new(Self::convert_vector(ray.origin) + direction * min, direction, max - min)
  }

  /// Steam Audio's space back to the game's: the same `z` flip as `SteamSpace`.
  fn convert_vector(vector: IPLVector3) -> Vec3 {
    Vec3::new(vector.x, vector.y, -vector.z)
  }
}
