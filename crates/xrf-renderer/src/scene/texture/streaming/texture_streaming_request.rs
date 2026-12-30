use xrf_renderer_contract::RenderSceneId;

use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;

/// Request for the textures a shown level's views need.
pub(crate) struct TextureStreamingRequest<'a> {
  pub scene: RenderSceneId,
  pub statics: &'a StaticScene,
  pub views: Vec<TextureStreamingView>,
}
