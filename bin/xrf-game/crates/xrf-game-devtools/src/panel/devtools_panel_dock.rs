/// Place of a docked panel: its top right corner, from which it widens to the left, and the row's width cap, if any.
pub(crate) struct DevtoolsPanelDock {
  pub corner: egui::Pos2,
  pub cap: Option<f32>,
}
