use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;
use crate::feature::tracing::reflections::draw::reflection_parameters::ReflectionParameters;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;

/// Draw of one tile mask of the reflection denoiser: the mask, the parameters its quads size it by, and the list of
/// tiles with its indirect arguments.
#[derive(Clone, Copy)]
pub(crate) struct DenoiserTileMaskDraw<'a> {
  pub mask: DenoiserTileMask,
  pub parameters: &'a ReflectionParameters<'a>,
  pub tiles: DenoiserTileList,
}
