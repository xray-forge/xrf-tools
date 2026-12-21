use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture, IncludedParameters};

use crate::feature::lighting::shadows::level_shadows::LevelShadows;

/// The sun's shadow maps as a pass reading them binds them: every cascade's layer in one array, or a lit stand-in where
/// none is made.
#[derive(Clone, Copy, IncludedParameters)]
pub(crate) struct SunShadowMapParameters {
  #[texture(d2_array, depth)]
  pub cascades: GraphTexture,
}

impl SunShadowMapParameters {
  /// The maps `shadows` holds, imported into `graph` once for every pass reading them, `unshadowed` in their place where
  /// it holds none.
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

  /// The static layers `shadows` holds, imported as `import` does the maps.
  pub(crate) fn import_statics<'r>(
    graph: &mut FrameGraph<'_>,
    bindings: &mut GraphBindings<'r>,
    shadows: &'r LevelShadows,
    unshadowed: &'r wgpu::TextureView,
  ) -> GraphTexture {
    let statics: &wgpu::TextureView = shadows.get_statics().map_or(unshadowed, |statics| &statics.view);

    bindings.import_view(graph, "sun static shadow maps", statics)
  }
}
