use xrf_math::glam::{UVec2, Vec4};
use xrf_renderer_core::{PassParameters, StorageArray, UniformBinding};

use crate::feature::scene::wind::wind_uniform::WindUniform;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::geometry::static_cluster::StaticCluster;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::surface::static_surface::StaticSurface;

/// Bindings a static draw pulls its vertices through: a view's visible list, the clusters, slots and places it names,
/// one layout's vertex words and the shared indices, the surfaces, the wind, and skinned models' links and bones.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct StaticDrawParameters {
  #[storage]
  pub clusters: StorageArray<StaticCluster>,
  #[storage]
  pub slots: StorageArray<StaticSlot>,
  #[storage]
  pub places: StorageArray<StaticPlace>,
  #[storage]
  pub surfaces: StorageArray<StaticSurface>,
  #[storage]
  pub indices: StorageArray<u32>,
  #[storage]
  pub lists: StorageArray<UVec2>,
  #[storage]
  pub words: StorageArray<u32>,
  #[uniform]
  pub wind: UniformBinding<WindUniform>,
  /// Skin links of skinned models, two words a vertex: four bone indices as bytes, then their weights as bytes.
  #[storage]
  pub skins: StorageArray<u32>,
  /// Bone matrices of skinned objects from bind to current pose, three rows a bone.
  #[storage]
  pub bones: StorageArray<Vec4>,
}
