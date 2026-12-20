#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract for a hidden test window"
)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_error::XrfError;
use xrf_renderer_contract::{
  RenderEventSink, RenderRetainId, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderSettings,
  RenderViewFrame, RenderViewInput, RenderViewportEvent, RenderViewportId, RenderWindowHost, RenderWorld,
};

use crate::frame::timing::pacing::undrawn_pacer::UndrawnPacer;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_libraries::NoLibraries;
use crate::tests::support::test_workers::create_workers;
use crate::tests::support::test_world::UndrawnWorld;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::queue::render_queue::RenderQueue;
use crate::thread::queue::render_wait::RenderWait;
use crate::thread::render_thread::RenderThread;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// Holds the thread at its first look at the window until the test has sent everything it asks, so the commands are
/// taken one after another, with no turn in between that would start a GPU for the attached viewport.
#[derive(Default)]
struct Gate {
  is_open: Mutex<bool>,
  opened: Condvar,
}

impl Gate {
  fn open(&self) {
    *self.is_open.lock().unwrap_or_else(PoisonError::into_inner) = true;
    self.opened.notify_all();
  }

  fn pass(&self) {
    let is_open = self.is_open.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = self
      .opened
      .wait_timeout_while(is_open, WAIT, |is_open| !*is_open)
      .unwrap_or_else(PoisonError::into_inner);
  }
}

/// A hidden window, which the thread never draws into: one asked for its surface fails the test rather than hand the
/// GPU a window that is not there.
struct HiddenWindow(Arc<Gate>);

// SAFETY: it names no window, and a thread that would present through it panics in `get_surface_target` instead.
unsafe impl RenderWindowHost for HiddenWindow {
  fn get_key(&self) -> u64 {
    1
  }

  fn get_surface_target(&self) -> Option<wgpu::SurfaceTargetUnsafe> {
    panic!("A hidden test window has no surface to draw into");
  }

  fn get_client_size(&self) -> (u32, u32) {
    (0, 0)
  }

  fn is_hidden(&self) -> bool {
    self.0.pass();

    true
  }
}

/// A viewport's events, noting when the thread let the viewport go.
struct DroppedSink(Arc<AtomicBool>);

impl RenderEventSink for DroppedSink {
  fn send(&self, _: RenderViewportEvent) -> bool {
    true
  }
}

impl Drop for DroppedSink {
  fn drop(&mut self) {
    self.0.store(true, Ordering::Release);
  }
}

/// A world whose every frame takes as long as the interval undrawn frames are due at, telling each it begins.
struct SlowWorld(Sender<()>);

impl RenderWorld for SlowWorld {
  fn get_asked_scene(&self, _: RenderViewportId) -> Option<RenderSceneId> {
    None
  }

  fn advance_view(&mut self, _: RenderViewportId, _: RenderViewInput<'_>) -> RenderViewFrame {
    let _ = self.0.send(());

    std::thread::sleep(UndrawnPacer::UNLIMITED);

    RenderViewFrame::default()
  }

