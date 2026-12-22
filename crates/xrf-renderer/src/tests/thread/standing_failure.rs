#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract for a window never drawn into"
)]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, Weak};

use xrf_error::XrfError;
use xrf_renderer_contract::{RenderEventSink, RenderSettings, RenderViewportEvent, RenderViewportId, RenderWindowHost};

use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_libraries::NoLibraries;
use crate::tests::support::test_workers::create_workers;
use crate::tests::support::test_world::UndrawnWorld;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::render_thread::RenderThread;
use crate::viewport::viewport_page::ViewportPage;

struct UndrawnWindow;

// SAFETY: it names no window, and a thread that would present through it panics in `get_surface_target` instead.
unsafe impl RenderWindowHost for UndrawnWindow {
  fn get_key(&self) -> u64 {
    1
  }

  fn get_surface_target(&self) -> Option<wgpu::SurfaceTargetUnsafe> {
    panic!("A test window has no surface to draw into");
  }

  fn get_client_size(&self) -> (u32, u32) {
    (0, 0)
  }

  fn is_hidden(&self) -> bool {
    true
  }
}

/// A viewport's page, hearing what it is told.
struct Page(Sender<RenderViewportEvent>);

impl RenderEventSink for Page {
  fn send(&self, event: RenderViewportEvent) -> bool {
    self.0.send(event).is_ok()
  }
}

fn create_thread() -> RenderThread {
  RenderThread::new(
    channel().1,
    Weak::new(),
    RenderSettings::default(),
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

fn attach(thread: &mut RenderThread, id: u32) -> Receiver<RenderViewportEvent> {
  let (sender, events) = channel();

  thread.handle(RenderCommand::Attach {
    id: RenderViewportId(id),
    host: Arc::new(UndrawnWindow),
    sink: Box::new(Page(sender)),
  });

  events
}

#[test]
fn tells_a_viewport_attached_between_tries_why_the_gpu_did_not_start() {
  let error: XrfError = XrfError::internal("no adapter");
  let failure: RenderViewportEvent = RenderViewportEvent::Failure {
    message: error.to_string(),
  };
  let mut thread: RenderThread = create_thread();
  let first: Receiver<RenderViewportEvent> = attach(&mut thread, 1);

  assert_eq!(first.try_iter().count(), 0, "nothing failed yet");

  thread.fail_start(&error);

  let second: Receiver<RenderViewportEvent> = attach(&mut thread, 2);

  for events in [&first, &second] {
    assert_eq!(events.try_recv().as_ref(), Ok(&failure));
    assert!(events.try_recv().is_err(), "it is told once");
  }

  // The next try fails alike, which both were told.
  thread.fail_start(&error);

  assert_eq!(first.try_iter().chain(second.try_iter()).count(), 0);

  // A window opening while the GPU starts again draws nothing yet.
  thread.tell_recovery();

  assert_eq!(first.try_iter().chain(second.try_iter()).count(), 0);
}

#[test]
fn tells_a_page_a_failure_and_its_recovery_once_each() {
  let (sender, events) = channel();
  let mut page: ViewportPage = ViewportPage::new(Box::new(Page(sender)));
  let failure: RenderViewportEvent = RenderViewportEvent::Failure {
    message: String::from("no adapter"),
  };

  page.recover();
  assert_eq!(events.try_iter().count(), 0, "it was told of no failure");

  for _ in 0..2 {
    page.tell_failure("no adapter");
    page.tell_failure("no adapter");
    page.recover();
    page.recover();

    assert_eq!(
      events.try_iter().collect::<Vec<_>>(),
      [failure.clone(), RenderViewportEvent::Recovery]
    );
  }
}
