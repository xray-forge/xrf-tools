/// Format that a frame is presented in: a window swapchain's, or that of a capture's own texture.
///
/// Every target is 8-bit and takes the display transform's sRGB values; HDR displays are not supported.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DisplayTarget {
  pub format: wgpu::TextureFormat,
}

impl DisplayTarget {
  /// Target of screenshots, capture shots and sequence frames, whatever the window's format.
  pub(crate) const CAPTURE: Self = Self {
    format: wgpu::TextureFormat::Rgba8Unorm,
  };
}
