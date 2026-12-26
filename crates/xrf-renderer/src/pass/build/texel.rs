use wgpu::util::DeviceExt;

/// Creates a one-texel texture holding `texel`, the bytes of `format`, for a pass whose texture is not drawn and needs
/// a value other than nothing (`StandIns`).
pub(crate) fn create_texel(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  label: &'static str,
  format: wgpu::TextureFormat,
  texel: &[u8],
) -> wgpu::TextureView {
  device
    .create_texture_with_data(
      queue,
      &wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      },
      Default::default(),
      texel,
    )
    .create_view(&Default::default())
}
