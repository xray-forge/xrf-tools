use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread::JoinHandle;
use std::time::Duration;

use xrf_cache::DerivedDataCache;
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

/// Handle to the render thread; cheap to make, and touching no GPU until a viewport is attached or a retain taken.
///
/// The thread starts on the first attach or retain and stops a few seconds after the last detach and release. A clone
/// reaches the same thread.
#[derive(Clone)]
pub struct RenderQueue {
  link: Arc<Mutex<RenderLink>>,
  /// The pool every thread it starts reads and decodes on.
  workers: LoadWorkers,
  /// Where the application ships the native libraries the renderer loads.
  libraries: Arc<dyn LibraryLocator>,
  /// The world it draws, run on its thread before each frame.
  world: Arc<Mutex<dyn RenderWorld>>,
  /// Where the driver's compiled pipelines are kept between runs, none where nothing keeps them.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// The device every thread it starts draws on, kept across them.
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

  /// A queue whose commands land in the answered receiver instead of on a render thread, which it never starts, so a
  /// test counts what its callers send with no GPU. A wait or a stop is answered only once the receiver is dropped,
  /// as `NotRunning`.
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

  /// The same, keeping what the renderer derives in `derived_data` between runs: the driver's compiled pipelines and
  /// the terrain heights it integrates.
  pub fn with_derived_data_cache(mut self, derived_data: Arc<dyn DerivedDataCache>) -> Self {
    self.derived_data = Some(derived_data);
    self
  }

  /// The same, telling `sink` the device drawn on each time it changes. Made before the first command is sent, since a
  /// thread already started tells the sink it was made with.
  pub fn with_device_sink(mut self, sink: Arc<dyn RenderDeviceSink>) -> Self {
    self.device = Arc::new(RenderDeviceState::new(Some(sink)));
    self
  }

  /// The graphics libraries the renderer ships, the DLSS runtime looked for where the application ships it.
  pub fn describe_libraries(&self) -> RenderLibraries {
    describe_libraries(self.libraries.as_ref())
  }

  /// The GPU drawn on now and what it can do; none while no GPU is started.
  pub fn describe_device(&self) -> Option<RenderDeviceReport> {
    self.device.get()
  }

  /// Sends a command to the running thread, starting one for an attach or a retain; other commands are dropped while no
  /// thread runs. Settings, whether the application is in the background and shader overrides are kept for threads
  /// started later. Settings and a view's options are held to the bounds their schema describes on the way, whoever
  /// sent them.
  pub fn send(&self, command: RenderCommand) {
    self.dispatch(command);
  }

  /// Waits up to `wait` until the running thread has handled every command sent before; at once where none runs.
  pub fn wait_handled(&self, wait: Duration) -> RenderWait {
    let (reply, answer): (Sender<()>, Receiver<()>) = channel();

    if !self.dispatch(RenderCommand::Handled { reply }) {
      return RenderWait::NotRunning;
    }

    Self::await_reply(&answer, wait)
  }

  /// Detaches every viewport and stops the running thread at once, waiting up to `wait` until it let everything it
  /// made on the GPU go; at once where none runs.
  pub fn stop(&self, wait: Duration) -> RenderWait {
    let (reply, answer): (Sender<()>, Receiver<()>) = channel();

    if !self.dispatch(RenderCommand::Stop { reply }) {
      return RenderWait::NotRunning;
    }

    Self::await_reply(&answer, wait)
  }

  /// `send`, answering whether a thread took the command.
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
        // The thread died: its viewports with it.
        Err(error) => error.0,
      },
      None => command,
    };

    link.sender = None;

    if !is_starting {
      return false;
    }

    // A failed start leaves the viewport undrawn or the retain untaken; the next attach or retain retries.
    let Some(sender) = self.spawn(&mut link) else {
      return false;
    };

    if sender.send(command).is_err() {
      log::error!("The render thread stopped before its first viewport or retain arrived");

      return false;
    }

    true
  }

  /// How a wait for a thread that took the question ended.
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
        // The thread before stopped taking commands, but may still be letting its GPU go: a device and a window's
        // swapchain are started only once it has. Commands sent meanwhile wait in this thread's channel, so no sender
        // waits for it.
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

    // Told before anything else, so its first frame is paced as the application stands; the channel keeps the order.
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
