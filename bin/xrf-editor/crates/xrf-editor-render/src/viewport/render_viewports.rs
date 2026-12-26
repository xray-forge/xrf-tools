use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tauri::ipc::Channel;
use xrf_collections::HashSet;
use xrf_editor_core::TauriResult;
use xrf_renderer::RenderWait;
use xrf_renderer_contract::{RenderRetainId, RenderViewportId, RenderWindowHost};

use crate::renderer::Renderer;
use crate::viewport::channel_event_sink::ChannelEventSink;
use crate::viewport::viewport_windows::ViewportWindows;
use crate::viewport::{ViewportEvent, ViewportShows};
use crate::world::WorldState;

/// Native viewports of the application's windows and the renderer retains of their pages.
///
/// A viewport is attached to the renderer and the world together. Viewports and retains end when the page releases them
/// or reloads, the window closes, or the application exits.
pub struct RenderViewports {
  renderer: Renderer,
  world: WorldState,
  shows: ViewportShows,
  /// Window of each viewport and retain, so both end with their page.
  windows: Mutex<ViewportWindows>,
  /// Labels of the windows held open until the render thread releases their viewports, shared with the waiting threads.
  closing: Arc<Mutex<HashSet<String>>>,
}

impl RenderViewports {
  /// Time a closing window waits for the render thread before a warning is logged; a release usually takes one frame.
  const CLOSE_WARNING: Duration = Duration::from_secs(1);

  /// Longest wait for the render thread to release its GPU at exit.
  const STOP_WAIT: Duration = Duration::from_secs(5);

  /// Creates the viewports drawn by `renderer`, showing the sources `shows` passes to `world`.
  pub fn new(renderer: Renderer, world: WorldState, shows: ViewportShows) -> Self {
    Self {
      renderer,
      world,
      shows,
      windows: Mutex::default(),
      closing: Arc::default(),
    }
  }

  /// Starts drawing a viewport into the window labelled `window`.
  ///
  /// Renderer and world events of the viewport go to its page through `events`.
  ///
  /// # Errors
  ///
  /// Returns an error once the viewport numbers run out.
  pub fn attach(
    &self,
    window: &str,
    host: Arc<dyn RenderWindowHost>,
    events: Channel<ViewportEvent>,
  ) -> TauriResult<RenderViewportId> {
    let Some(viewport) = self
      .renderer
      .attach_viewport(host, Box::new(ChannelEventSink::new(events.clone())))
    else {
      let error: String = format!("No native viewport number is left to attach one to window '{window}'");

      log::error!("{error}");

      return Err(error);
    };

    self
      .world
      .lock()
      .attach(viewport, Box::new(ChannelEventSink::new(events)));

    self.lock_windows().insert(viewport, window);

    log::info!("Attached native viewport {viewport} to window '{window}'");

    Ok(viewport)
  }

  /// Stops drawing a viewport.
  pub fn detach(&self, viewport: RenderViewportId) {
    let window: Option<String> = self.lock_windows().remove(viewport);

    match window {
      Some(window) => log::info!("Detached native viewport {viewport} from window '{window}'"),
      None => log::info!("Detached native viewport {viewport}, which no window held"),
    }

    self.release(viewport);
  }

  /// Keeps the renderer's GPU running for a window's page until the page releases the retain, reloads or closes.
  ///
  /// # Errors
  ///
  /// Returns an error once the retain numbers run out.
  pub fn retain(&self, window: &str) -> TauriResult<RenderRetainId> {
    // The retain is taken and recorded under one lock, so a page that goes away in between still releases it.
    let mut windows: MutexGuard<'_, ViewportWindows> = self.lock_windows();
    let Some(retain) = self.renderer.retain() else {
      let error: String = format!("No renderer retain number is left to retain it for window '{window}'");

      log::error!("{error}");

      return Err(error);
    };

    windows.insert_retain(retain, window);

    log::info!("Retained the renderer for window '{window}' as retain {retain}");

    Ok(retain)
  }

  /// Releases `retain` if the window labelled `window` took it; otherwise logs a warning and keeps it.
  pub fn release_retain(&self, window: &str, retain: RenderRetainId) {
    let mut windows: MutexGuard<'_, ViewportWindows> = self.lock_windows();

    if !windows.is_retained_by(retain, window) {
      log::warn!("Window '{window}' asked to release renderer retain {retain}, which it does not retain");

      return;
    }

    windows.remove_retain(retain);
    drop(windows);

    log::info!("Released renderer retain {retain} of window '{window}'");

    self.renderer.release_retain(retain);
  }

