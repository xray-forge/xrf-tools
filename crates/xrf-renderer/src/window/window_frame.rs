use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderRect, RenderViewportId};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureAccess};

use crate::frame::jitter_guard::JitterGuard;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::pass::view::view_binding::ViewBinding;
use crate::pass::window::overlay_draw::OverlayDraw;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;
use crate::window::acquired_image::AcquiredImage;
use crate::window::composed_overlays::ComposedOverlays;
use crate::window::composed_view::ComposedView;
use crate::window::display_target::DisplayTarget;
use crate::window::render_window::RenderWindow;
use crate::window::window_backdrop::WindowBackdrop;
use crate::window::window_composition::WindowComposition;
use crate::window::window_passes::WindowPasses;
use crate::window::window_viewport::WindowViewport;

/// A window this frame draws: what it presents into, each viewport drawn into it, what the page is cleared to around
/// them and whether its backdrop is painted over that; and the image it draws into, taken once every view's work is
/// recorded, so the render thread readies the frame while the GPU still draws the last, or taken ahead of the frame
/// where its host is low latency (`RenderWindow::acquire_ahead`).
pub(crate) struct WindowFrame {
  pub key: u64,
  pub target: DisplayTarget,
  /// What it is composed into this frame.
  pub composition: WindowComposition,
  /// Size in device pixels this frame.
  pub width: u32,
  pub height: u32,
  /// Whether its image may be copied out of (`RenderWindow::is_copyable`), which a capture of what it shows needs.
  pub is_copyable: bool,
  pub drawn: Vec<WindowViewport>,
  pub clear: wgpu::Color,
  pub is_backdrop_painted: bool,
  /// The image, once acquired; none before, or where the surface gave none.
  pub image: Option<wgpu::SurfaceTexture>,
  /// How long the image took to acquire within the frame, which the render thread's time leaves out.
  pub acquire: Duration,
  /// How long the image took to acquire ahead of the frame, before its time on the render thread began, so nothing
  /// leaves it out; the acquire phase reports the two summed.
  pub acquire_ahead: Duration,
}

impl WindowFrame {
  /// A frame of `window` composed `width` by `height` pixels of `drawn`, its image not yet taken and nothing painted
  /// around them.
  pub(crate) fn new(
    key: u64,
    window: &RenderWindow,
    composition: WindowComposition,
    (width, height): (u32, u32),
    drawn: Vec<WindowViewport>,
  ) -> Self {
    Self {
      key,
      target: window.get_target(),
      composition,
      width,
      height,
      // A stand-in is always copied out of.
      is_copyable: composition == WindowComposition::Unseen || window.is_copyable(),
      drawn,
      clear: wgpu::Color::TRANSPARENT,
      is_backdrop_painted: false,
      image: None,
      acquire: Duration::ZERO,
      acquire_ahead: Duration::ZERO,
    }
  }

  /// Whether it has something to compose into this frame: its image, or its stand-in.
  pub(crate) fn has_target(&self) -> bool {
    self.image.is_some() || self.composition == WindowComposition::Unseen
  }

  /// Whether it draws the viewport `id` this frame.
  pub(crate) fn is_drawn(&self, id: RenderViewportId) -> bool {
    self.drawn.iter().any(|drawn| drawn.id == id)
  }

  /// Takes the window's next image, the one taken ahead of the frame where there is one, timing the wait.
  pub(crate) fn acquire(&mut self, window: &RenderWindow) {
    if let Some(AcquiredImage { image, wait }) = window.take_acquired() {
      self.image = image;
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

  /// A pass over its image cleared to the page's colour, where it took one, for what is drawn without the frame graph:
  /// UI overlays while passes build, or nothing at all for a frame given up.
  pub(crate) fn begin_clear<'a>(&self, encoder: &'a mut wgpu::CommandEncoder) -> Option<wgpu::RenderPass<'a>> {
    let view: wgpu::TextureView = self
      .image
      .as_ref()?
      .texture
      .create_view(&wgpu::TextureViewDescriptor::default());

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

  /// Declares the window composition into `target`: page backdrop, each viewport's picture or grid cropped to the
  /// window, overlays, viewport `ui_overlays` on top, then viewport `captures` copied out.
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

        // The whole viewport, past the window's edges where it reaches them, cropped to what the window shows.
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
