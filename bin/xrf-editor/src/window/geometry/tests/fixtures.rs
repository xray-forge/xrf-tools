use crate::window::geometry::monitor_work_area::MonitorWorkArea;
use crate::window::geometry::window_geometry::WindowGeometry;

/// Primary monitor with a taskbar along the bottom.
pub(super) const PRIMARY: MonitorWorkArea = MonitorWorkArea {
  x: 0,
  y: 0,
  width: 1920,
  height: 1040,
  scale: 1.0,
};

/// Second monitor to the left, at negative coordinates of the same desktop, as Windows addresses it.
pub(super) const LEFT: MonitorWorkArea = MonitorWorkArea {
  x: -1280,
  y: 0,
  width: 1280,
  height: 1024,
  scale: 1.0,
};

/// Minimum window width of `tauri.conf.json`, in logical pixels.
pub(super) const MIN_WIDTH: f64 = 900.0;
pub(super) const MIN_HEIGHT: f64 = 600.0;

/// Creates a rectangle measured on an unscaled monitor.
pub(super) fn geometry(x: i32, y: i32, width: u32, height: u32) -> WindowGeometry {
  WindowGeometry {
    x,
    y,
    width,
    height,
    scale: 1.0,
    maximized: false,
  }
}
