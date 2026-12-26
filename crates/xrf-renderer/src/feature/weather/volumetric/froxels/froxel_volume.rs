use crate::frame::targets::history::History;

/// Froxel grid of the volumetric lighting: the scattering and extinction of each froxel, kept in a history, and the
/// light integrated from them up to each froxel.
pub(crate) struct FroxelVolume {
  pub histories: History<wgpu::TextureView>,
  pub integrated: wgpu::TextureView,
}

impl FroxelVolume {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Froxels across the screen, down it and along the view.
  pub(crate) const SIZE: [u32; 3] = [160, 90, 64];
  /// Frames that the history averages: each froxel keeps 0.9 of it a frame (`FROXEL_HISTORY` in `froxel_inject.wgsl`),
  /// and an average that keeps `k` spans `1 / (1 - k)` frames.
  pub(crate) const WARM_UP: u32 = 10;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let create = |label: &str| -> wgpu::TextureView {
      device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some(label),
          size: wgpu::Extent3d {
            width: Self::SIZE[0],
            height: Self::SIZE[1],
            depth_or_array_layers: Self::SIZE[2],
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D3,
          format: Self::FORMAT,
          usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
    };

    Self {
      histories: History::new(|side| create(["froxel history 0", "froxel history 1"][side])),
      integrated: create("froxels integrated"),
    }
  }
}
