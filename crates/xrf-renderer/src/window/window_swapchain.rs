#![expect(unsafe_code, reason = "creates a wgpu surface from a host's raw window handle")]

use std::cell::Cell;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RenderFrameRate, SurfaceTargetUnsafe};

use crate::context::gpu_context::GpuContext;
use crate::window::acquired_image::AcquiredImage;

/// The images a display shows of one native window, covering its whole client area.
pub(crate) struct WindowSwapchain {
  /// The image taken ahead of the frame drawing into it, until that frame takes it; dropped before the surface.
  acquired: Cell<Option<AcquiredImage>>,
  surface: wgpu::Surface<'static>,
  format: wgpu::TextureFormat,
  present_modes: Vec<wgpu::PresentMode>,
  usages: wgpu::TextureUsages,
  /// What it was last configured as: its size and how it presents; none once an image asks for it to be configured
  /// again.
  configured: Cell<Option<(u32, u32, wgpu::PresentMode)>>,
  /// Whether the surface was lost, which only a new one recovers from.
  is_lost: Cell<bool>,
  /// Frames in a row the surface gave no image for, and why the last one gave none.
  skipped: Cell<(u32, &'static str)>,
}

impl WindowSwapchain {
  /// Frames it may queue ahead of the display: one fewer misses every other refresh under the window's composition.
  const FRAME_LATENCY: u32 = 2;

  /// How many frames in a row a window may skip between the warnings that it does, so one stuck surface is reported
  /// without a line every frame.
  const SKIPS_REPORTED_EVERY: u32 = 600;

  /// Makes the swapchain presenting to `target`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU cannot present to the window.
  ///
  /// # Safety
  ///
  /// `target` names a live window, or a layer drawn in one, until the swapchain is dropped.
  pub(crate) unsafe fn new(context: &GpuContext, target: SurfaceTargetUnsafe) -> XrfResult<Self> {
    // SAFETY: the caller promised a window that outlives the swapchain, which holds the surface.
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
      is_lost: Cell::new(false),
      skipped: Cell::new((0, "")),
      surface,
      format,
    })
  }

  /// The eight-bit unorm swapchain format, of those the surface `offered`, the present writes for.
  ///
  /// Not sRGB: the present writes display-encoded values dithered by an eight-bit step, and an sRGB target would encode
  /// them again, so the page's cleared colours would not match the area around a viewport. DX12 and Metal surfaces
  /// always offer `Bgra8Unorm`; a Vulkan one offers what its driver lists.
  ///
  /// # Errors
  ///
  /// Returns an error naming what the surface offered where it offers neither.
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

  pub(crate) fn get_format(&self) -> wgpu::TextureFormat {
    self.format
  }

  /// Whether its images may be copied out of, which a capture of the window needs; the platform decides.
  pub(crate) fn is_copyable(&self) -> bool {
    self.usages.contains(wgpu::TextureUsages::COPY_SRC)
  }

  /// Whether the surface was lost: the window is then drawn into through a new one.
  pub(crate) fn is_lost(&self) -> bool {
    self.is_lost.get()
  }

  /// Has the next frame configure it again, as a size change would.
  pub(crate) fn configure_again(&self) {
    self.configured.set(None);
  }

  /// The size of the image taken ahead, which holds it as configured until that image is presented; none without one.
  pub(crate) fn get_held_size(&mut self) -> Option<(u32, u32)> {
    let image: &wgpu::SurfaceTexture = self.acquired.get_mut().as_ref()?.image.as_ref()?;

    Some((image.texture.width(), image.texture.height()))
  }

  /// Configures it `width` by `height`, presenting as `frame_rate` asks, where it is not so already.
  pub(crate) fn ready(&self, context: &GpuContext, frame_rate: &RenderFrameRate, (width, height): (u32, u32)) {
    let present_mode: wgpu::PresentMode = self.get_present_mode(frame_rate);

    if self.configured.get() != Some((width, height, present_mode)) {
      self.configure(context, width, height, present_mode);
    }
  }

  /// How its swapchain presents at `frame_rate`: waiting for vsync, or else as soon as drawn where the surface allows.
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

  /// Takes the next image ahead of the frame drawing into it (`take_acquired`).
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

  /// The image `acquire_ahead` took for this frame, if it took one.
  pub(crate) fn take_acquired(&self) -> Option<AcquiredImage> {
    self.acquired.take()
  }

  /// The next image to draw into, of the size `ready` configured; `None` where the surface gives none this time, which
  /// is logged as a run of skipped frames rather than frame by frame.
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

  /// The next image, or why the surface gave none, as a log line names it.
  fn take_image(&self) -> Result<wgpu::SurfaceTexture, &'static str> {
    match self.surface.get_current_texture() {
      wgpu::CurrentSurfaceTexture::Success(frame) => Ok(frame),
      // Drawn, then configured again for what the surface has become.
      wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
        self.configured.set(None);

        Ok(frame)
      }
      // Nothing to draw into this time; the swapchain itself is fine.
      wgpu::CurrentSurfaceTexture::Timeout => Err("a timeout"),
      wgpu::CurrentSurfaceTexture::Occluded => Err("an occluded window"),
      wgpu::CurrentSurfaceTexture::Outdated => {
        self.configured.set(None);

        Err("an outdated swapchain")
      }
      // Made again through a new surface.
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
    self.surface.configure(
      &context.device,
      &wgpu::SurfaceConfiguration {
        // Copied out of for captures where the platform allows it.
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
  }
}
