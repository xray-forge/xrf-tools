use xrf_env_flags::EnvFlags;

/// Format of the scene's colour, which the GPU must read and write in one shader (`can_write_in_place`).
pub(crate) const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Features the renderer cannot start without: BC textures, GPU-driven indirect drawing, bindless texture arrays,
/// dual-source blending and what a GPU can do with a format past WebGPU's guarantees (`can_write_in_place`), among
/// others. Every GPU of D3D12 feature level 12_0, from about 2016, has them.
pub(crate) const REQUIRED_FEATURES: wgpu::Features = wgpu::Features::TEXTURE_COMPRESSION_BC
  .union(wgpu::Features::INDIRECT_FIRST_INSTANCE)
  .union(wgpu::Features::TEXTURE_BINDING_ARRAY)
  .union(wgpu::Features::PARTIALLY_BOUND_BINDING_ARRAY)
  .union(wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING)
  .union(wgpu::Features::IMMEDIATES)
  .union(wgpu::Features::FLOAT32_FILTERABLE)
  .union(wgpu::Features::DUAL_SOURCE_BLENDING)
  .union(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);

/// Storage textures a single shader writes at most, reached by a depth pyramid tile's levels
/// (`DepthPyramidPass::TILE_LEVELS`).
///
/// D3D12 allows 16 from resource binding tier 2 (2 at tier 1 on feature level 11_0), Metal at least 8 and desktop
/// Vulkan far more. A GPU below this limit is refused.
pub(crate) const REQUIRED_STORAGE_TEXTURES_PER_STAGE: u32 = 7;

/// Maximum buffers and acceleration structures, storage and uniform together, that a pipeline layout binds to one
/// shader stage.
///
/// This is Metal's limit of 31 minus the two wgpu reserves. Every device is created with it, so a layout beyond it
/// fails on D3D12 and Vulkan too.
pub(crate) const MAX_BUFFERS_PER_STAGE: u32 = 29;

/// Features used when present: GPU timestamps, the pipeline cache, the primitive index that the quad overdraw debug view
/// needs, and depth clamping, which keeps the shadows of movable objects past the sun maps' near plane.
pub(crate) const OPTIONAL_FEATURES: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY
  .union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
  .union(wgpu::Features::PIPELINE_CACHE)
  .union(wgpu::Features::PRIMITIVE_INDEX)
  .union(wgpu::Features::DEPTH_CLIP_CONTROL);

/// Features for hardware ray queries, used when present and still experimental in wgpu; `XRF_RENDER_RAY_QUERY` can
/// switch them off.
pub(crate) const RAY_QUERY_FEATURES: wgpu::Features = wgpu::Features::EXPERIMENTAL_RAY_QUERY;

/// Returns the ray query features to request: all of them, or none when the adapter lacks one or they are switched off.
pub(crate) fn get_ray_query_features(features: wgpu::Features) -> wgpu::Features {
  let is_off: bool = EnvFlags::RENDER_RAY_QUERY.read_switch() == Some(false);

  if is_off || !features.contains(RAY_QUERY_FEATURES) {
    wgpu::Features::empty()
  } else {
    RAY_QUERY_FEATURES
  }
}

/// Returns the required features an adapter lacks.
pub(crate) fn get_missing_features(features: wgpu::Features) -> wgpu::Features {
  REQUIRED_FEATURES.difference(features)
}

/// Returns whether a shader on `adapter` can read and write one texture of the scene's format, as the layers of effects
/// are laid over the scene (`DisplayBlendFeature`).
///
/// On D3D12 this is the optional typed load, on Metal the second tier of read-write textures. A GPU without it is
/// refused.
pub(crate) fn can_write_in_place(adapter: &wgpu::Adapter) -> bool {
  adapter
    .get_texture_format_features(SCENE_FORMAT)
    .flags
    .contains(wgpu::TextureFormatFeatureFlags::STORAGE_READ_WRITE)
}

/// Returns whether `limits` allow enough storage textures per shader stage.
pub(crate) fn has_required_limits(limits: &wgpu::Limits) -> bool {
  limits.max_storage_textures_per_shader_stage >= REQUIRED_STORAGE_TEXTURES_PER_STAGE
}

/// Returns the limits to create a device with: the adapter's, with buffers per stage capped at `MAX_BUFFERS_PER_STAGE`.
pub(crate) fn get_required_limits(limits: wgpu::Limits) -> wgpu::Limits {
  wgpu::Limits {
    max_buffers_and_acceleration_structures_per_shader_stage: limits
      .max_buffers_and_acceleration_structures_per_shader_stage
      .min(MAX_BUFFERS_PER_STAGE),
    ..limits
  }
}

/// Returns whether a device with `features` writes timestamps between passes, by which a frame and its jobs are timed.
///
/// Apple's GPUs write them only at the ends of passes, which overlap there, so a job's own cost cannot be told.
pub(crate) fn can_stamp_between_passes(features: wgpu::Features) -> bool {
  features.contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
}

/// Returns whether `device` supports ray queries.
pub(crate) fn can_trace(device: &wgpu::Device) -> bool {
  device.features().contains(RAY_QUERY_FEATURES)
}
