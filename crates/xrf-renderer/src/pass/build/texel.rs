use wgpu::util::DeviceExt;

/// A texture of one texel holding `texel`, `format`'s bytes, for a pass to read where the texture it stands for is not
/// drawn and nothing (`StandIns`) would say otherwise.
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
