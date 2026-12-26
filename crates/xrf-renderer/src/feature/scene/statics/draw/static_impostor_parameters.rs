use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::{PassParameters, StorageArray};

use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::surface::static_surface::StaticSurface;

/// Bindings of the impostors' draw: the impostors, their corners, the cull's terms and list of those drawn, and their
/// surfaces.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct StaticImpostorParameters {
  #[storage]
  pub impostors: StorageArray<StaticImpostor>,
  /// Two vectors a corner: its position and hemisphere term, then its atlas coordinate and sun term.
  #[storage]
  pub corners: StorageArray<Vec4>,
  #[storage]
  pub terms: StorageArray<UVec4>,
  #[storage]
  pub impostor_list: StorageArray<u32>,
  #[storage]
  pub surfaces: StorageArray<StaticSurface>,
}
