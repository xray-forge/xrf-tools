use std::time::{Duration, Instant};

use wgpu::util::StagingBelt;
use xrf_dlss::Dlss;

use super::RenderThread;
use crate::contract::viewport::render_rect::RenderRect;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::timing::frame_phases::FramePhases;
use crate::thread::gpu::starting_gpu::StartingGpu;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::reported_graph::ReportedGraph;
use crate::viewport::viewport_device::ViewportDevice;
use crate::window::display_target::DisplayTarget;
use crate::window::window_frame::WindowFrame;
use crate::window::window_viewport::WindowViewport;

impl RenderThread {
  /// Draws, while passes build, each window a host sent a UI overlay for: cleared to the page backdrop, UI overlays
  /// drawn, presented and counted in viewport reports. Returns whether any window was presented.
  pub(super) fn draw_starting(&mut self) -> bool {
    let Some(mut starting) = self.starting.take() else {
      return false;
    };
    let started: Instant = Instant::now();
    let mut encoder: FrameEncoder = starting.begin_encoder();
    let mut windows: Vec<WindowFrame> = self.ready_ui_overlay_windows(&mut starting, &mut encoder);

    for window in &mut windows {
      if let Some(surface) = starting.surfaces.swapchains.get(&window.key) {
        window.acquire(surface);
      }
    }

    self.record_ui_overlays(&starting, &windows, &mut encoder);

    let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

    starting.context.queue.submit([commands]);
    starting.belt = Some(belt);

    let is_presented: bool = windows.iter().any(|window| window.image.is_some());
    let waited: Duration = windows.iter().map(|window| window.acquire).sum();
    let cpu: Duration = started.elapsed().saturating_sub(waited);

    self.present_windows(&starting.context.queue, windows, FramePhases::default(), cpu, None, &[]);
    self.report_starting(&mut starting);
    self.starting = Some(starting);

    is_presented
  }

  /// Readies each window with a sent UI overlay: swapchain created and sized, and UI overlays synced, with texture
  /// changes written before drawing.
  fn ready_ui_overlay_windows(&mut self, starting: &mut StartingGpu, encoder: &mut FrameEncoder) -> Vec<WindowFrame> {
    let mut windows: Vec<WindowFrame> = Vec::new();
    let keys: Vec<u64> = self.hosts.keys().copied().collect();

    for key in keys {
      let has_ui_overlay: bool = self
        .viewports
        .values()
        .any(|viewport| viewport.get_window() == key && viewport.get_ui_overlay().is_sent());

      if !has_ui_overlay || !self.open_window(&mut starting.surfaces.swapchains, &starting.context, key) {
        continue;
      }

      let Some(window) = starting.surfaces.swapchains.get_mut(&key) else {
        continue;
      };
      let Some((width, height)) = window.ready(&starting.context, &self.settings.frame_rate) else {
        continue;
      };
      let target: DisplayTarget = window.get_target();
      let is_copyable: bool = window.is_copyable();

      self.prepare_ui_overlays(
        &mut starting.surfaces.ui_overlay,
        FrameUpload {
          device: &starting.context.device,
          queue: &starting.context.queue,
          encoder: &mut *encoder,
        },
        &starting.pipelines,
        key,
        target.format,
      );

      windows.push(WindowFrame {
        key,
        target,
        is_shown: true,
        width,
        height,
        is_copyable,
        // Its viewports, whose UI overlays it draws, are counted as drawn in it; none shows a picture yet.
        drawn: self
          .viewports
          .values()
          .filter(|viewport| viewport.get_window() == key)
          .map(|viewport| WindowViewport {
            id: viewport.get_id(),
            rect: viewport.get_layout().map(|layout| layout.rect).unwrap_or_default(),
            shown: RenderRect::default(),
          })
          .collect(),
        clear: self.get_window_backdrop(key).get_clear(),
        is_backdrop_painted: false,
        image: None,
        acquire: Duration::ZERO,
      });
    }

    windows
  }

  /// Records each acquired window: cleared, with its viewports' UI overlays drawn over it.
  fn record_ui_overlays(&self, starting: &StartingGpu, windows: &[WindowFrame], encoder: &mut FrameEncoder) {
    for window in windows {
      let Some(image) = &window.image else {
        continue;
      };
      let view: wgpu::TextureView = image.texture.create_view(&Default::default());
      let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("window ui_overlays"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
          view: &view,
          depth_slice: None,
          resolve_target: None,
          ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(window.clear),
            store: wgpu::StoreOp::Store,
          },
        })],
        ..Default::default()
      });
      let ui_overlays = self
        .viewports
        .values()
        .filter(|viewport| viewport.get_window() == window.key)
        .map(RenderViewport::get_ui_overlay)
        .filter(|ui_overlay| ui_overlay.is_drawn());

      for ui_overlay in ui_overlays {
        starting
          .surfaces
          .ui_overlay
          .draw(&mut pass, window.target.format, window.width, window.height, ui_overlay);
      }
    }
  }

  /// Reports each due viewport: its frames and the device so far. DLSS is reported as absent until its start ends,
  /// which frames do not wait for.
  fn report_starting(&mut self, starting: &mut StartingGpu) {
    let now: Instant = Instant::now();
    let dlss: Option<&Dlss> = if starting.context.dlss.is_started() {
      starting.context.dlss.get()
    } else {
      None
    };
    let device: ViewportDevice<'_> = ViewportDevice::of(&starting.context, dlss);

    for viewport in self.viewports.values_mut() {
      viewport.report(
        now,
        device,
        None,
        &mut self.scenes,
        ReportedGraph {
          timer: &mut starting.runtime.timer,
          composition: &[],
          graph: None,
        },
      );
    }
  }
}
