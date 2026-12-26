use xrf_renderer_core::GraphTexture;

use crate::feature::effects::rain::rings::rain_rings::RainRings;

/// Rings a frame draws: their levels in the graph, their side in texels, and the number of near drops, each of which
/// rings where it lands.
#[derive(Clone, Copy)]
pub(crate) struct RainRingsDraw {
  pub levels: [GraphTexture; RainRings::LEVELS as usize],
  pub size: u32,
  pub near: u32,
}
