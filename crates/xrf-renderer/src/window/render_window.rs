#![expect(unsafe_code, reason = "makes a swapchain of the window its host keeps alive")]

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderFrameRate, RenderWindowHost};

use crate::context::gpu_context::GpuContext;
use crate::window::acquired_image::AcquiredImage;
use crate::window::display_target::DisplayTarget;
use crate::window::window_backdrop::WindowBackdrop;
use crate::window::window_image::WindowImage;
use crate::window::window_swapchain::WindowSwapchain;

/// One window as it is drawn into, its viewports rectangles of it: through its swapchain while a display shows it, or
/// into an image of its own where none does, its host offscreen or hidden and drawn anyway.
pub(crate) struct RenderWindow {
  host: Arc<dyn RenderWindowHost>,
  /// None for an offscreen host, which nothing presents.
  swapchain: Option<WindowSwapchain>,
  /// The image it is composed into while nothing shows it, let go once it shows again.
  offscreen: Option<wgpu::Texture>,
  /// What its page's backdrop is painted with, once it is.
  backdrop: Option<WindowBackdrop>,
}

impl RenderWindow {
  /// What an offscreen window is drawn in: the first format the present writes for, as most displays take it, so an
  /// offscreen run compiles the pipelines a shown one does.
  const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

  /// # Errors
  ///
  /// Returns an error when the GPU cannot present to the window.
  pub(crate) fn new(context: &GpuContext, host: Arc<dyn RenderWindowHost>) -> XrfResult<Self> {
    // SAFETY: `RenderWindowHost`'s contract keeps the window alive until its last viewport's detach is handled, and the
    // thread lets the window's swapchain go as it handles that detach.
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

  pub(crate) fn get_backdrop(&self) -> Option<&WindowBackdrop> {
    self.backdrop.as_ref()
  }

  /// Where its backdrop is kept, for the backdrop pass to make and write.
  pub(crate) fn get_backdrop_slot(&mut self) -> &mut Option<WindowBackdrop> {
    &mut self.backdrop
  }

  /// What it is drawn into, shown or not: one format, so hiding it makes no pipeline.
  pub(crate) fn get_target(&self) -> DisplayTarget {
    DisplayTarget {
      format: self
        .swapchain
        .as_ref()
        .map_or(Self::OFFSCREEN_FORMAT, WindowSwapchain::get_format),
    }
  }

  /// Whether the image it was readied with may be copied out of, which a capture of the window needs.
  pub(crate) fn is_copyable(&self) -> bool {
    self.offscreen.is_some() || self.swapchain.as_ref().is_some_and(WindowSwapchain::is_copyable)
  }

  /// Whether its surface was lost: the window is then drawn into through a new one.
  pub(crate) fn is_lost(&self) -> bool {
    self.swapchain.as_ref().is_some_and(WindowSwapchain::is_lost)
  }

  /// Has the next frame configure its swapchain again, as a size change would.
  pub(crate) fn configure_again(&self) {
    if let Some(swapchain) = &self.swapchain {
      swapchain.configure_again();
    }
  }

  /// Readies what a frame draws into at the window's size now, answering the size: its swapchain, presenting as
  /// `frame_rate` asks, or its offscreen image where no display shows it. `None` while it is not drawn: sized to
  /// nothing, or hidden unless `is_drawn_hidden`. An image taken ahead is drawn into first, at its size.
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

  /// Makes its offscreen image `width` by `height`, where it is not so already, copied out of for captures.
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

  /// Takes its swapchain's next image before the frame reads its cameras, configured first as `ready` does, so the
  /// frame starts from the cameras of when the swapchain let it start; the frame then draws into it
  /// (`take_acquired`). An image still held from a frame that did not present it is kept, and nothing is taken while
  /// no display shows the window or its surface is lost.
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

  /// The image `acquire_ahead` took for this frame, if it took one.
  pub(crate) fn take_acquired(&self) -> Option<AcquiredImage> {
    self.swapchain.as_ref()?.take_acquired()
  }

  /// The next image to draw into, of the size `ready` answered; `None` where its surface gives none this time.
  pub(crate) fn acquire(&self) -> Option<WindowImage> {
    match &self.offscreen {
      Some(image) => Some(WindowImage::Offscreen(image.clone())),
      None => self.swapchain.as_ref()?.acquire().map(WindowImage::Swapchain),
    }
  }
}
