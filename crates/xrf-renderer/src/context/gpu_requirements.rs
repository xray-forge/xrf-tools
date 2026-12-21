use xrf_env_flags::EnvFlags;

/// What the renderer refuses to start without: compressed textures as stored, GPU-driven indirect drawing, bindless
/// texture arrays and dual-source blending. Every D3D12 feature level 12_0 GPU from about 2016 has them.
pub(crate) const REQUIRED_FEATURES: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
  .union(wgpu::Features::INDIRECT_FIRST_INSTANCE)
  .union(wgpu::Features::TEXTURE_BINDING_ARRAY)
  .union(wgpu::Features::PARTIALLY_BOUND_BINDING_ARRAY)
  .union(wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING)
  .union(wgpu::Features::IMMEDIATES)
  .union(wgpu::Features::FLOAT32_FILTERABLE)
  .union(wgpu::Features::DUAL_SOURCE_BLENDING);

/// Storage textures the renderer writes from one shader at most: a depth pyramid's tile levels, each workgroup writing
/// every level of its tile (`DepthPyramidPass::TILE_LEVELS`). D3D12 gives 16 from resource binding tier 2 (2 at tier 1
/// on feature level 11_0), Metal at least 8, desktop Vulkan far more; a GPU short of it is refused.
pub(crate) const REQUIRED_STORAGE_TEXTURES_PER_STAGE: u32 = 7;

/// Buffers and acceleration structures a pipeline binds to one shader stage at most, storage and uniform alike, over
/// its whole layout: Metal's 31 less the two wgpu keeps for itself. D3D12 and Vulkan allow far more, so every device is
/// started within it (`get_required_limits`) and a layout past it is refused where it is built, not on a Mac alone.
pub(crate) const MAX_BUFFERS_PER_STAGE: u32 = 29;

/// What the renderer uses where present: GPU timings of each pass, a cache of compiled pipelines, and the triangle a
/// fragment shades, which the quad overdraw's debug view tells quads apart by.
pub(crate) const OPTIONAL_FEATURES: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY
  .union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
  .union(wgpu::Features::PIPELINE_CACHE)
  .union(wgpu::Features::PRIMITIVE_INDEX);

/// What the renderer traces rays with where present: hardware ray queries against the level's acceleration structures,
/// still experimental in wgpu. `XRF_RENDER_RAY_QUERY` switched off leaves them off.
pub(crate) const RAY_QUERY_FEATURES: wgpu::Features = wgpu::Features::EXPERIMENTAL_RAY_QUERY;

/// The ray query features to ask an adapter for: all of them where it has them and they are not switched off.
pub(crate) fn get_ray_query_features(features: wgpu::Features) -> wgpu::Features {
  let is_off: bool = EnvFlags::RENDER_RAY_QUERY.read_switch() == Some(false);

  if is_off || !features.contains(RAY_QUERY_FEATURES) {
    wgpu::Features::empty()
  } else {
    RAY_QUERY_FEATURES
  }
}

/// The required features an adapter lacks, empty when it has every one.
pub(crate) fn get_missing_features(features: wgpu::Features) -> wgpu::Features {
  REQUIRED_FEATURES.difference(features)
}

/// Whether an adapter of `limits` binds as many storage textures to a shader as the renderer writes from one.
pub(crate) fn has_required_limits(limits: &wgpu::Limits) -> bool {
  limits.max_storage_textures_per_shader_stage >= REQUIRED_STORAGE_TEXTURES_PER_STAGE
}

/// The limits to start a device of an adapter's `limits` with: all of them, its buffers a stage within
/// `MAX_BUFFERS_PER_STAGE`.
pub(crate) fn get_required_limits(limits: wgpu::Limits) -> wgpu::Limits {
  wgpu::Limits {
    max_buffers_and_acceleration_structures_per_shader_stage: limits
      .max_buffers_and_acceleration_structures_per_shader_stage
      .min(MAX_BUFFERS_PER_STAGE),
    ..limits
  }
}

/// Whether `device` traces rays against the scene's geometry.
pub(crate) fn can_trace(device: &wgpu::Device) -> bool {
  device.features().contains(RAY_QUERY_FEATURES)
}
