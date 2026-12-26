use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
use crate::feature::image::resolve::fsr::targets::fsr_frame::FsrFrame;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::history::History;

/// FSR's state for one viewport: working targets at the drawn size and half of it, the reconstructed depth, and two
/// sets of history targets, swapped every frame.
pub(crate) struct FsrTargets {
  /// Drawn size; the next field is the viewport's.
  pub render: (u32, u32),
  pub display: (u32, u32),
  /// Frame before the blended surfaces, which the reactive mask compares with.
  pub opaque: FrameTexture,
  pub reactive: FrameTexture,
  /// Nearest depth around each drawn texel; the next field is the motion there.
  pub dilated_depth: FrameTexture,
  pub dilated_motion: FrameTexture,
  /// Farthest depth in metres at the drawn size; the next field is its average at half size.
  pub farthest_depth: FrameTexture,
  pub half_farthest_depth: FrameTexture,
  /// Three levels of the shading change pyramid, from half the drawn size; the next field is the shading change at half
  /// size.
  pub shading_pyramid: [FrameTexture; 3],
  pub shading_change: FrameTexture,
  /// Reactive, disocclusion, shading change and accumulation masks.
  pub masks: FrameTexture,
  /// Strength of each drawn texel as a thin feature to lock.
  pub new_locks: FrameTexture,
  pub luma_instability: FrameTexture,
  /// Last frame's depth, reconstructed by reprojecting each texel's nearest depth, as depth bits per drawn texel.
  pub reconstructed: wgpu::Buffer,
  /// Targets written for the next frame; the number of swaps is FSR's `FrameIndex`.
  pub frames: History<FsrFrame>,
}

impl FsrTargets {
  pub(crate) const HISTORY: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  pub(crate) const MOTION: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
  pub(crate) const LUMA: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
  pub(crate) const LUMA_HISTORY: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const MASK: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
  pub(crate) const MASKS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  pub(crate) const PYRAMID: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
  /// Format of a debug view's target, created by the frame graph at the display's size while one is shown.
  pub(crate) const DEBUG: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

  pub(crate) fn new(
    device: &wgpu::Device,
    render: (u32, u32),
    display: (u32, u32),
    opaque_format: wgpu::TextureFormat,
  ) -> Self {
    let create = |label: &str, format: wgpu::TextureFormat, size: (u32, u32)| {
      FrameTexture::new(device, label, size, format, wgpu::TextureUsages::empty())
    };
    let shading: (u32, u32) = FsrUniform::get_shading_size(render);

    Self {
      render,
      display,
      opaque: FrameTexture::new(
        device,
        "fsr opaque",
        render,
        opaque_format,
        wgpu::TextureUsages::COPY_DST,
      ),
      reactive: create("fsr reactive", Self::MASK, render),
      dilated_depth: create("fsr dilated depth", Self::DEPTH, render),
      dilated_motion: create("fsr dilated motion", Self::MOTION, render),
      farthest_depth: create("fsr farthest depth", Self::LUMA, render),
      half_farthest_depth: create("fsr half farthest depth", Self::LUMA, shading),
      shading_pyramid: [0, 1, 2].map(|level| {
        create(
          "fsr shading pyramid",
          Self::PYRAMID,
          ((shading.0 >> level).max(1), (shading.1 >> level).max(1)),
        )
      }),
      shading_change: create("fsr shading change", Self::MASK, shading),
      masks: create("fsr masks", Self::MASKS, render),
      new_locks: create("fsr new locks", Self::MASK, render),
      luma_instability: create("fsr luma instability", Self::LUMA, render),
      reconstructed: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fsr reconstructed depth"),
        size: (u64::from(render.0.max(1)) * u64::from(render.1.max(1)) * 4).max(4),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }),
      frames: History::new(|side| FsrFrame {
        luma: create("fsr luma", Self::LUMA, render),
        accumulation: create("fsr accumulation", Self::MASK, render),
        luma_history: create("fsr luma history", Self::LUMA_HISTORY, render),
        history: FrameTexture::new(
          device,
          ["fsr history 0", "fsr history 1"][side],
          display,
          Self::HISTORY,
          wgpu::TextureUsages::COPY_SRC,
        ),
      }),
    }
  }

  pub(crate) fn is_sized(&self, render: (u32, u32), display: (u32, u32)) -> bool {
    self.render == render && self.display == display
  }
}
