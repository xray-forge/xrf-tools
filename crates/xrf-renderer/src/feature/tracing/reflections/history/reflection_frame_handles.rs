use xrf_renderer_core::GraphTexture;

/// Textures of a reflection history in one frame's graph, each as the side read, then the side written.
#[derive(Clone, Copy)]
pub(crate) struct ReflectionFrameHandles {
  pub radiance: [GraphTexture; 2],
  pub surface: [GraphTexture; 2],
  pub held: [GraphTexture; 2],
  pub full: [GraphTexture; 2],
}
