use xrf_renderer_core::GraphTexture;

use crate::feature::scene::drawable::draw::drawable_kind_readied::DrawableKindReadied;

/// Outputs of a view's scene phase: the prepared drawable kinds, and the nearest depth pyramid of all opaque kinds,
/// `None` when no reflection marches it.
pub(crate) struct SceneRecorded<'a> {
  pub kinds: Vec<DrawableKindReadied<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
