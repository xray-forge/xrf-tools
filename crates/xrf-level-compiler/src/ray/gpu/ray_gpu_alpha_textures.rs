use crate::ray::gpu::ray_gpu_alpha_texture::RayGpuAlphaTexture;

/// Alpha textures packed for the GPU ([`RayGpuAlphaTexture::pack`]).
#[derive(Clone, Debug)]
pub(crate) struct RayGpuAlphaTextures {
  pub(crate) records: Vec<RayGpuAlphaTexture>,
  pub(crate) bytes: Vec<u8>,
}
