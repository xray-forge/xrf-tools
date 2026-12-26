use xrf_renderer_core::BufferInit;

/// Rays a water draw leaves to the scene pass while every pixel traces ("Trace all water"), in place of a frame-sized
/// request list.
///
/// One record of `WORDS` words per drawn pixel (`common/water_rays`), under half a request's bytes, since the ray's
/// start is read from the water's depth. It is never cleared: a record of another frame is skipped by its frame stamp.
/// While the water does not trace every pixel, it holds one empty record.
pub(crate) struct WaterRays {
  label: String,
  pixels: u32,
  pub records: wgpu::Buffer,
  /// Summed luminance of the screen's and the trace's light where they meet, two words for each of two frames, then the
  /// ratio that brings the trace's light to the screen's (`frame/reflection_scene`), initially one.
  pub calibration: wgpu::Buffer,
}

impl WaterRays {
  /// Words of a pixel's record.
  pub(crate) const WORDS: u32 = 4;
  /// Pixels a side read by a workgroup of the scene pass.
  pub(crate) const WORKGROUP: u32 = 8;
  /// Word of the calibration that holds its ratio (`WATER_CALIBRATION_RATIO`), past the two frames' sums.
  pub(crate) const CALIBRATION_RATIO: usize = 4;

  pub(crate) fn new(device: &wgpu::Device, label: &str, pixels: u32) -> Self {
    Self {
      label: label.to_string(),
      pixels,
      records: Self::create_records(device, label, pixels),
      calibration: Self::create_calibration(device, label),
    }
  }

  /// Recreates the records for another number of `pixels`: the drawn size's while every pixel traces, zero otherwise.
  pub(crate) fn fit(&mut self, device: &wgpu::Device, pixels: u32) {
    if pixels != self.pixels {
      self.pixels = pixels;
      self.records = Self::create_records(device, &self.label, pixels);
    }
  }

  fn create_records(device: &wgpu::Device, label: &str, pixels: u32) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(&format!("{label} rays")),
      size: u64::from(pixels.max(1)) * u64::from(Self::WORDS) * size_of::<u32>() as u64,
      usage: wgpu::BufferUsages::STORAGE,
      mapped_at_creation: false,
    })
  }

  /// Creates the calibration's words (`frame/reflection_scene`): two frames' empty sums, then a ratio of one, padded to
  /// eight.
  fn create_calibration(device: &wgpu::Device, label: &str) -> wgpu::Buffer {
    let mut words: [u32; 8] = [0; 8];

    words[Self::CALIBRATION_RATIO] = 1.0_f32.to_bits();

    BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some(&format!("{label} calibration")),
        contents: bytemuck::cast_slice(&words),
        usage: wgpu::BufferUsages::STORAGE,
      },
    )
  }
}
