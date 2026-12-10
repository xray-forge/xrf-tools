use xrf_renderer_core::GraphTexture;

use crate::feature::scene::drawable::draw::drawable_kind_readied::DrawableKindReadied;

/// What a view's scene phase hands the phases after it: the drawable kinds as the frame readied them, and the frame's
/// nearest depth reduced once every opaque kind drew, none where no reflection walks it.
pub(crate) struct SceneRecorded<'a> {
  pub kinds: Vec<DrawableKindReadied<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
