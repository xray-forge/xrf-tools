use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderRect, RenderViewportId};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureAccess};

use crate::feature::page::overlay::overlay_draw::OverlayDraw;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::pass::view::view_binding::ViewBinding;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;
use crate::window::acquired_image::AcquiredImage;
use crate::window::backdrop::window_backdrop::WindowBackdrop;
use crate::window::composed_overlays::ComposedOverlays;
use crate::window::composed_view::ComposedView;
use crate::window::display_target::DisplayTarget;
use crate::window::render_window::RenderWindow;
use crate::window::window_image::WindowImage;
use crate::window::window_passes::WindowPasses;
use crate::window::window_viewport::WindowViewport;

/// Window drawn this frame: its display target, viewports, clear colour, whether its backdrop is drawn, and its image.
///
/// The image is acquired after all views are recorded, so the render thread works while the GPU still draws the last
/// frame, or before the frame for a low-latency host (`RenderWindow::acquire_ahead`).
pub(crate) struct WindowFrame {
  pub key: u64,
  pub target: DisplayTarget,
  /// Size in device pixels this frame.
  pub width: u32,
  pub height: u32,
  /// Whether the image can be copied from (`RenderWindow::is_copyable`), as a window capture needs.
  pub is_copyable: bool,
  pub drawn: Vec<WindowViewport>,
  pub clear: wgpu::Color,
  pub is_backdrop_painted: bool,
  /// Acquired image; `None` before that or when the surface gave none.
  pub image: Option<WindowImage>,
  /// Wait for the image within the frame, subtracted from the render thread time.
  pub acquire: Duration,
  /// Wait for the image before the frame, outside the render thread time; the acquire phase reports the sum of both.
  pub acquire_ahead: Duration,
}

impl WindowFrame {
  /// Creates a frame of `window` at `width` by `height` pixels that shows `drawn`, without an image or a backdrop yet.
  pub(crate) fn new(key: u64, window: &RenderWindow, (width, height): (u32, u32), drawn: Vec<WindowViewport>) -> Self {
    Self {
      key,
      target: window.get_target(),
      width,
      height,
      is_copyable: window.is_copyable(),
      drawn,
      clear: wgpu::Color::TRANSPARENT,
      is_backdrop_painted: false,
      image: None,
      acquire: Duration::ZERO,
      acquire_ahead: Duration::ZERO,
    }
  }

  /// Returns whether the frame draws viewport `id`.
  pub(crate) fn is_drawn(&self, id: RenderViewportId) -> bool {
    self.drawn.iter().any(|drawn| drawn.id == id)
  }

  /// Takes the image acquired ahead, or acquires the next one and times the wait.
  pub(crate) fn acquire(&mut self, window: &RenderWindow) {
    if let Some(AcquiredImage { image, wait }) = window.take_acquired() {
      self.image = image.map(WindowImage::Swapchain);
      self.acquire_ahead = wait;

      return;
    }

    let acquiring: Instant = Instant::now();

    self.image = {
      xrf_profiler::scope!("acquire");

      window.acquire()
    };
    self.acquire = acquiring.elapsed();
  }

  /// Begins a pass over the image that clears it to the page's colour, or returns `None` without an image.
  ///
  /// It serves drawing outside the frame graph: UI overlays while passes build, and abandoned frames.
  pub(crate) fn begin_clear<'a>(&self, encoder: &'a mut wgpu::CommandEncoder) -> Option<wgpu::RenderPass<'a>> {
    let view: wgpu::TextureView = self.image.as_ref()?.create_view();

    Some(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("window clear"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(self.clear),
          store: wgpu::StoreOp::Store,
        },
      })],
      ..Default::default()
    }))
  }

  /// Declares the window composition into `target`: the page backdrop, each viewport's picture or grid cropped to the
  /// window, the overlays, the `ui_overlays` on top, then the copies of `captures`.
  #[expect(
    clippy::too_many_arguments,
    reason = "the parts of one window's composition, each from its own owner"
  )]
  pub(crate) fn declare<'a>(
    &self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    target: &'a wgpu::TextureView,
    backdrop: Option<&'a WindowBackdrop>,
    composed: Vec<ComposedView<'a>>,
    ui_overlays: Vec<&'a ViewportUiOverlay>,
    WindowPasses {
      backdrop: backdrop_pass,
      present,
      overlay,
      grid,
      ui_overlay: ui_overlay_pass,
    }: WindowPasses<'a>,
    captures: impl IntoIterator<Item = &'a FrameCapture>,
  ) {
    let format: wgpu::TextureFormat = self.target.format;
    let (width, height): (u32, u32) = (self.width, self.height);

    graph.begin_group("window");

    let window_texture: GraphTexture = bindings.import_view(graph, "window", target);
    let window = JitterGuard::PRESENT_READS
      .into_iter()
      .fold(graph.add_raster_pass("window"), |builder, tag| builder.tag(tag));
    let declared = composed.iter().fold(
      window.color(GraphColorAttachment::new(
        window_texture,
        wgpu::LoadOp::Clear(self.clear),
      )),
      |builder, view| {
        let builder = match &view.present {
          Some(present) => builder.parameters(present),
          None => builder,
        };

        match &view.overlays {
          Some(overlays) => builder.parameters(&overlays.parameters),
          None => builder,
        }
      },
    );

    declared.record(move |context| {
      if let Some(backdrop) = backdrop {
        backdrop_pass.draw(context.get_pass(), format, backdrop);
      }

      for view in &composed {
        let (rect, shown, binding): (RenderRect, RenderRect, &ViewBinding) = (view.rect, view.shown, view.binding);
        let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

        // The viewport's whole rectangle may extend past the window, so it is cropped to the visible part.
        pass.set_viewport(
          rect.x as f32,
          rect.y as f32,
          rect.width as f32,
          rect.height as f32,
          0.0,
          1.0,
        );
        pass.set_scissor_rect(
          shown.x.cast_unsigned(),
          shown.y.cast_unsigned(),
          shown.width,
          shown.height,
        );

        match &view.present {
          Some(parameters) => present.draw(context, format, binding, parameters),
          None => grid.draw(pass, binding),
        }

        if let Some(ComposedOverlays { parameters, overlays }) = &view.overlays {
          overlay.draw(
            context,
            format,
            OverlayDraw {
              view: binding,
              parameters,
              overlays: Some(*overlays),
              helpers: view.helpers,
            },
          );
        }
      }

      for ui_overlay in &ui_overlays {
        ui_overlay_pass.draw(context.get_pass(), format, width, height, ui_overlay);
      }
    });

    for capture in captures {
      graph
        .add_encoder_pass("capture")
        .texture(window_texture, GraphTextureAccess::CopySource)
        .keep()
        .record(move |context| {
          let texture: &wgpu::Texture = context.get_texture(window_texture).texture;

          capture.encode(context.get_encoder(), texture);
        });
    }
  }
}
