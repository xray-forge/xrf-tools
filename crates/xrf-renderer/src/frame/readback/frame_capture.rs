use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy, RenderRect, RenderScreenshot};

use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::readback::readback_copy::ReadbackCopy;

/// Channel a capture's result is sent through.
pub(crate) type CaptureReply = Sender<XrfResult<RenderCaptureCopy>>;

/// Capture of a viewport's rectangle of a presented frame, copied from the renderer's own image so other windows cannot
/// cover it.
///
/// The copy is recorded with the frame and handed over once a later poll finds it mapped. A screenshot instead takes
/// the viewport's whole finished frame, drawn apart from the window without overlays and optionally with the level
/// object helpers.
pub(crate) struct FrameCapture {
  readback: Arc<GpuReadback>,
  rect: RenderRect,
  format: wgpu::TextureFormat,
  frame: u64,
  is_screenshot: bool,
  /// Screenshot options; the defaults for any other capture.
  screenshot: RenderScreenshot,
  /// Depth copy that gives a level map tile its coverage (`CopiedRows::write_coverage`).
  coverage: Option<Arc<GpuReadback>>,
}

impl FrameCapture {
  /// Creates a capture of `rect` of the frame number `frame`, with a buffer leased from `pool`.
  ///
  /// # Errors
  ///
  /// Returns an error when a capture cannot read `format`.
  pub(crate) fn new(pool: &ReadbackPool, format: wgpu::TextureFormat, rect: RenderRect, frame: u64) -> XrfResult<Self> {
    if !matches!(
      format,
      wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
    ) {
      return Err(XrfError::unsupported(format!("Capturing a {format:?} frame")));
    }

    Ok(Self {
      readback: Arc::new(CopiedRows::new((rect.width, rect.height)).lease_readback(pool)),
      rect,
      format,
      frame,
      is_screenshot: false,
      screenshot: RenderScreenshot::default(),
      coverage: None,
    })
  }

  /// Creates a screenshot of the frame number `frame` of a viewport of the given size in pixels.
  ///
  /// # Errors
  ///
  /// Returns an error when a capture cannot read `format`.
  pub(crate) fn new_screenshot(
    pool: &ReadbackPool,
    format: wgpu::TextureFormat,
    (width, height): (u32, u32),
    frame: u64,
  ) -> XrfResult<Self> {
    let rect: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width,
      height,
    };

    Ok(Self {
      is_screenshot: true,
      ..Self::new(pool, format, rect, frame)?
    })
  }

  /// Adds a depth copy for the coverage, as a map tile needs.
  pub(crate) fn with_coverage(self, pool: &ReadbackPool) -> Self {
    Self {
      coverage: Some(Arc::new(self.get_rows().lease_readback(pool))),
      ..self
    }
  }

  /// Sets the screenshot options.
  pub(crate) fn with_screenshot(self, screenshot: RenderScreenshot) -> Self {
    Self { screenshot, ..self }
  }

  /// Returns whether this is a screenshot, which the viewport's own pass copies out instead of the window's.
  pub(crate) fn is_screenshot(&self) -> bool {
    self.is_screenshot
  }

  /// Returns whether the view's level object helpers are drawn over the capture.
  pub(crate) fn is_helped(&self) -> bool {
    self.screenshot.is_helped
  }

  /// Returns the row layout shared by the picture's and the depth's copies.
  fn get_rows(&self) -> CopiedRows {
    CopiedRows::new(self.get_size())
  }

  /// Returns the captured width and height in pixels.
  pub(crate) fn get_size(&self) -> (u32, u32) {
    (self.rect.width, self.rect.height)
  }

  /// Returns the format of the captured frame.
  pub(crate) fn get_format(&self) -> wgpu::TextureFormat {
    self.format
  }

  /// Records the copy of the rectangle out of `texture`, to be requested once the copy is submitted.
  pub(crate) fn encode(&self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture) {
    self.get_rows().record(
      encoder,
      wgpu::TexelCopyTextureInfo {
        texture,
        mip_level: 0,
        origin: wgpu::Origin3d {
          x: self.rect.x.cast_unsigned(),
          y: self.rect.y.cast_unsigned(),
          z: 0,
        },
        aspect: wgpu::TextureAspect::All,
      },
      &self.readback,
    );
  }

  /// Returns the copy of a finished frame drawn apart at the capture's size.
  pub(crate) fn get_picture_copy(&self) -> ReadbackCopy<'_> {
    ReadbackCopy {
      rows: self.get_rows(),
      readback: &self.readback,
    }
  }

  /// Returns the copy of a map tile's depth target, or `None` for any other capture.
  pub(crate) fn get_coverage_copy(&self) -> Option<ReadbackCopy<'_>> {
    self.coverage.as_deref().map(|coverage| ReadbackCopy {
      rows: self.get_rows(),
      readback: coverage,
    })
  }

  /// Returns whether all copies were recorded; a frame that drew nothing records none.
  pub(crate) fn is_recorded(&self) -> bool {
    self.readback.is_recorded() && self.coverage.as_ref().is_none_or(|coverage| coverage.is_recorded())
  }

  /// Requests the copies back; call it after submitting the frame that records them.
  pub(crate) fn request(&self) {
    self.readback.request();

    if let Some(coverage) = &self.coverage {
      coverage.request();
    }
  }

  /// Returns the capture once all its copies are back, or `None` before that.
  ///
  /// The result can be read on any thread, as 8-bit RGBA rows from top to bottom, with a map tile's coverage in alpha.
  pub(crate) fn take(&self) -> Option<RenderCaptureCopy> {
    if !self.readback.is_back() || self.coverage.as_ref().is_some_and(|coverage| !coverage.is_back()) {
      return None;
    }

    let readback: Arc<GpuReadback> = Arc::clone(&self.readback);
    let coverage: Option<Arc<GpuReadback>> = self.coverage.clone();
    let rows: CopiedRows = self.get_rows();
    let format: wgpu::TextureFormat = self.format;
    let is_opaque_rgba: bool = self.is_screenshot && format == wgpu::TextureFormat::Rgba8Unorm;
    let frame: u64 = self.frame;

    Some(RenderCaptureCopy::new(move || {
      let (width, height): (u32, u32) = rows.get_size();
      // A frame drawn apart in RGBA is already opaque and read as copied. A window's image has its swapchain's format
      // and an alpha left over from the window's composition.
      let mut pixels: Vec<u8> = Self::read_back(&readback, |copied| {
        if is_opaque_rgba {
          rows.read(copied)
        } else {
          rows.read_opaque(copied, format)
        }
      })?;

      if let Some(coverage) = coverage {
        Self::read_back(&coverage, |copied| rows.write_coverage(copied, &mut pixels))?;
      }

      Ok(RenderCapture {
        width,
        height,
        pixels,
        frame,
      })
    }))
  }

  /// Reads `readback` with `read`, failing when it is not back yet.
  fn read_back<R>(readback: &GpuReadback, read: impl FnOnce(&[u8]) -> R) -> XrfResult<R> {
    readback
      .take(read)
      .unwrap_or_else(|| Err(XrfError::internal("A capture was read before it was back")))
  }
}
