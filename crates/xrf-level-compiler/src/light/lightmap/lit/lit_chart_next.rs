use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;
use crate::light::lightmap::lit::lit_chart::LitChart;

/// Next stage of a chart after its first lighting
/// ([`crate::light::lightmap::lit::light_chart_lighter::LightChartLighter::settle`]).
///
/// It is finished as one colour, lit again at a smaller size in texels, or bordered as it is.
pub(crate) enum LitChartNext {
  Lit(LitChart),
  Relit(u32, u32),
  Bordered(LightmapLayer),
}
