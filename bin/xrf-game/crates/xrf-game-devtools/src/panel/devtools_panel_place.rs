use crate::panel::devtools_panel_dock::DevtoolsPanelDock;

/// Panel window placement in a build: the panel area and its dock, if docked.
pub(crate) struct DevtoolsPanelPlace {
  pub free: egui::Rect,
  pub docked: Option<DevtoolsPanelDock>,
}
