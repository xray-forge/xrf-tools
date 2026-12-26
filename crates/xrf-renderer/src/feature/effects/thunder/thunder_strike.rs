use xrf_material::XraySurfaceDraw;

/// Strike as the view draws it this frame: the textures and blends of its model, top glow and centre glow, in that
/// order, then its bolt model's index in the weather and that model's index count.
pub(crate) struct ThunderStrike {
  pub textures: [wgpu::TextureView; 3],
  pub draws: [XraySurfaceDraw; 3],
  pub model: Option<usize>,
  pub model_indices: u32,
}
