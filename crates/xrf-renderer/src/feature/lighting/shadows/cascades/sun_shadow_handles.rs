use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture};

use crate::feature::lighting::shadows::cascades::shadow_map_handles::ShadowMapHandles;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::level_shadows::LevelShadows;

/// The sun's shadow maps as a frame's graph knows them, imported once for the passes drawing them and those reading
/// them: the cascades' maps and the frame layers beside them, where made, and a lit map bound for any that is not.
#[derive(Clone, Copy)]
pub(crate) struct SunShadowHandles {
  pub maps: Option<ShadowMapHandles>,
  pub frame: Option<GraphTexture>,
  unshadowed: GraphTexture,
}

impl SunShadowHandles {
  /// The maps `shadows` holds imported into `graph`, with `unshadowed` standing in for those it does not.
  pub(crate) fn import<'r>(
    graph: &mut FrameGraph<'_>,
    bindings: &mut GraphBindings<'r>,
    shadows: &'r LevelShadows,
    unshadowed: &'r wgpu::TextureView,
  ) -> Self {
    Self {
      maps: shadows
        .get_maps()
        .map(|maps| ShadowMapHandles::import(&mut *graph, &mut *bindings, "sun shadow maps", maps)),
      frame: shadows
        .get_frame_maps()
        .map(|frame| bindings.import_view(&mut *graph, "sun frame shadow maps", &frame.view)),
      unshadowed: bindings.import_view(&mut *graph, "sun unshadowed map", unshadowed),
    }
  }

  /// The maps as a pass reading them binds them.
  pub(crate) fn get_parameters(&self) -> SunShadowMapParameters {
    SunShadowMapParameters {
      near: self.maps.map_or(self.unshadowed, |maps| maps.near),
      far: self.maps.and_then(|maps| maps.far).unwrap_or(self.unshadowed),
      frame: self.frame.unwrap_or(self.unshadowed),
    }
  }
}
