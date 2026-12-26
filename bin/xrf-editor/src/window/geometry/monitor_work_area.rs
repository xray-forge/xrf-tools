use tauri::{AppHandle, Monitor, PhysicalRect, Runtime};

/// Area of one monitor that windows may occupy, without the taskbar and similar bars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MonitorWorkArea {
  pub x: i32,
  pub y: i32,
  pub width: u32,
  pub height: u32,
  pub scale: f64,
}

impl MonitorWorkArea {
  /// Lists the work areas of every attached monitor, or none when they cannot be read.
  pub(crate) fn list<R: Runtime>(application: &AppHandle<R>) -> Vec<Self> {
    match application.available_monitors() {
      Ok(monitors) => monitors.iter().map(Self::from).collect(),
      Err(error) => {
        log::error!("Failed to read the attached monitors: {error}");

        Vec::new()
      }
    }
  }
}

impl From<&Monitor> for MonitorWorkArea {
  fn from(monitor: &Monitor) -> Self {
    let area: &PhysicalRect<i32, u32> = monitor.work_area();

    Self {
      x: area.position.x,
      y: area.position.y,
      width: area.size.width,
      height: area.size.height,
      scale: monitor.scale_factor(),
    }
  }
}
