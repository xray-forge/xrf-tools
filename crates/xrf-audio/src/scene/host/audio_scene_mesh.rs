use std::sync::Arc;

use xrf_geometry::{BvhTracer, Tracer};

use crate::scene::host::audio_material::AudioMaterial;

/// The faces sound meets, in a ray tracer the host builds and may share, and what each face is made of. The tracer's
/// space is the game's left-handed one: `x` right, `y` up, `z` ahead.
#[derive(Clone)]
pub struct AudioSceneMesh {
  pub tracer: Arc<BvhTracer>,
  /// Each tracer face's material, by index into [`Self::materials`], or [`Self::OPEN`].
  pub face_materials: Vec<u32>,
  pub materials: Vec<AudioMaterial>,
}

impl AudioSceneMesh {
  /// A face sound passes through as if it were not there, such as a bush's.
  pub const OPEN: u32 = u32::MAX;

  /// Whether every tracer face names a material the mesh holds, or none.
  pub fn is_valid(&self) -> bool {
    self.face_materials.len() == self.tracer.get_face_count()
      && self
        .face_materials
        .iter()
        .all(|index| *index == Self::OPEN || (*index as usize) < self.materials.len())
  }

  /// How many faces sound meets.
  pub fn get_wall_count(&self) -> usize {
    self.face_materials.iter().filter(|index| **index != Self::OPEN).count()
  }
}

impl Default for AudioSceneMesh {
  /// No faces: sound meets nothing.
  fn default() -> Self {
    Self {
      tracer: Arc::new(BvhTracer::of_triangles(Vec::new())),
      face_materials: Vec::new(),
      materials: Vec::new(),
    }
  }
}
