use xrf_renderer_core::{PassParameters, StorageArray};

use crate::feature::scene::grass::level::grass_model_record::GrassModelRecord;

/// Bindings of the cards' draw into a shadow map beside the textures (`grass/card_shadow`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 2)]
pub(crate) struct GrassCardShadowParameters {
  #[storage]
  pub card_vertices: StorageArray<u32>,
  #[storage]
  pub card_triangles: StorageArray<u32>,
  #[storage]
  pub models: StorageArray<GrassModelRecord>,
}
