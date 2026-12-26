use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::level::grass_level::GrassLevel;

/// Source of the grass's TLAS bindings: the level's grass, the cards built this frame, and an empty buffer bound in
/// place of either.
#[derive(Clone, Copy)]
pub(crate) struct GrassTraceSource<'a> {
  pub level: Option<&'a GrassLevel>,
  pub cards: Option<GrassCardHandles>,
  pub empty: &'a wgpu::Buffer,
}
