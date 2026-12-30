use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;

/// Lit and bordered chart.
///
/// `width` and `height` are the lit size in texels, 0 for a side one texel across or compressed to one colour. `layer`
/// includes the border: a texel on each side, or two texels across for such a side.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LitChart {
  pub(crate) width: u32,
  pub(crate) height: u32,
  pub(crate) layer: LightmapLayer,
}
