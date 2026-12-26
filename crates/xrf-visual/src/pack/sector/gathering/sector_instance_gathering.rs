use xrf_math::Matrix4x4;

use crate::pack::buffer::visual_index_window::VisualIndexWindow;

/// Placements of one mesh, gathered while walking a sector.
#[derive(Debug, Default)]
pub(crate) struct SectorInstanceGathering {
  pub(crate) drawables: Vec<u32>,
  pub(crate) placements: Vec<Matrix4x4>,
  /// Hemisphere scale and bias of each placement.
  pub(crate) hemi: Vec<[f32; 2]>,
  /// Impostor of each placement, or [`crate::SectorInstanceGroup::NO_IMPOSTOR`] for a tree outside every `MT_LOD`
  /// visual.
  pub(crate) impostors: Vec<i32>,
  /// Slide windows shared by every placement; absent for a mesh with one detail level.
  pub(crate) windows: Option<Vec<VisualIndexWindow>>,
}
