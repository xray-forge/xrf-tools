#![expect(unsafe_code, reason = "creates a wgpu surface from a host's raw window handle")]

use std::cell::Cell;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_reflex::Reflex;
use xrf_renderer_contract::{RenderFrameRate, SurfaceTargetUnsafe};

use crate::context::gpu_context::GpuContext;
use crate::window::acquired_image::AcquiredImage;

/// Swapchain of one native window, covering its whole client area.
pub(crate) struct WindowSwapchain {
  /// Image acquired ahead, until its frame takes it; dropped before the surface.
  acquired: Cell<Option<AcquiredImage>>,
  surface: wgpu::Surface<'static>,
  format: wgpu::TextureFormat,
  present_modes: Vec<wgpu::PresentMode>,
  usages: wgpu::TextureUsages,
  /// Last configured size and present mode; `None` when it must be configured again.
  configured: Cell<Option<(u32, u32, wgpu::PresentMode)>>,
  /// Whether it was configured, which makes a new swapchain, since `take_new` last asked.
  is_new: Cell<bool>,
  /// Whether the surface was lost, which needs a new surface.
  is_lost: Cell<bool>,
  /// Number of consecutive frames without an image, and the reason for the last one.
  skipped: Cell<(u32, &'static str)>,
}

impl WindowSwapchain {
  /// Frames queued ahead of the display; with one fewer, every other refresh is missed under the window's composition.
  const FRAME_LATENCY: u32 = 2;

  /// Consecutive skipped frames between warnings, so a stuck surface does not log every frame.
  const SKIPS_REPORTED_EVERY: u32 = 600;

  /// Creates the swapchain that presents to `target`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU cannot present to the window.
  ///
  /// # Safety
  ///
  /// `target` must name a live window, or a layer drawn in one, until the swapchain is dropped.
  pub(crate) unsafe fn new(context: &GpuContext, target: SurfaceTargetUnsafe) -> XrfResult<Self> {
    // SAFETY: the caller guarantees that the window outlives the swapchain, which holds the surface.
    let surface: wgpu::Surface<'static> = unsafe {
      context
        .instance
        .create_surface_unsafe(target)
        .map_err(|error| XrfError::internal(format!("Cannot draw into the window: {error}")))?
    };
    let capabilities: wgpu::SurfaceCapabilities = surface.get_capabilities(&context.adapter);
    let format: wgpu::TextureFormat = Self::choose_format(&capabilities.formats)?;

    log::info!(
      "Window swapchain on {}: {format:?}, present modes {:?}",
      context.backend.get_label(),
      capabilities.present_modes
    );

    Ok(Self {
      acquired: Cell::new(None),
      present_modes: capabilities.present_modes,
      usages: capabilities.usages,
      configured: Cell::new(None),
      is_new: Cell::new(false),
      is_lost: Cell::new(false),
      skipped: Cell::new((0, "")),
      surface,
      format,
    })
  }

  /// Returns the 8-bit unorm format to use out of those the surface `offered`.
  ///
  /// An sRGB format would encode the display-encoded, dithered output a second time, and the page's clear colour would
  /// not match the area around a viewport. DX12 and Metal surfaces always offer `Bgra8Unorm`; Vulkan ones depend on the
  /// driver.
  ///
  /// # Errors
  ///
  /// Returns an error naming the offered formats when neither supported one is among them.
  pub(crate) fn choose_format(offered: &[wgpu::TextureFormat]) -> XrfResult<wgpu::TextureFormat> {
    [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm]
      .into_iter()
      .find(|it| offered.contains(it))
      .ok_or_else(|| {
        XrfError::unsupported(format!(
          "Cannot draw into the window: its surface offers {offered:?}, none of them Bgra8Unorm or Rgba8Unorm, the \
           formats the present writes for"
        ))
      })
  }

