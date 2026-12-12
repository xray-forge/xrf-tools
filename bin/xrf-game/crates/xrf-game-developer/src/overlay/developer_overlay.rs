use crate::overlay::developer_overlay_room::DeveloperOverlayRoom;

/// A screen another crate paints into the layer's build, under every other part of it and never over a load: the
/// player's HUD. The layer owns the one egui context the renderer's overlay pass takes, so the player's screens are
/// lent in through this seam rather than built in a context of their own.
pub trait DeveloperOverlay {
  /// Paints over `ui`, keeping clear of what `room` says the layer shows.
  fn show(&self, ui: &egui::Ui, room: DeveloperOverlayRoom);
}
