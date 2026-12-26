use xrf_renderer_core::{PassParameters, StorageArray, StorageArrayMut, StorageValueMut, UniformBinding};

use crate::feature::scene::grass::cards::grass_card_draw::GrassCardDraw;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;

/// Bindings of the cards' passes (`grass/cards`) beside the ring (`GrassRingParameters`): the models' arenas, the wind,
/// and the cards' buffers and draw (`GrassCardDraw`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct GrassCardsParameters {
  #[storage]
  pub positions: StorageArray<f32>,
  #[storage]
  pub uvs: StorageArray<f32>,
  #[storage]
  pub indices: StorageArray<u32>,
  #[uniform]
  pub wind: UniformBinding<GrassWindUniform>,
  #[storage]
  pub card_vertices: StorageArrayMut<u32>,
  #[storage]
  pub card_triangles: StorageArrayMut<u32>,
  #[storage]
  pub card_cells: StorageArrayMut<u32>,
  #[storage]
  pub card_firsts: StorageArrayMut<u32>,
  #[storage]
  pub card_tufts: StorageArrayMut<u32>,
  #[storage]
  pub card_draw: StorageValueMut<GrassCardDraw>,
}