  pub(crate) fn get_surface(&self) -> &wgpu::Surface<'static> {
    &self.surface
  }

  pub(crate) fn get_format(&self) -> wgpu::TextureFormat {
    self.format
  }

  /// Returns whether the swapchain's images can be copied from, as a window capture needs; this depends on the
  /// platform.
  pub(crate) fn is_copyable(&self) -> bool {
    self.usages.contains(wgpu::TextureUsages::COPY_SRC)
  }

  /// Returns whether the surface was lost; a new one must then be created.
  pub(crate) fn is_lost(&self) -> bool {
    self.is_lost.get()
  }

  /// Returns whether it was configured since the last call.
  pub(crate) fn take_new(&self) -> bool {
    self.is_new.take()
  }

  /// Makes the next frame configure it again.
  pub(crate) fn configure_again(&self) {
    self.configured.set(None);
  }

  /// Returns the size of the image acquired ahead, if any; the swapchain keeps that configuration until it is
  /// presented.
  pub(crate) fn get_held_size(&mut self) -> Option<(u32, u32)> {
    let image: &wgpu::SurfaceTexture = self.acquired.get_mut().as_ref()?.image.as_ref()?;

    Some((image.texture.width(), image.texture.height()))
  }

  /// Configures it to `width` by `height`, presenting as `frame_rate` asks, unless it already is.
  pub(crate) fn ready(&self, context: &GpuContext, frame_rate: &RenderFrameRate, (width, height): (u32, u32)) {
    let present_mode: wgpu::PresentMode = self.get_present_mode(frame_rate);

    if self.configured.get() != Some((width, height, present_mode)) {
      self.configure(context, width, height, present_mode);
    }
  }

  /// Returns the present mode for `frame_rate`: `Fifo` with vsync, otherwise an uncapped mode if the surface supports
  /// one.
  fn get_present_mode(&self, frame_rate: &RenderFrameRate) -> wgpu::PresentMode {
    if frame_rate.is_vsync {
      wgpu::PresentMode::Fifo
    } else {
      [wgpu::PresentMode::Immediate, wgpu::PresentMode::Mailbox]
        .into_iter()
        .find(|it| self.present_modes.contains(it))
        .unwrap_or(wgpu::PresentMode::Fifo)
    }
  }

  /// Acquires the next image before the frame that draws into it (`take_acquired`).
  pub(crate) fn acquire_ahead(&self) {
    let acquiring: Instant = Instant::now();
    let image: Option<wgpu::SurfaceTexture> = {
      xrf_profiler::scope!("acquire");

      self.acquire()
    };

    self.acquired.set(Some(AcquiredImage {
      image,
      wait: acquiring.elapsed(),
    }));
  }

  /// Takes the image `acquire_ahead` acquired for this frame, if any.
  pub(crate) fn take_acquired(&self) -> Option<AcquiredImage> {
    self.acquired.take()
  }

  /// Acquires the next image at the size `ready` configured, or returns `None` when the surface gives none.
  ///
  /// Skipped frames are logged as a run rather than one by one.
  pub(crate) fn acquire(&self) -> Option<wgpu::SurfaceTexture> {
    let frame: Result<wgpu::SurfaceTexture, &'static str> = self.take_image();
    let (count, reason) = self.skipped.get();

    match &frame {
      Ok(_) if count > 0 => {
        log::info!("Window presents again after {count} skipped frames, the last for {reason}");
        self.skipped.set((0, ""));
      }
      Ok(_) => {}
      Err(reason) => {
        let count: u32 = count + 1;

        if count == 1 || count.is_multiple_of(Self::SKIPS_REPORTED_EVERY) {
          log::warn!("Window frame skipped for {reason}, {count} in a row");
        }

        self.skipped.set((count, reason));
      }
    }

    frame.ok()
  }

  /// Returns the next image, or the reason the surface gave none, worded for the log.
  fn take_image(&self) -> Result<wgpu::SurfaceTexture, &'static str> {
    match self.surface.get_current_texture() {
      wgpu::CurrentSurfaceTexture::Success(frame) => Ok(frame),
      // The image is still drawn, and the swapchain is configured again for the changed surface.
      wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
        self.configured.set(None);

        Ok(frame)
      }
      // No image this time, but the swapchain itself is fine.
      wgpu::CurrentSurfaceTexture::Timeout => Err("a timeout"),
      wgpu::CurrentSurfaceTexture::Occluded => Err("an occluded window"),
      wgpu::CurrentSurfaceTexture::Outdated => {
        self.configured.set(None);

        Err("an outdated swapchain")
      }
      // A new surface must be created.
      wgpu::CurrentSurfaceTexture::Lost => {
        self.is_lost.set(true);

        Err("a lost surface")
      }
      wgpu::CurrentSurfaceTexture::Validation => {
        self.configured.set(None);

        Err("a validation error")
      }
    }
  }

  fn configure(&self, context: &GpuContext, width: u32, height: u32, present_mode: wgpu::PresentMode) {
    Reflex::configure(
      &context.device,
      &self.surface,
      &wgpu::SurfaceConfiguration {
        // Captures copy from it where the platform allows.
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | (self.usages & wgpu::TextureUsages::COPY_SRC),
        format: self.format,
        width,
        height,
        present_mode,
        desired_maximum_frame_latency: Self::FRAME_LATENCY,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        color_space: wgpu::SurfaceColorSpace::Auto,
      },
    );
    self.configured.set(Some((width, height, present_mode)));
    self.is_new.set(true);
  }
}
