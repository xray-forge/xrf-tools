use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;

/// Bindings of the froxel integration: the grid, the light scattered and the extinction of each froxel, and the light
/// scattered towards the camera up to each froxel.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct FroxelIntegrateParameters {
  #[uniform]
  pub froxels: UniformBinding<FroxelUniform>,
  #[texture(d3, float)]
  pub froxel_scattered: GraphTexture,
  #[storage_texture(d3, rgba16float, write)]
  pub froxel_integrated: GraphTexture,
}
