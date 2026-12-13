use serde::{Deserialize, Serialize};

/// How far a viewport's view of its scene has caught up with the cuts its camera's host numbered
/// (`WorldHostView::cut`), sent as `RenderViewportEvent::Settle` as it changes.
///
/// A host covering a cut waits for `settled` to reach that cut's number: the frame that cut drew, its caches whole, its
/// scene ready, and so no frame of the place before. An earlier cut settling never reaches it. A scene newly shown
/// starts with none settled, so a level shown anew has settled once `settled` is past none. While `is_hidden`, no frame
/// of the view is drawn and nothing settles: a host waits on readiness alone, as nobody sees the view, and the first
/// frame drawn after is drawn as a cut, as the jumps a view skips are counted.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderSettleReport {
  /// The scene it reports on, as showing the level named it.
  pub scene: u32,
  /// The latest numbered cut a frame drew every cache whole after, none owing work to a later frame, with every part of
  /// its scene ready (`RenderLoadReport::is_ready`); 0 before any.
  pub settled: u64,
  /// Whether no frame of the view is drawn now: its window hidden, as one covered by others is on macOS, or the view
  /// laid out nowhere.
  pub is_hidden: bool,
}
