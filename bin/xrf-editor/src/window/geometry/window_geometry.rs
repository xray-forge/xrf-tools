use serde::{Deserialize, Serialize};
use tauri::webview::{WebviewWindow, WebviewWindowBuilder};
use tauri::{Manager, PhysicalPosition, PhysicalSize, Runtime};

use crate::window::geometry::monitor_work_area::MonitorWorkArea;

/// Last rectangle of the main window, in the desktop's physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct WindowGeometry {
  pub x: i32,
  pub y: i32,
  pub width: u32,
  pub height: u32,
  /// Scale factor of the monitor the rectangle was measured on, used to convert it for another one.
  pub scale: f64,
  pub maximized: bool,
}

impl Default for WindowGeometry {
  /// Returns an unmeasured rectangle, so any field missing from a partial file reads as unmeasured.
  fn default() -> Self {
    Self {
      x: 0,
      y: 0,
      width: 0,
      height: 0,
      scale: 0.0,
      maximized: false,
    }
  }
}

impl WindowGeometry {
  /// Returns whether the rectangle has a size and a valid scale, which an edited or truncated file may lack.
  pub(crate) fn is_measured(&self) -> bool {
    self.width > 0 && self.height > 0 && self.scale.is_finite() && self.scale > 0.0
  }

  /// Fits the rectangle to the attached monitor it overlaps most, at no less than `min_width` by `min_height` logical
  /// pixels.
  ///
  /// Returns `None` when the rectangle is unmeasured or overlaps no monitor.
  pub(crate) fn fit(self, monitors: &[MonitorWorkArea], min_width: f64, min_height: f64) -> Option<Self> {
    if !self.is_measured() {
      return None;
    }

    let target: MonitorWorkArea = monitors
      .iter()
      .copied()
      .map(|area| (self.measure_overlap(&area), area))
      .filter(|(overlap, _)| *overlap > 0)
      .max_by_key(|(overlap, _)| *overlap)
      .map(|(_, area)| area)?;

    // A monitor with another scale shows the same window at another size.
    let ratio: f64 = target.scale / self.scale;

    let width: u32 = Self::fit_length(
      Self::scale_length(self.width, ratio),
      Self::get_physical(min_width, target.scale),
      target.width,
    );
    let height: u32 = Self::fit_length(
      Self::scale_length(self.height, ratio),
      Self::get_physical(min_height, target.scale),
      target.height,
    );

    Some(Self {
      x: Self::fit_position(self.x, width, target.x, target.width),
      y: Self::fit_position(self.y, height, target.y, target.height),
      width,
      height,
      scale: target.scale,
      maximized: self.maximized,
    })
  }

  /// Sets the builder to open the window at this rectangle, which must be fitted, and maximized when it was.
  pub(crate) fn open<'a, R: Runtime, M: Manager<R>>(
    &self,
    builder: WebviewWindowBuilder<'a, R, M>,
  ) -> WebviewWindowBuilder<'a, R, M> {
    builder
      .inner_size(f64::from(self.width) / self.scale, f64::from(self.height) / self.scale)
      .position(f64::from(self.x) / self.scale, f64::from(self.y) / self.scale)
      .maximized(self.maximized)
  }

  /// Moves a window built by [`Self::open`] to this rectangle when it opened on another monitor.
  ///
  /// The builder's logical position goes to the first monitor that contains it in its own pixels. That can only be the
  /// wrong monitor when its scale differs from the fitted one, so a different window scale shows the mistake.
  pub(crate) fn confirm<R: Runtime>(&self, window: &WebviewWindow<R>) {
    let scale: f64 = match window.scale_factor() {
      Ok(scale) => scale,
      Err(error) => {
        log::error!("Failed to read the scale the main window opened at: {error}");

        return;
      }
    };

    if (scale - self.scale).abs() <= f64::EPSILON {
      return;
    }

    log::warn!(
      "Main window opened on a monitor scaled {scale} rather than the {} its geometry was fitted to, moving it there",
      self.scale
    );

    // The move restores a maximized window, so it is maximized again on the new monitor.
    if let Err(error) = window.set_position(PhysicalPosition::new(self.x, self.y)) {
      log::error!("Failed to move the main window to its saved position: {error}");
    } else if self.maximized
      && let Err(error) = window.maximize()
    {
      log::error!("Failed to maximize the main window where it was moved: {error}");
    }
  }

  /// Measures the window's rectangle, keeping `previous` when it is maximized, minimized or unreadable.
  pub(crate) fn measure<R: Runtime>(window: &WebviewWindow<R>, previous: Self) -> Self {
    let is_maximized: bool = Self::read_window_state(window.is_maximized(), "maximized");

    // A maximized or minimized window has a rectangle the user did not choose; `previous` holds the one it restores to.
    if is_maximized || Self::read_window_state(window.is_minimized(), "minimized") {
      return Self {
        maximized: is_maximized,
        ..previous
      };
    }

    let (position, size, scale) = match Self::measure_rectangle(window) {
      Ok(measured) => measured,
      Err(error) => {
        log::error!("Failed to measure the main window: {error}");

        return previous;
      }
    };

    Self {
      x: position.x,
      y: position.y,
      width: size.width,
      height: size.height,
      scale,
      maximized: false,
    }
  }

  /// Reads the three measurements together, so an unreadable window is reported once.
  fn measure_rectangle<R: Runtime>(
    window: &WebviewWindow<R>,
  ) -> tauri::Result<(PhysicalPosition<i32>, PhysicalSize<u32>, f64)> {
    Ok((window.outer_position()?, window.inner_size()?, window.scale_factor()?))
  }

  fn read_window_state(state: tauri::Result<bool>, name: &str) -> bool {
    state.unwrap_or_else(|error| {
      log::error!("Failed to read whether the main window is {name}: {error}");

      false
    })
  }

  /// Converts a length of the window configuration from logical to physical pixels.
  fn get_physical(length: f64, scale: f64) -> u32 {
    let physical: f64 = (length * scale).round();

    if physical > 0.0 {
      physical.min(f64::from(u32::MAX)) as u32
    } else {
      0
    }
  }

  fn scale_length(length: u32, ratio: f64) -> u32 {
    (f64::from(length) * ratio).round().clamp(1.0, f64::from(u32::MAX)) as u32
  }

  /// Clamps a side between the window's minimum size and the work area.
  fn fit_length(length: u32, minimum: u32, available: u32) -> u32 {
    length.clamp(minimum.min(available), available)
  }

  /// Moves a side back inside the work area, to its origin when the window fills it.
  fn fit_position(position: i32, length: u32, origin: i32, available: u32) -> i32 {
    let remainder: i32 = i32::try_from(available.saturating_sub(length)).unwrap_or(i32::MAX);
    let last: i32 = origin.saturating_add(remainder);

    position.clamp(origin, origin.max(last))
  }

  fn measure_overlap(&self, area: &MonitorWorkArea) -> i64 {
    let width: i64 = Self::measure_overlap_length(self.x, self.width, area.x, area.width);
    let height: i64 = Self::measure_overlap_length(self.y, self.height, area.y, area.height);

    width * height
  }

  fn measure_overlap_length(position: i32, length: u32, origin: i32, available: u32) -> i64 {
    let start: i64 = i64::from(position).max(i64::from(origin));
    let end: i64 = (i64::from(position) + i64::from(length)).min(i64::from(origin) + i64::from(available));

    (end - start).max(0)
  }
}
