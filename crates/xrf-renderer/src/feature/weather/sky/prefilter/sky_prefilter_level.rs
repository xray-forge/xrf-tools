/// One mip of the prefiltered sky cube: its side in texels, the mips before it, which the pass reads (none for the
/// first), and the six faces the pass writes.
pub(crate) struct SkyPrefilterLevel {
  pub size: u32,
  pub source: Option<wgpu::TextureView>,
  pub target: wgpu::TextureView,
}
