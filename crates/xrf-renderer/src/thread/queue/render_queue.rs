use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread::JoinHandle;
use std::time::Duration;

use xrf_cache::DerivedDataCache;
use xrf_collections::BTreeMap;
use xrf_renderer_contract::{
  LibraryLocator, RenderDeviceReport, RenderDeviceSink, RenderLibraries, RenderSettings, RenderWorld,
};
use xrf_streaming::LoadWorkers;

use crate::context::library_versions::describe_libraries;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_device_state::RenderDeviceState;
use crate::thread::queue::render_hosts::RenderHosts;
use crate::thread::queue::render_link::RenderLink;
use crate::thread::queue::render_wait::RenderWait;
use crate::thread::render_thread::RenderThread;

/// Handle to the render thread, cheap to create; clones reach the same thread.
///
/// The thread starts on the first attach or retain and stops a few seconds after the last detach and release.
#[derive(Clone)]
pub struct RenderQueue {
  link: Arc<Mutex<RenderLink>>,
  /// Pool the render threads read and decode on.
  workers: LoadWorkers,
  /// Locator of the native libraries the application ships.
  libraries: Arc<dyn LibraryLocator>,
  /// World to draw, advanced on the render thread before each frame.
  world: Arc<Mutex<dyn RenderWorld>>,
  /// Cache that keeps the driver's compiled pipelines between runs, if any.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// Device in use, kept across render threads.
  device: Arc<RenderDeviceState>,
}

impl RenderQueue {
  pub fn new(workers: LoadWorkers, libraries: Arc<dyn LibraryLocator>, world: Arc<Mutex<dyn RenderWorld>>) -> Self {
    Self {
      link: Arc::default(),
      workers,
      libraries,
      world,
      derived_data: None,
      device: Arc::default(),
    }
  }

  /// Creates a queue whose commands go to the returned receiver instead of a render thread, for tests without a GPU.
  ///
  /// A wait or a stop returns only once the receiver is dropped, as `NotRunning`.
  #[cfg(any(test, feature = "testing"))]
  pub fn new_recording(
    workers: LoadWorkers,
    libraries: Arc<dyn LibraryLocator>,
    world: Arc<Mutex<dyn RenderWorld>>,
  ) -> (Self, Receiver<RenderCommand>) {
    let queue: Self = Self::new(workers, libraries, world);
    let (sender, receiver): (Sender<RenderCommand>, Receiver<RenderCommand>) = channel();

    queue.lock().sender = Some(sender);

    (queue, receiver)
  }

  /// Sets the cache that keeps derived data between runs: the driver's compiled pipelines and the integrated terrain
  /// heights.
  pub fn with_derived_data_cache(mut self, derived_data: Arc<dyn DerivedDataCache>) -> Self {
    self.derived_data = Some(derived_data);
    self
  }

  /// Sets the sink that is told each time the device in use changes.
  ///
  /// Call it before sending the first command, since a running thread keeps the sink it started with.
  pub fn with_device_sink(mut self, sink: Arc<dyn RenderDeviceSink>) -> Self {
    self.device = Arc::new(RenderDeviceState::new(Some(sink)));
    self
  }

  /// Returns the versions of the graphics libraries in use, looking for the DLSS runtime where the application ships
  /// it.
  pub fn describe_libraries(&self) -> RenderLibraries {
    describe_libraries(self.libraries.as_ref())
  }

  /// Returns the GPU in use and its capabilities, or `None` while no GPU is started.
  pub fn describe_device(&self) -> Option<RenderDeviceReport> {
    self.device.get()
  }

  /// Sends a command to the running thread, starting one for an attach or a retain; other commands are dropped while no
  /// thread runs.
  ///
  /// Settings, the background state, the drawing of hidden windows and shader overrides are kept for threads started
  /// later. Settings and view options are clamped to their schema's bounds.
  pub fn send(&self, command: RenderCommand) {
    self.dispatch(command);
  }

  /// Waits up to `wait` until the thread has handled every command sent before; returns at once when none runs.
  pub fn wait_handled(&self, wait: Duration) -> RenderWait {
    let (reply, answer): (Sender<()>, Receiver<()>) = channel();

    if !self.dispatch(RenderCommand::Handled { reply }) {
      return RenderWait::NotRunning;
    }

    Self::await_reply(&answer, wait)
  }

