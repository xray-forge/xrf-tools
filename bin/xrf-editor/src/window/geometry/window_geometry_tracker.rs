use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::utils::config::WindowConfig;
use tauri::webview::WebviewWindow;
use tauri::{AppHandle, Runtime, WindowEvent};
use xrf_editor_core::preferences::{PreferenceKey, Preferences};

use crate::window::geometry::monitor_work_area::MonitorWorkArea;
use crate::window::geometry::window_geometry::WindowGeometry;
use crate::window::geometry::window_geometry_state::WindowGeometryState;

/// Tracks the main window's geometry, so the next run can open it in the same place.
pub(crate) struct WindowGeometryTracker {
  preferences: Preferences,
  state: Mutex<WindowGeometryState>,
}

impl WindowGeometryTracker {
  /// Preference holding the last geometry.
  const PREFERENCE_KEY: PreferenceKey = PreferenceKey::new("window.geometry");

  /// Delay between a move or a resize and its write.
  const SETTLE_DELAY: Duration = Duration::from_secs(1);

  /// Reads the geometry of the last run, fitted to the attached monitors, or `None` when none of them shows it.
  pub(crate) fn restore<R: Runtime>(
    application: &AppHandle<R>,
    preferences: &Preferences,
    config: &WindowConfig,
  ) -> Option<WindowGeometry> {
    let saved: WindowGeometry = preferences.read(Self::PREFERENCE_KEY)?;
    let fitted: WindowGeometry = saved.fit(
      &MonitorWorkArea::list(application),
      config.min_width.unwrap_or_default(),
      config.min_height.unwrap_or_default(),
    )?;

    log::info!(
      "Restoring main window geometry: {}x{} at {},{}{}",
      fitted.width,
      fitted.height,
      fitted.x,
      fitted.y,
      if fitted.maximized { ", maximized" } else { "" }
    );

    Some(fitted)
  }

  /// Tracks `window` from the geometry it was opened at.
  pub(crate) fn track<R: Runtime>(window: &WebviewWindow<R>, preferences: Preferences, opened: Option<WindowGeometry>) {
    let opened: WindowGeometry = WindowGeometry::measure(window, opened.unwrap_or_default());

    let tracker: Arc<Self> = Arc::new(Self {
      preferences,
      state: Mutex::new(WindowGeometryState::new(opened)),
    });

    let tracked: WebviewWindow<R> = window.clone();

    window.on_window_event(move |event| match event {
      WindowEvent::Moved(_) | WindowEvent::Resized(_) => tracker.record(&tracked),
      WindowEvent::CloseRequested { .. } => tracker.close(&tracked),
      // Nothing can be measured now: Tauri releases the native window before it reports the destruction. Every earlier
      // move and resize was measured when it happened.
      WindowEvent::Destroyed => tracker.save(),
      _ => (),
    });
  }

  /// Records the window's geometry, and writes it once the window stops moving.
  fn record<R: Runtime>(self: &Arc<Self>, window: &WebviewWindow<R>) {
    if !self.measure(window).begin_settling() {
      return;
    }

    let tracker: Arc<Self> = Arc::clone(self);

    thread::spawn(move || {
      thread::sleep(Self::SETTLE_DELAY);

      tracker.write();
    });
  }

  /// Records the window's last geometry and saves it to disk.
  fn close<R: Runtime>(&self, window: &WebviewWindow<R>) {
    drop(self.measure(window));
    self.save();
  }

  /// Saves the recorded geometry to disk now, since the process may exit before a settle delay ends.
  fn save(&self) {
    self.write();

    if self.lock().take_unsaved()
      && let Err(error) = self.preferences.flush()
    {
      log::error!("{error}");
    }
  }

  /// Measures the window under the lock and returns the guard, so the caller acts on this measurement.
  fn measure<R: Runtime>(&self, window: &WebviewWindow<R>) -> MutexGuard<'_, WindowGeometryState> {
    let mut state: MutexGuard<'_, WindowGeometryState> = self.lock();
    let measured: WindowGeometry = WindowGeometry::measure(window, state.get_geometry());

    state.record(measured);

    state
  }

  fn write(&self) {
    let geometry: Option<WindowGeometry> = self.lock().take_unwritten();

    if let Some(geometry) = geometry
      && let Err(error) = self.preferences.write(Self::PREFERENCE_KEY, &geometry)
    {
      log::error!("{error}");
    }
  }

  /// Locks the state, also after a panic: every update replaces whole fields, so the state is at most one record
  /// behind.
  fn lock(&self) -> MutexGuard<'_, WindowGeometryState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
