/// Where a docked panel's window stands in a build: its top right corner, so it widens leftwards, and the widest the row
/// lets a panel be, none where the row fits as it is.
pub(crate) struct DeveloperPanelDock {
  pub corner: egui::Pos2,
  pub cap: Option<f32>,
}
