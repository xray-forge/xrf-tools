use std::mem;

use crate::window::geometry::window_geometry::WindowGeometry;

/// Current geometry of the main window, and how much of it is written and saved.
#[derive(Debug)]
pub(super) struct WindowGeometryState {
  geometry: WindowGeometry,
  written: Option<WindowGeometry>,
  is_settling: bool,
  is_saved: bool,
}

impl WindowGeometryState {
  /// Creates the state of a window opened at `geometry`.
  pub(super) fn new(geometry: WindowGeometry) -> Self {
    Self {
      geometry,
      written: None,
      is_settling: false,
      is_saved: true,
    }
  }

  /// Returns the geometry recorded last.
  pub(super) fn get_geometry(&self) -> WindowGeometry {
    self.geometry
  }

  /// Records the current geometry of the window.
  pub(super) fn record(&mut self, geometry: WindowGeometry) {
    self.geometry = geometry;
  }

  /// Marks a settle delay as running, and returns whether the caller has to start it because none was.
  pub(super) fn begin_settling(&mut self) -> bool {
    !mem::replace(&mut self.is_settling, true)
  }

  /// Ends the settle delay and returns the geometry to write, or `None` when it is unmeasured or already written.
  pub(super) fn take_unwritten(&mut self) -> Option<WindowGeometry> {
    self.is_settling = false;

    if !self.geometry.is_measured() || self.written == Some(self.geometry) {
      return None;
    }

    self.written = Some(self.geometry);
    self.is_saved = false;

    Some(self.geometry)
  }

  /// Returns whether a write still has to be saved to disk, and marks it as saved.
  pub(super) fn take_unsaved(&mut self) -> bool {
    !mem::replace(&mut self.is_saved, true)
  }
}
