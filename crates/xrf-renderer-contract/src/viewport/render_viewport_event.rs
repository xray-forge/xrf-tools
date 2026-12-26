use serde::{Deserialize, Serialize};

use crate::report::applied::render_applied_report::RenderAppliedReport;
use crate::report::frame::render_frame_report::RenderFrameReport;
use crate::report::load::render_load_report::RenderLoadReport;
use crate::report::settle::render_settle_report::RenderSettleReport;

/// Event the renderer sends to a viewport's page.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RenderViewportEvent {
  /// Cost of the recent frames.
  Frame { report: Box<RenderFrameReport> },
  /// Settings its frames are drawn with after the renderer resolved the requested ones, sent on every change.
  Applied { report: RenderAppliedReport },
  /// Loading progress of its scene, sent on every change.
  Load { report: RenderLoadReport },
  /// Progress of its view towards showing the latest camera cut, sent on every change.
  Settle { report: RenderSettleReport },
  /// Reason the renderer cannot draw this viewport, sent once until it recovers.
  Failure { message: String },
  /// Recovery after a failure.
  Recovery,
}
