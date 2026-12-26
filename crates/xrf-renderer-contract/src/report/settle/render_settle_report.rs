use serde::{Deserialize, Serialize};

/// Progress of a viewport's view towards showing the camera cuts its host numbered (`WorldHostView::cut`).
///
/// It is sent as `RenderViewportEvent::Settle` on every change. A host that covers a cut waits until `settled` reaches
/// that cut's number. A newly shown scene starts at 0.
///
/// While `is_hidden` no frame is drawn and nothing settles, so the host waits for the scene to be ready instead. The
/// first frame drawn afterwards counts as a cut.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderSettleReport {
  /// Id of the scene, as returned when the level was shown.
  pub scene: u32,
  /// Number of the latest cut that is completely drawn, or 0 before any.
  ///
  /// Every cache is then complete and every part of the scene is ready (`RenderLoadReport::is_ready`).
  pub settled: u64,
  /// Whether the view draws no frames now, because its window is hidden (on macOS also when covered) or the view has no
  /// layout.
  pub is_hidden: bool,
}
