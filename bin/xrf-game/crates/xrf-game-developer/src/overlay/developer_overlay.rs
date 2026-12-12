use crate::overlay::developer_overlay_room::DeveloperOverlayRoom;

/// Screens another crate paints and works in the layer's build, under every other part of it and never over a load:
/// the player's HUD and, while the game sets the layer's screen on, a window taking clicks. The layer owns the one
/// egui context the renderer's overlay pass takes, so the player's screens are lent in through this seam rather than
/// built in a context of their own.
pub trait DeveloperOverlay {
  /// Paints over `ui`, keeping clear of what `room` says the layer shows, and keeps what was clicked for its owner to
  /// take after the build. It may be called more than once a build, as egui runs another pass to settle a layout, and
  /// input arrives in the first pass alone, even one egui discards: add each call's clicks, never replace them.
  fn show(&mut self, ui: &egui::Ui, room: DeveloperOverlayRoom);
}
