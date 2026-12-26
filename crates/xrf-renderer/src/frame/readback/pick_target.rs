use xrf_error::XrfResult;

use crate::frame::readback::gpu_readback::GpuReadback;

/// One-texel target of a pick, with its depth and several readback buffers, so a new pick does not wait for an earlier
/// one.
pub(crate) struct PickTarget {
  pub color: wgpu::TextureView,
  pub depth: wgpu::TextureView,
  texture: wgpu::Texture,
  readbacks: [GpuReadback; Self::READBACKS],
}

impl PickTarget {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Uint;
  pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
  /// Maximum number of picks being read back at once.
  pub(crate) const READBACKS: usize = 3;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let create = |format: wgpu::TextureFormat, usage: wgpu::TextureUsages| -> wgpu::Texture {
      device.create_texture(&wgpu::TextureDescriptor {
        label: Some("pick"),
        size: wgpu::Extent3d {
          width: 1,
          height: 1,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
    };
    let texture: wgpu::Texture = create(
      Self::FORMAT,
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let depth: wgpu::Texture = create(Self::DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT);

    Self {
      color: texture.create_view(&Default::default()),
      depth: depth.create_view(&Default::default()),
      readbacks: std::array::from_fn(|_| {
        GpuReadback::new(device, "pick readback", u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT))
      }),
      texture,
    }
  }

  /// Returns the slot of a free readback, or `None` while all are pending.
  pub(crate) fn find_free_readback(&self) -> Option<usize> {
    self.readbacks.iter().position(GpuReadback::is_free)
  }

  /// Records the copy of the texel into a slot returned by `find_free_readback`.
  pub(crate) fn copy_out(&self, encoder: &mut wgpu::CommandEncoder, slot: usize) {
    let readback: &GpuReadback = &self.readbacks[slot];

    encoder.copy_texture_to_buffer(
      self.texture.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer: readback.get_buffer(),
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
          rows_per_image: Some(1),
        },
      },
      wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
      },
    );
    readback.mark_recorded();
  }

  /// Requests the texel of a slot whose frame was just submitted.
  pub(crate) fn request(&self, slot: usize) {
    self.readbacks[slot].request();
  }

  /// Frees every slot whose copy was recorded in a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readbacks.iter().for_each(GpuReadback::abandon);
  }

  /// Returns a slot's texel once it is back: kind, cluster, place, and the bits of the depth.
  pub(crate) fn take(&self, slot: usize) -> Option<XrfResult<[u32; 4]>> {
    self.readbacks[slot].take(|bytes| bytemuck::pod_read_unaligned::<[u32; 4]>(&bytes[..16]))
  }
}
