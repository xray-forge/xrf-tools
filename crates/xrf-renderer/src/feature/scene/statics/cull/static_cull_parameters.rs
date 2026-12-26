use xrf_math::glam::{UVec2, UVec4, Vec4};
use xrf_renderer_core::{GraphTexture, PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut, UniformBinding};

use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;
use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::static_region::StaticRegion;
use crate::scene::static_scene::geometry::static_cluster::StaticCluster;
use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::item::static_place::StaticPlace;

/// Bindings of a cull of the static scene: the scene's records, the view's visible list and draw arguments, and, for
/// the camera's two phases, the candidates, the late arguments, and the depth pyramid with the view it was reduced
/// through.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct StaticCullParameters {
  #[storage]
  pub clusters: StorageArray<StaticCluster>,
  #[storage]
  pub spheres: StorageArray<Vec4>,
  #[storage]
  pub slots: StorageArray<StaticSlot>,
  #[storage]
  pub places: StorageArray<StaticPlace>,
  #[storage]
  pub rows: StorageArray<StaticRow>,
  #[storage]
  pub regions: StorageArray<StaticRegion>,
  /// Visible clusters and their places, in their batch's run.
  #[storage]
  pub lists: StorageArrayMut<UVec2>,
  /// Draw arguments of each batch, then the cull's counts and the impostors' draw.
  #[storage]
  pub args: StorageArrayMut<ShaderAtomicU32>,
  #[uniform]
  pub params: UniformBinding<StaticCullUniform>,
  #[storage]
  pub candidates: StorageArrayMut<UVec2>,
  /// Late draw arguments of each batch, then the late phase's dispatch and the number of candidates.
  #[storage]
  pub late: StorageArrayMut<ShaderAtomicU32>,
  #[texture(d2, unfilterable)]
  pub pyramid: GraphTexture,
  #[uniform]
  pub occlusion: UniformBinding<StaticOcclusionUniform>,
  #[storage]
  pub impostors: StorageArray<StaticImpostor>,
  /// Best and second best facet of each impostor, its fade and blend bytes, and what its level of detail draws.
  #[storage]
  pub terms: StorageArrayMut<UVec4>,
  #[storage]
  pub impostor_list: StorageArrayMut<u32>,
}
