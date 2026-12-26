use crate::panel::devtools_panel_dock::DevtoolsPanelDock;

/// Place of a panel's window in a build: the panel area, and its dock when docked.
pub(crate) struct DevtoolsPanelPlace {
  pub free: egui::Rect,
  pub docked: Option<DevtoolsPanelDock>,
}
