use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture, IncludedParameters};

use crate::feature::lighting::shadows::level_shadows::LevelShadows;

/// The sun's shadow maps as a pass binds them: every cascade's layer in one array, or a lit fallback without any.
#[derive(Clone, Copy, IncludedParameters)]
pub(crate) struct SunShadowMapParameters {
  #[texture(d2_array, depth)]
  pub cascades: GraphTexture,
}

impl SunShadowMapParameters {
  /// Imports the maps of `shadows` into `graph` once for every pass reading them, or `unshadowed` when it holds none.
  pub(crate) fn import<'r>(
    graph: &mut FrameGraph<'_>,
    bindings: &mut GraphBindings<'r>,
    shadows: &'r LevelShadows,
    unshadowed: &'r wgpu::TextureView,
  ) -> Self {
    let maps: &wgpu::TextureView = shadows.get_maps().map_or(unshadowed, |maps| &maps.view);

    Self {
      cascades: bindings.import_view(graph, "sun shadow maps", maps),
    }
  }
}
