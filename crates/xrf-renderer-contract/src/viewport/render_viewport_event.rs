use serde::{Deserialize, Serialize};

use crate::report::applied::render_applied_report::RenderAppliedReport;
use crate::report::frame::render_frame_report::RenderFrameReport;
use crate::report::load::render_load_report::RenderLoadReport;
use crate::report::settle::render_settle_report::RenderSettleReport;

/// What the renderer tells a viewport's page.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RenderViewportEvent {
  /// What the recent frames cost.
  Frame { report: Box<RenderFrameReport> },
  /// What its frames are drawn with, as the renderer resolved what it was asked, sent as it changes.
  Applied { report: RenderAppliedReport },
  /// How far its scene has loaded, sent as it changes.
  Load { report: RenderLoadReport },
  /// How far its view has caught up with its camera's cuts, sent as it changes.
  Settle { report: RenderSettleReport },
  /// The renderer cannot draw this viewport, and why, sent once until it recovers.
  Failure { message: String },
  /// The renderer can draw this viewport again after a failure.
  Recovery,
}
