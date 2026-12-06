use crate::panel::developer_panel_dock::DeveloperPanelDock;

/// Panel window placement in a build: the panel area and its dock, if docked.
pub(crate) struct DeveloperPanelPlace {
  pub free: egui::Rect,
  pub docked: Option<DeveloperPanelDock>,
}
