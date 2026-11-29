use crate::panel::developer_panel_dock::DeveloperPanelDock;

/// Where one panel's window is drawn in a build: the room panels stand in, and where it is docked, none where it floats.
pub(crate) struct DeveloperPanelPlace {
  pub free: egui::Rect,
  pub docked: Option<DeveloperPanelDock>,
}
