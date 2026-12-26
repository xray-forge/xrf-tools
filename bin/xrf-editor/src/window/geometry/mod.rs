//! Geometry of the main window: restored from the last run, fitted to the attached monitors, and tracked for the next
//! run.

mod monitor_work_area;
mod window_geometry;
mod window_geometry_state;
mod window_geometry_tracker;

#[cfg(test)]
mod tests;

pub(super) use window_geometry::WindowGeometry;
pub(super) use window_geometry_tracker::WindowGeometryTracker;
