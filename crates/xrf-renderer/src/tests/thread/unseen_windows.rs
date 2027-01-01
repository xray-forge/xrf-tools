#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract for a hidden window never presented into"
)]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, Weak};

use xrf_renderer_contract::{
  RenderFrameRate, RenderRect, RenderSettings, RenderViewportId, RenderViewportLayout, RenderWindowHost,
};
use xrf_renderer_features::ShaderLibrary;
use xrf_renderer_scene::fixtures::test_libraries::NoLibraries;
use xrf_renderer_scene::fixtures::test_workers::create_workers;

use crate::tests::support::test_window::{NullEventSink, OffscreenWindow};
use crate::tests::support::test_world::UndrawnWorld;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::render_thread::RenderThread;

struct CoveredWindow;

// SAFETY: it names no window, and a thread that would make a surface of it panics in `get_surface_target` instead.
unsafe impl RenderWindowHost for CoveredWindow {
  fn get_key(&self) -> u64 {
    1
  }

  fn get_surface_target(&self) -> Option<wgpu::SurfaceTargetUnsafe> {
    panic!("A covered test window has no surface to draw into");
  }

  fn get_client_size(&self) -> (u32, u32) {
    (640, 360)
  }

  fn is_hidden(&self) -> bool {
    true
  }
}

fn create_thread() -> RenderThread {
  let settings: RenderSettings = RenderSettings {
    frame_rate: RenderFrameRate {
      limit: Some(120),
      background_limit: Some(30),
      is_vsync: false,
    },
    ..RenderSettings::default()
  };
  RenderThread::new(
    channel().1,
    Weak::new(),
    settings,
    ShaderLibrary::default(),
    create_workers(),
    RenderHosts {
      libraries: Arc::new(NoLibraries),
      world: Arc::new(Mutex::new(UndrawnWorld)),
      derived_data: None,
      device: Arc::default(),
    },
  )
}

fn create_attached(host: impl RenderWindowHost) -> RenderThread {
  let mut thread: RenderThread = create_thread();

  thread.handle(RenderCommand::Attach {
    id: RenderViewportId(1),
    host: Arc::new(host),
    sink: Box::new(NullEventSink),
  });

  thread
}

fn create_laid_out(host: impl RenderWindowHost) -> RenderThread {
  let mut thread: RenderThread = create_attached(host);

  thread.handle(RenderCommand::Layout {
    id: RenderViewportId(1),
    layout: RenderViewportLayout {
      rect: RenderRect {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
      },
      scale: 1.0,
      backdrop: Default::default(),
    },
  });

  thread
}

#[test]
fn draws_a_covered_window_only_while_hidden_windows_are_drawn() {
  let mut thread: RenderThread = create_laid_out(CoveredWindow);

  assert!(!thread.is_drawing(), "a covered window is not drawn by default");

  thread.handle(RenderCommand::DrawHidden { is_drawn: true });

  assert!(thread.is_drawing(), "drawn while hidden windows are");

  thread.handle(RenderCommand::DrawHidden { is_drawn: false });

  assert!(!thread.is_drawing());
}

#[test]
fn paces_a_covered_window_drawn_by_the_background_limit() {
  let mut thread: RenderThread = create_laid_out(CoveredWindow);

  assert_eq!(thread.get_frame_rate().limit, Some(120));

  thread.handle(RenderCommand::DrawHidden { is_drawn: true });

  assert_eq!(thread.get_frame_rate().limit, Some(30), "nobody sees its frames");
}

#[test]
fn drops_the_window_a_viewport_leaves_for_another() {
  let mut thread: RenderThread = create_laid_out(CoveredWindow);

  thread.handle(RenderCommand::Attach {
    id: RenderViewportId(1),
    host: Arc::new(OffscreenWindow),
    sink: Box::new(NullEventSink),
  });

  assert_eq!(
    thread.get_frame_rate().limit,
    Some(30),
    "only the offscreen window is left, which nobody sees"
  );
}

#[test]
fn keeps_the_limit_with_no_window_while_hidden_windows_are_drawn() {
  let mut thread: RenderThread = create_thread();

  thread.handle(RenderCommand::DrawHidden { is_drawn: true });

  assert_eq!(thread.get_frame_rate().limit, Some(120), "no window is hidden");
}

#[test]
fn draws_an_offscreen_window_by_the_background_limit_without_being_asked_to_draw_hidden_ones() {
  let thread: RenderThread = create_laid_out(OffscreenWindow);

  assert!(thread.is_drawing());
  assert_eq!(thread.get_frame_rate().limit, Some(30), "nobody sees its frames");
}

#[test]
fn draws_nothing_of_a_viewport_laid_out_nowhere() {
  assert!(!create_attached(OffscreenWindow).is_drawing());
}