  fn advance_scenes(
    &mut self,
    _: Instant,
    _: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame> {
    HashMap::new()
  }

  fn restart_scenes(&mut self) {}
}

fn create_queue() -> RenderQueue {
  RenderQueue::new(
    create_workers(),
    Arc::new(NoLibraries),
    Arc::new(Mutex::new(UndrawnWorld)),
  )
}

/// Attaches a hidden viewport behind `gate`, answering the flag its sink raises once the thread lets it go.
fn attach(queue: &RenderQueue, id: RenderViewportId, gate: &Arc<Gate>) -> Arc<AtomicBool> {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

  queue.send(RenderCommand::Attach {
    id,
    host: Arc::new(HiddenWindow(Arc::clone(gate))),
    sink: Box::new(DroppedSink(Arc::clone(&dropped))),
  });

  dropped
}

#[test]
fn answers_at_once_while_no_thread_runs() {
  let queue: RenderQueue = create_queue();

  assert_eq!(queue.wait_handled(WAIT), RenderWait::NotRunning);
  assert_eq!(queue.stop(WAIT), RenderWait::NotRunning);
}

#[test]
fn answers_handled_only_once_a_detach_sent_before_is_handled() {
  let queue: RenderQueue = create_queue();
  let gate: Arc<Gate> = Arc::default();
  let id: RenderViewportId = RenderViewportId(1);
  let dropped: Arc<AtomicBool> = attach(&queue, id, &gate);
  let (reply, answer): (Sender<()>, Receiver<()>) = channel();

  queue.send(RenderCommand::Detach { id });
  queue.send(RenderCommand::Handled { reply });
  gate.open();

  assert!(answer.recv_timeout(WAIT).is_ok());
  assert!(dropped.load(Ordering::Acquire));
  // The thread still runs, with nothing attached.
  assert_eq!(queue.wait_handled(WAIT), RenderWait::Answered);
  assert_eq!(queue.stop(WAIT), RenderWait::Answered);
}

#[test]
fn stops_letting_every_viewport_go_and_leaves_no_thread_running() {
  let queue: RenderQueue = create_queue();
  let gate: Arc<Gate> = Arc::default();
  let dropped: Arc<AtomicBool> = attach(&queue, RenderViewportId(1), &gate);
  let (reply, answer): (Sender<()>, Receiver<()>) = channel();

  queue.send(RenderCommand::Stop { reply });
  gate.open();

  assert!(answer.recv_timeout(WAIT).is_ok());
  assert!(dropped.load(Ordering::Acquire));
  assert_eq!(queue.wait_handled(WAIT), RenderWait::NotRunning);
}

#[test]
fn starts_a_thread_for_a_retain_as_for_an_attach() {
  let queue: RenderQueue = create_queue();

  queue.send(RenderCommand::Release { id: RenderRetainId(1) });
  assert_eq!(queue.wait_handled(WAIT), RenderWait::NotRunning);

  // Stopped before its first turn, so no GPU starts: a device made and dropped beside other tests' devices can crash
  // NVIDIA's driver.
  queue.send(RenderCommand::Retain { id: RenderRetainId(1) });
  assert_eq!(
    queue.stop(WAIT),
    RenderWait::Answered,
    "the retain started a thread to answer the stop"
  );
  assert_eq!(queue.wait_handled(WAIT), RenderWait::NotRunning);
}

// The gate holds the thread, its viewport attached, until the queue is gone, so it goes on to no frame of its own.
#[test]
fn stops_letting_every_viewport_go_once_its_last_queue_goes() {
  let queue: RenderQueue = create_queue();
  let gate: Arc<Gate> = Arc::default();
  let dropped: Arc<AtomicBool> = attach(&queue, RenderViewportId(1), &gate);

  drop(queue);
  gate.open();

  let started: Instant = Instant::now();

  while !dropped.load(Ordering::Acquire) && started.elapsed() < WAIT {
    std::thread::sleep(Duration::from_millis(10));
  }

  assert!(dropped.load(Ordering::Acquire), "the thread let its viewport go");
}

#[test]
fn hears_commands_while_its_undrawn_frames_outlast_their_interval() {
  let (sender, receiver): (Sender<RenderCommand>, Receiver<RenderCommand>) = channel();
  let (began, frames): (Sender<()>, Receiver<()>) = channel();
  let (reply, answer): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Gate> = Arc::default();

  gate.open();

  let thread = std::thread::spawn(move || {
    let mut thread: RenderThread = RenderThread::new(
      receiver,
      Weak::new(),
      RenderSettings::default(),
      ShaderLibrary::default(),
      create_workers(),
      RenderHosts {
        libraries: Arc::new(NoLibraries),
        world: Arc::new(Mutex::new(SlowWorld(began))),
        derived_data: None,
        device: Arc::default(),
      },
    );

    // Failed until its next try is a minute away, so no GPU starts beside other tests' devices.
    for _ in 0..6 {
      thread.fail_start(&XrfError::internal("no adapter"));
    }

    thread.run();
  });
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

  sender
    .send(RenderCommand::Attach {
      id: RenderViewportId(1),
      host: Arc::new(HiddenWindow(gate)),
      sink: Box::new(DroppedSink(Arc::clone(&dropped))),
    })
    .expect("the thread listening");

  assert!(frames.recv_timeout(WAIT).is_ok(), "an undrawn frame began");

  sender
    .send(RenderCommand::Handled { reply })
    .expect("the thread listening");

  assert!(answer.recv_timeout(WAIT).is_ok(), "a command is heard between frames");

  drop(sender);

  assert!(thread.join().is_ok());
  assert!(dropped.load(Ordering::Acquire), "its last sender gone, it stops");
}
