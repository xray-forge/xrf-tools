use std::sync::Arc;

use xrf_geometry::{BvhTracer, Tracer};

use crate::scene::host::audio_material::AudioMaterial;

/// Faces that sound meets, in a ray tracer the host builds and may share, with each face's material. The tracer uses
/// the game's left-handed space: `x` right, `y` up, `z` ahead.
#[derive(Clone)]
pub struct AudioSceneMesh {
  pub tracer: Arc<BvhTracer>,
  /// Material of each tracer face, as an index into [`Self::materials`], or [`Self::OPEN`].
  pub face_materials: Vec<u32>,
  pub materials: Vec<AudioMaterial>,
}

impl AudioSceneMesh {
  /// Material index of a face that sound passes through, such as a bush's.
  pub const OPEN: u32 = u32::MAX;

  /// Returns whether every tracer face has an index of a stored material or [`Self::OPEN`].
  pub fn is_valid(&self) -> bool {
    self.face_materials.len() == self.tracer.get_face_count()
      && self
        .face_materials
        .iter()
        .all(|index| *index == Self::OPEN || (*index as usize) < self.materials.len())
  }

  /// Returns the number of faces that stop sound.
  pub fn get_wall_count(&self) -> usize {
    self.face_materials.iter().filter(|index| **index != Self::OPEN).count()
  }
}

impl Default for AudioSceneMesh {
  /// Creates a mesh without faces.
  fn default() -> Self {
    Self {
      tracer: Arc::new(BvhTracer::of_triangles(Vec::new())),
      face_materials: Vec::new(),
      materials: Vec::new(),
    }
  }
}
