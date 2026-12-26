use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;

/// Integrated froxels in the frame's graph: the uniform of the grid and the light integrated along the view.
#[derive(Clone, Copy)]
pub(crate) struct Froxels {
  pub uniform: UniformBinding<FroxelUniform>,
  pub integrated: GraphTexture,
}
