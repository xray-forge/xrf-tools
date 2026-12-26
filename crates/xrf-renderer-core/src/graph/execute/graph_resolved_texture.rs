/// Texture behind a graph handle, with its whole view.
#[derive(Clone, Copy, Debug)]
pub struct GraphResolvedTexture<'r> {
  pub texture: &'r wgpu::Texture,
  pub view: &'r wgpu::TextureView,
}

impl<'r> GraphResolvedTexture<'r> {
  /// Pairs a view with the texture it views.
  pub fn from_view(view: &'r wgpu::TextureView) -> Self {
    Self {
      texture: view.texture(),
      view,
    }
  }
}
