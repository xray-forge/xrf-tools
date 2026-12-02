/// Docked panel placement in a build: its top right corner, so it widens leftwards, and the row's width cap, if needed.
pub(crate) struct DeveloperPanelDock {
  pub corner: egui::Pos2,
  pub cap: Option<f32>,
}
