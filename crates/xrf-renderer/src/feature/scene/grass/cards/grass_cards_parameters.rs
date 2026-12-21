use xrf_renderer_core::{PassParameters, StorageArray, StorageArrayMut, StorageValueMut, UniformBinding};

use crate::feature::scene::grass::cards::grass_card_draw::GrassCardDraw;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;

/// What standing the grass's cards reads and writes (`grass/cards`): the models' arenas, the wind, and the cards'
/// corners, their triangles' records, each window cell's first triangle and each tuft's within its cell, the tuft each
/// triangle stands for, and their draw (`GrassCardDraw`); bound beside the ring (`GrassRingParameters`).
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
