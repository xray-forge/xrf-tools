use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture};

use crate::contract::feature::lighting::render_shadow_settings::RENDER_NEAR_SHADOW_CASCADES;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::frame::targets::texture_layer::TextureLayer;

/// The sun's maps of one kind as a frame's graph knows them: the near cascades' array and the far ones', where made,
/// their layers numbered across both as [`SunShadowMaps`] numbers them.
#[derive(Clone, Copy)]
pub(crate) struct ShadowMapHandles {
  pub near: GraphTexture,
  pub far: Option<GraphTexture>,
}

impl ShadowMapHandles {
  /// Both arrays of `maps` imported into `graph`.
  pub(crate) fn import<'r>(
    graph: &mut FrameGraph<'_>,
    bindings: &mut GraphBindings<'r>,
    label: &'static str,
    maps: &'r SunShadowMaps,
  ) -> Self {
    Self {
      near: bindings.import_view(&mut *graph, label, &maps.near.view),
      far: maps
        .far
        .as_ref()
        .map(|far| bindings.import_view(&mut *graph, label, &far.view)),
    }
  }

  /// The array holding `layer`, numbered across both, and the layer it is there; none for a far layer none is made for.
  pub(crate) fn locate(&self, layer: u32) -> Option<TextureLayer> {
    match layer.checked_sub(RENDER_NEAR_SHADOW_CASCADES as u32) {
      None => Some(TextureLayer {
        texture: self.near,
        layer,
      }),
      Some(far) => self.far.map(|texture| TextureLayer { texture, layer: far }),
    }
  }
}
