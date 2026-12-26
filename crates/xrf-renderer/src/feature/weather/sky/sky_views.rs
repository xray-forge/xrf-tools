use crate::scene::texture::environment_slots::EnvironmentSlots;

/// Weather textures of a frame's sky, with the placeholder of each kind for a file not loaded yet.
///
/// Both keyframes' sky cubes, irradiance cubes and clouds, the sun's sprite, and the environment cubes, of which the
/// first stands for no environment.
pub(crate) struct SkyViews {
  pub cubes: [wgpu::TextureView; 2],
  pub irradiance: [wgpu::TextureView; 2],
  pub clouds: [wgpu::TextureView; 2],
  pub sun: wgpu::TextureView,
  pub environments: [wgpu::TextureView; EnvironmentSlots::COUNT as usize],
}
