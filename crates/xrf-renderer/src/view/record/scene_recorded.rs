use xrf_renderer_core::GraphTexture;
use xrf_renderer_features::DrawableKindReadied;

/// Outputs of a view's scene phase: the prepared drawable kinds, and the nearest depth pyramid of all opaque kinds,
/// `None` when no reflection marches it.
pub(crate) struct SceneRecorded<'a> {
  pub kinds: Vec<DrawableKindReadied<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
