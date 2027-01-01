use xrf_math::glam::Vec3;

use crate::host::level::grass::render_grass_model::RenderGrassModel;
use crate::host::level::grass::render_grass_slot::RenderGrassSlot;

/// Grass of a level: a grid of square cells on the ground, the slots planted in them, and the models that grow there.
///
/// A view plants the slots around its camera itself, casting each tuft down onto the slot's ground.
#[derive(Clone, Debug, Default)]
pub struct RenderLevelGrass {
  /// Cells of the grid along `x` and against `z`.
  pub size_x: u32,
  pub size_z: u32,
  /// Cell the world's origin is the corner of. Cell `(x, z)` starts [`Self::SLOT_METERS`] times `x - offset_x` along
  /// `x`, and `z - offset_z` against `z`.
  pub offset_x: i32,
  pub offset_z: i32,
  /// For each cell, at `z * size_x + x`, one more than the index of its slot, or zero where nothing is planted.
  pub cells: Vec<u32>,
  pub slots: Vec<RenderGrassSlot>,
  /// Indices into [`Self::triangles`], of which each slot names its own run.
  pub slot_triangles: Vec<u32>,
  /// Ground triangles under the slots. A tuft stands only on one wound to face up.
  pub triangles: Vec<[Vec3; 3]>,
  pub models: Vec<RenderGrassModel>,
}

impl RenderLevelGrass {
  /// Side of a slot, in metres.
  pub const SLOT_METERS: f32 = 2.0;
}
