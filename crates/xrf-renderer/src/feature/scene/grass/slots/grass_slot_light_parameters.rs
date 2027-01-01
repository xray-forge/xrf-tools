use xrf_renderer_contract::RenderGrassSlot;
use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::scene::grass::slots::grass_slot_light_uniform::GrassSlotLightUniform;

/// Bindings of the slots' light view: the frame's depth, the level's slot grid and records, and the value shown.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct GrassSlotLightParameters {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[storage]
  pub grid: StorageArray<u32>,
  #[storage]
  pub slots: StorageArray<RenderGrassSlot>,
  #[uniform]
  pub slot_light: UniformBinding<GrassSlotLightUniform>,
}