  /// Detaches all viewports and stops the thread, waiting up to `wait` for its GPU to be released; returns at once when
  /// none runs.
  pub fn stop(&self, wait: Duration) -> RenderWait {
    let (reply, answer): (Sender<()>, Receiver<()>) = channel();

    if !self.dispatch(RenderCommand::Stop { reply }) {
      return RenderWait::NotRunning;
    }

    Self::await_reply(&answer, wait)
  }

  /// Sends a command as `send` does and returns whether a thread took it.
  fn dispatch(&self, mut command: RenderCommand) -> bool {
    match &mut command {
      RenderCommand::Settings { settings } => settings.hold_to_bounds(),
      RenderCommand::Options { options, .. } => options.hold_to_bounds(),
      RenderCommand::CaptureObject { capture, .. } => capture.hold_to_bounds(),
      _ => {}
    }

    let mut link: MutexGuard<'_, RenderLink> = self.lock();
    let is_starting: bool = matches!(command, RenderCommand::Attach { .. } | RenderCommand::Retain { .. });

    match &command {
      RenderCommand::Settings { settings } => link.settings = *settings,
      RenderCommand::Background { is_background } => link.is_background = *is_background,
      RenderCommand::DrawHidden { is_drawn } => link.is_drawn_hidden = *is_drawn,
      RenderCommand::ShaderOverrides { modules } => link.shader_overrides.clone_from(modules),
      _ => {}
    }

    let command: RenderCommand = match &link.sender {
      Some(sender) => match sender.send(command) {
        Ok(()) => return true,
        // The thread died, and its viewports with it.
        Err(error) => error.0,
      },
      None => command,
    };

    link.sender = None;

    if !is_starting {
      return false;
    }

    // A failed start leaves the viewport undrawn or the retain untaken; the next attach or retain tries again.
    let Some(sender) = self.spawn(&mut link) else {
      return false;
    };

    if sender.send(command).is_err() {
      log::error!("The render thread stopped before its first viewport or retain arrived");

      return false;
    }

    true
  }

  /// Waits for an answer from a thread that took the question.
  fn await_reply(answer: &Receiver<()>, wait: Duration) -> RenderWait {
    match answer.recv_timeout(wait) {
      Ok(()) => RenderWait::Answered,
      Err(RecvTimeoutError::Timeout) => RenderWait::TimedOut,
      Err(RecvTimeoutError::Disconnected) => RenderWait::Unanswered,
    }
  }

  fn spawn(&self, link: &mut RenderLink) -> Option<Sender<RenderCommand>> {
    let (sender, receiver) = channel();
    let shared: Weak<Mutex<RenderLink>> = Arc::downgrade(&self.link);
    let settings: RenderSettings = link.settings;
    let shader_overrides: BTreeMap<String, String> = link.shader_overrides.clone();
    let workers: LoadWorkers = self.workers.clone();
    let libraries: Arc<dyn LibraryLocator> = Arc::clone(&self.libraries);
    let world: Arc<Mutex<dyn RenderWorld>> = Arc::clone(&self.world);
    let derived_data: Option<Arc<dyn DerivedDataCache>> = self.derived_data.clone();
    let device: Arc<RenderDeviceState> = Arc::clone(&self.device);
    let previous: Option<JoinHandle<()>> = link.thread.take();
    let started: std::io::Result<JoinHandle<()>> =
      std::thread::Builder::new().name("xrf-render".into()).spawn(move || {
        // The previous thread may still be releasing its GPU, and a new device and swapchain can only start after that.
        // Commands sent meanwhile wait in this thread's channel, so no sender blocks.
        if let Some(previous) = previous {
          let _ = previous.join();
        }

        RenderThread::new(
          receiver,
          shared,
          settings,
          ShaderLibrary::default().with_overrides(shader_overrides),
          workers,
          RenderHosts {
            libraries,
            world,
            derived_data,
            device,
          },
        )
        .run();
      });

    match started {
      Ok(thread) => link.thread = Some(thread),
      Err(error) => {
        log::error!("The render thread could not be started: {error}");

        return None;
      }
    }

    // Sent first, so the first frame is already paced correctly; the channel keeps the order.
    if link.is_background {
      let _ = sender.send(RenderCommand::Background { is_background: true });
    }

    if link.is_drawn_hidden {
      let _ = sender.send(RenderCommand::DrawHidden { is_drawn: true });
    }

    link.sender = Some(sender.clone());

    Some(sender)
  }

  fn lock(&self) -> MutexGuard<'_, RenderLink> {
    self.link.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
  }
}