  /// Detaches every viewport and releases every retain of a window whose page reloads or goes away.
  ///
  /// Returns whether the window had any viewport.
  pub fn detach_window(&self, window: &str) -> bool {
    let (viewports, retains) = {
      let mut windows: MutexGuard<'_, ViewportWindows> = self.lock_windows();

      (windows.take_window(window), windows.take_window_retains(window))
    };

    for viewport in &viewports {
      log::info!("Detached native viewport {viewport} from window '{window}', whose page went");

      self.release(*viewport);
    }

    for retain in retains {
      log::info!("Released renderer retain {retain} of window '{window}', whose page went");

      self.renderer.release_retain(retain);
    }

    !viewports.is_empty()
  }

  /// Detaches every viewport of a closing window and returns whether the close must be held.
  ///
  /// A window that had viewports is held until the render thread releases its swapchain, so nothing is presented into a
  /// destroyed window. A separate thread waits for that and then calls `destroy`, so the event loop is not blocked. The
  /// hold ends before `destroy` runs, so a window that failed to close can be closed again.
  pub fn close_window(&self, window: &str, destroy: impl FnOnce() + Send + 'static) -> bool {
    {
      let mut closing: MutexGuard<'_, HashSet<String>> = self.lock_closing();

      if closing.contains(window) {
        return true;
      }

      if !self.detach_window(window) {
        return false;
      }

      closing.insert(window.to_owned());
    }

    let renderer: Renderer = self.renderer.clone();
    let closing: Arc<Mutex<HashSet<String>>> = Arc::clone(&self.closing);
    let label: String = window.to_owned();
    let held = std::thread::Builder::new()
      .name("xrf-window-close".into())
      .spawn(move || {
        Self::await_release(&renderer, &label, Duration::MAX);
        closing.lock().unwrap_or_else(PoisonError::into_inner).remove(&label);
        destroy();
      });

    match held {
      Ok(_) => true,
      Err(error) => {
        log::error!("Window '{window}' cannot wait for the renderer off the event loop, so waits on it: {error}");
        self.lock_closing().remove(window);
        // The wait is bounded because it blocks the event loop; after it the window closes even if the renderer did not
        // answer.
        Self::await_release(&self.renderer, window, Self::CLOSE_WARNING);

        false
      }
    }
  }

  /// Returns whether a window is held open until the render thread releases it.
  pub fn is_closing(&self, window: &str) -> bool {
    self.lock_closing().contains(window)
  }

  /// Forgets a destroyed window.
  ///
  /// A window destroyed while viewports still draw into it breaks the window host's contract; its viewports are
  /// detached and an error is logged.
  pub fn forget_window(&self, window: &str) {
    self.lock_closing().remove(window);

    if self.detach_window(window) {
      log::error!("Window '{window}' was destroyed while native viewports drew into it, before the renderer let it go");
    }
  }

  /// Detaches every viewport, drops every retain and stops the renderer, so the GPU is released before the process
  /// ends.
  pub fn shut_down(&self) {
    // Stopping the renderer releases the retains on the render thread, so they are only forgotten here.
    let (viewports, _) = self.lock_windows().take_all();

    for viewport in viewports {
      self.release(viewport);
    }

    match self.renderer.stop(Self::STOP_WAIT) {
      RenderWait::Answered | RenderWait::NotRunning => {}
      RenderWait::Unanswered => log::warn!("The renderer did not answer its stop at the exit, attached again or ended"),
      RenderWait::TimedOut => log::warn!(
        "The renderer did not stop within {} ms of the exit",
        Self::STOP_WAIT.as_millis()
      ),
    }
  }

  /// Waits for the render thread to handle every detach sent before: `CLOSE_WARNING`, then a warning and `limit` more.
  fn await_release(renderer: &Renderer, window: &str, limit: Duration) {
    let mut wait: RenderWait = renderer.wait_handled(Self::CLOSE_WARNING);

    if wait == RenderWait::TimedOut {
      log::warn!(
        "Window '{window}' is held open until the renderer lets go of it, which takes over {} ms",
        Self::CLOSE_WARNING.as_millis()
      );
      wait = renderer.wait_handled(limit);
    }

    match wait {
      RenderWait::Unanswered => log::error!("The renderer ended before it let go of window '{window}'"),
      RenderWait::TimedOut => log::error!("Window '{window}' goes before the renderer let go of it"),
      RenderWait::Answered | RenderWait::NotRunning => {}
    }
  }

  fn release(&self, viewport: RenderViewportId) {
    self.renderer.detach_viewport(viewport);
    self.world.lock().detach(viewport);
    self.shows.forget(viewport);
  }

  fn lock_windows(&self) -> MutexGuard<'_, ViewportWindows> {
    self.windows.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_closing(&self) -> MutexGuard<'_, HashSet<String>> {
    self.closing.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
