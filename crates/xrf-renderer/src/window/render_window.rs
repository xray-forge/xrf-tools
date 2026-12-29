#![expect(unsafe_code, reason = "makes a swapchain of the window its host keeps alive")]

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderFrameRate, RenderWindowHost};

use crate::context::gpu_context::GpuContext;
use crate::window::acquired_image::AcquiredImage;
use crate::window::backdrop::window_backdrop::WindowBackdrop;
use crate::window::display_target::DisplayTarget;
use crate::window::window_image::WindowImage;
use crate::window::window_swapchain::WindowSwapchain;

/// Window the renderer draws into: through its swapchain while visible, or into its own image when its host is
/// offscreen, or hidden and still drawn.
pub(crate) struct RenderWindow {
  host: Arc<dyn RenderWindowHost>,
  /// `None` for an offscreen host, which presents nothing.
  swapchain: Option<WindowSwapchain>,
  /// Image it is composed into while not visible, dropped once it is visible again.
  offscreen: Option<wgpu::Texture>,
  /// Page backdrop resources, created on first use.
  backdrop: Option<WindowBackdrop>,
}

impl RenderWindow {
  /// Format of an offscreen window: the present pass's first choice, which most displays use, so an offscreen run
  /// compiles the same pipelines as a visible one.
  const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

  /// # Errors
  ///
  /// Returns an error when the GPU cannot present to the window.
  pub(crate) fn new(context: &GpuContext, host: Arc<dyn RenderWindowHost>) -> XrfResult<Self> {
    // SAFETY: `RenderWindowHost`'s contract keeps the window alive until its last viewport's detach is handled, and the
    // thread drops the window's swapchain as it handles that detach.
    let swapchain: Option<WindowSwapchain> = host
      .get_surface_target()
      .map(|target| unsafe { WindowSwapchain::new(context, target) })
      .transpose()?;

    if swapchain.is_none() {
      log::info!(
        "Window drawn offscreen: {:?}, presented nowhere",
        Self::OFFSCREEN_FORMAT
      );
    }

    Ok(Self {
      host,
      swapchain,
      offscreen: None,
      backdrop: None,
    })
  }

  /// Returns the surface of a low-latency window, or `None` for any other and an offscreen one.
  pub(crate) fn get_low_latency_surface(&self) -> Option<&wgpu::Surface<'static>> {
    self
      .swapchain
      .as_ref()
      .filter(|_| self.host.is_low_latency())
      .map(WindowSwapchain::get_surface)
  }

  /// Returns whether a low-latency window's swapchain was replaced since the last call.
  pub(crate) fn take_new_low_latency_swapchain(&self) -> bool {
    self.host.is_low_latency() && self.swapchain.as_ref().is_some_and(WindowSwapchain::take_new)
  }

  pub(crate) fn get_backdrop(&self) -> Option<&WindowBackdrop> {
    self.backdrop.as_ref()
  }

  /// Returns the slot where the backdrop pass creates and updates the backdrop.
  pub(crate) fn get_backdrop_slot(&mut self) -> &mut Option<WindowBackdrop> {
    &mut self.backdrop
  }

  /// Returns the display target, the same whether visible or hidden, so hiding the window creates no pipelines.
  pub(crate) fn get_target(&self) -> DisplayTarget {
    DisplayTarget {
      format: self
        .swapchain
        .as_ref()
        .map_or(Self::OFFSCREEN_FORMAT, WindowSwapchain::get_format),
    }
  }

  /// Returns whether the readied image can be copied from, as a window capture needs.
  pub(crate) fn is_copyable(&self) -> bool {
    self.offscreen.is_some() || self.swapchain.as_ref().is_some_and(WindowSwapchain::is_copyable)
  }

  /// Returns whether the surface was lost; a new one must then be created.
  pub(crate) fn is_lost(&self) -> bool {
    self.swapchain.as_ref().is_some_and(WindowSwapchain::is_lost)
  }

  /// Makes the next frame configure the swapchain again.
  pub(crate) fn configure_again(&self) {
    if let Some(swapchain) = &self.swapchain {
      swapchain.configure_again();
    }
  }

  /// Readies the frame's target at the window's current size and returns that size: its swapchain, presenting as
  /// `frame_rate` asks, or its offscreen image.
  ///
  /// Returns `None` when the window has no area, or is hidden and `is_drawn_hidden` is not set. An image already
  /// acquired keeps its own size.
  pub(crate) fn ready(
    &mut self,
    context: &GpuContext,
    frame_rate: &RenderFrameRate,
    is_drawn_hidden: bool,
  ) -> Option<(u32, u32)> {
    if let Some(size) = self.swapchain.as_mut().and_then(WindowSwapchain::get_held_size) {
      self.offscreen = None;

      return Some(size);
    }

    let (width, height): (u32, u32) = self.host.get_client_size();

    if width == 0 || height == 0 {
      return None;
    }

    match &self.swapchain {
      Some(swapchain) if !self.host.is_hidden() => {
        self.offscreen = None;
        swapchain.ready(context, frame_rate, (width, height));
      }
      Some(_) if !is_drawn_hidden => return None,
      _ => self.ready_offscreen(&context.device, (width, height)),
    }

    Some((width, height))
  }

  /// Creates the offscreen image at `width` by `height`, unless it has that size; captures can copy from it.
  fn ready_offscreen(&mut self, device: &wgpu::Device, (width, height): (u32, u32)) {
    let is_sized: bool = self
      .offscreen
      .as_ref()
      .is_some_and(|image| image.width() == width && image.height() == height);

    if is_sized {
      return;
    }

    self.offscreen = Some(device.create_texture(&wgpu::TextureDescriptor {
      label: Some("offscreen window"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: self.get_target().format,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
      texture_binding_view_dimension: None,
    }));
  }

  /// Acquires the swapchain's next image before the frame reads its cameras, configuring it first as `ready` does.
  ///
  /// The wait for the swapchain then does not age the cameras; the frame draws into the image through `take_acquired`.
  /// An image still held from a frame that did not present is kept, and none is acquired while the window is not
  /// visible or its surface is lost.
  pub(crate) fn acquire_ahead(&mut self, context: &GpuContext, frame_rate: &RenderFrameRate) {
    let is_held: bool = self
      .swapchain
      .as_mut()
      .is_some_and(|swapchain| swapchain.get_held_size().is_some());

    if is_held || self.is_lost() || self.ready(context, frame_rate, false).is_none() || self.offscreen.is_some() {
      return;
    }

    if let Some(swapchain) = &self.swapchain {
      swapchain.acquire_ahead();
    }
  }

  /// Takes the image `acquire_ahead` acquired for this frame, if any.
  pub(crate) fn take_acquired(&self) -> Option<AcquiredImage> {
    self.swapchain.as_ref()?.take_acquired()
  }

  /// Acquires the next image at the size `ready` returned, or returns `None` when the surface gives none.
  pub(crate) fn acquire(&self) -> Option<WindowImage> {
    match &self.offscreen {
      Some(image) => Some(WindowImage::Offscreen(image.clone())),
      None => self.swapchain.as_ref()?.acquire().map(WindowImage::Swapchain),
    }
  }
}
