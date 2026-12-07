use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;
use crate::feature::tracing::reflections::draw::reflection_parameters::ReflectionParameters;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;

/// One of the reflection denoiser's tile masks as a pass marks it: which mask, what its quads read their target's size
/// by, and the tiles they stand over, a quad an entry by the list's indirect arguments.
#[derive(Clone, Copy)]
pub(crate) struct DenoiserTileMaskDraw<'a> {
  pub mask: DenoiserTileMask,
  pub parameters: &'a ReflectionParameters<'a>,
  pub tiles: DenoiserTileList,
}
