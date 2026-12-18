use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy, RenderRect, RenderScreenshot};

use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::readback::readback_copy::ReadbackCopy;

/// Where a capture's reply goes.
pub(crate) type CaptureReply = Sender<XrfResult<RenderCaptureCopy>>;

/// A viewport's rectangle of a presented frame on its way back, for a capture asked of the renderer rather than of the
/// screen, which another window may cover: copied out with the frame, handed over once a later frame's poll finds it
/// mapped.
/// A screenshot's is the viewport's finished frame whole, drawn apart from the window without its overlays, its level
/// object helpers over it where asked.
pub(crate) struct FrameCapture {
  readback: Arc<GpuReadback>,
  rect: RenderRect,
  format: wgpu::TextureFormat,
  frame: u64,
  is_screenshot: bool,
  /// How a screenshot is drawn, the defaults for any other capture.
  screenshot: RenderScreenshot,
  /// A level map's tile's depth on its way back beside it, its coverage (`CopiedRows::write_coverage`).
  coverage: Option<Arc<GpuReadback>>,
}

impl FrameCapture {
  /// A capture of `rect` of a frame of `format`, the frame `frame`, waiting for its copy in a buffer of `pool`'s.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame of a format a capture cannot read.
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

  /// A screenshot of a viewport `size` pixels across, drawn in `format`, the frame `frame`, waiting for its copy.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame of a format a capture cannot read.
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

  /// The same, its depth's coverage waiting for its copy too, as a map's tile's is.
  pub(crate) fn with_coverage(self, pool: &ReadbackPool) -> Self {
    Self {
      coverage: Some(Arc::new(self.get_rows().lease_readback(pool))),
      ..self
    }
  }

  /// The same, drawn as `screenshot` asks.
  pub(crate) fn with_screenshot(self, screenshot: RenderScreenshot) -> Self {
    Self { screenshot, ..self }
  }

  /// Whether it is a screenshot, which its viewport's own pass copies out rather than the window's.
  pub(crate) fn is_screenshot(&self) -> bool {
    self.is_screenshot
  }

  /// Whether its view's level object helpers are drawn over it.
  pub(crate) fn is_helped(&self) -> bool {
    self.screenshot.is_helped
  }

  /// How its copies lie in their buffers, its picture's and its depth's alike.
  fn get_rows(&self) -> CopiedRows {
    CopiedRows::new(self.get_size())
  }

  /// The pixels it copies across and down.
  pub(crate) fn get_size(&self) -> (u32, u32) {
    (self.rect.width, self.rect.height)
  }

  /// The format it reads.
  pub(crate) fn get_format(&self) -> wgpu::TextureFormat {
    self.format
  }

  /// Copies its rectangle out of `texture`, the frame drawn; asked for once the copy is submitted.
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

  /// The copy of a finished frame presented apart at its size, a screenshot's or a shot's.
  pub(crate) fn get_picture_copy(&self) -> ReadbackCopy<'_> {
    ReadbackCopy {
      rows: self.get_rows(),
      readback: &self.readback,
    }
  }

  /// The copy of a level map's tile's depth, the frame's depth target, beside its picture; none for any other capture.
  pub(crate) fn get_coverage_copy(&self) -> Option<ReadbackCopy<'_>> {
    self.coverage.as_deref().map(|coverage| ReadbackCopy {
      rows: self.get_rows(),
      readback: coverage,
    })
  }

  /// Whether its copies were recorded with the frame, which a frame that drew nothing of it did not.
  pub(crate) fn is_recorded(&self) -> bool {
    self.readback.is_recorded() && self.coverage.as_ref().is_none_or(|coverage| coverage.is_recorded())
  }

  /// Asks for the copy back, after the frame copying it is submitted.
  pub(crate) fn request(&self) {
    self.readback.request();

    if let Some(coverage) = &self.coverage {
      coverage.request();
    }
  }

  /// The capture once it is back, for whoever asked to read on a thread of their own: eight bit RGBA rows top to bottom,
  /// a map tile's alpha its coverage. Nothing while it, or a map tile's depth, is on its way.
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
      // A frame drawn apart in RGBA lands opaque, as its present and helpers write it, so it is read as copied; a
      // window's image is read in its swapchain's format, its alpha whatever the window's composition left.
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

  /// What `read` makes of `readback`, found back before it was handed over.
  fn read_back<R>(readback: &GpuReadback, read: impl FnOnce(&[u8]) -> R) -> XrfResult<R> {
    readback
      .take(read)
      .unwrap_or_else(|| Err(XrfError::internal("A capture was read before it was back")))
  }
}
