use xrf_renderer_contract::{
  RenderAppliedReport, RenderEventSink, RenderFrameReport, RenderLoadReport, RenderSettleReport, RenderViewportEvent,
};

use crate::view::view_settle::ViewSettle;

/// Channel to a viewport's page, with the last values sent, so rarely changing ones are sent only on a change.
pub(crate) struct ViewportPage {
  sink: Box<dyn RenderEventSink>,
  /// Last frame report sent, also returned to callers that poll.
  frame: Option<RenderFrameReport>,
  /// Last applied settings and load progress sent.
  applied: Option<RenderAppliedReport>,
  load: Option<RenderLoadReport>,
  /// Last sent progress of settling after the camera's cuts.
  settle: RenderSettleReport,
  /// Whether the page was told that the renderer cannot draw, so it is told once.
  is_failed: bool,
  /// Whether the page stopped listening, after which its viewport is detached.
  is_gone: bool,
}

impl ViewportPage {
  pub(crate) fn new(sink: Box<dyn RenderEventSink>) -> Self {
    Self {
      sink,
      frame: None,
      applied: None,
      load: None,
      settle: RenderSettleReport::default(),
      is_failed: false,
      is_gone: false,
    }
  }

  /// Returns the last frame report sent, or `None` before the first.
  pub(crate) fn get_frame(&self) -> Option<&RenderFrameReport> {
    self.frame.as_ref()
  }

  pub(crate) fn is_gone(&self) -> bool {
    self.is_gone
  }

  /// Sends the report of the frames since the last one.
  pub(crate) fn tell_frame(&mut self, report: RenderFrameReport) {
    self.frame = Some(report.clone());
    self.send(RenderViewportEvent::Frame {
      report: Box::new(report),
    });
  }

  /// Sends the applied settings of the frames, if changed.
  pub(crate) fn tell_applied(&mut self, report: RenderAppliedReport) {
    if self.applied.as_ref() != Some(&report) {
      self.applied = Some(report.clone());
      self.send(RenderViewportEvent::Applied { report });
    }
  }

  /// Sends the load progress of the scene shown, if changed.
  pub(crate) fn tell_load(&mut self, report: RenderLoadReport) {
    if self.load != Some(report) {
      self.load = Some(report);
      self.send(RenderViewportEvent::Load { report });
    }
  }

  /// Sends the latest settled camera cut in the scene of `load`, if changed.
  ///
  /// A cut settled by `ViewSettle` is sent only while the scene is ready, so a cover lifted on it shows the place
  /// whole. A newly shown scene starts with none settled. `is_hidden` tells that no frame of the view is drawn now
  /// (`RenderSettleReport::is_hidden`).
  pub(crate) fn tell_settle(&mut self, settle: ViewSettle, load: &RenderLoadReport, is_hidden: bool) {
    let before: u64 = if self.settle.scene == load.scene {
      self.settle.settled
    } else {
      0
    };
    let report: RenderSettleReport = RenderSettleReport {
      scene: load.scene,
      settled: if load.is_ready { settle.get_drawn() } else { before },
      is_hidden,
    };

    if self.settle != report {
      self.settle = report;
      self.send(RenderViewportEvent::Settle { report });
    }
  }

  /// Sends whether no frame of the view is drawn now, if changed, while it shows no scene and so nothing settles.
  pub(crate) fn tell_hidden(&mut self, is_hidden: bool) {
    if self.settle.is_hidden != is_hidden {
      self.settle.is_hidden = is_hidden;
      self.send(RenderViewportEvent::Settle { report: self.settle });
    }
  }

  /// Sends that the renderer cannot draw, once until it recovers.
  pub(crate) fn tell_failure(&mut self, message: &str) {
    if !self.is_failed {
      self.is_failed = true;
      self.send(RenderViewportEvent::Failure {
        message: message.to_string(),
      });
    }
  }

  /// Sends that the renderer can draw again, if a failure was sent.
  pub(crate) fn recover(&mut self) {
    if self.is_failed {
      self.is_failed = false;
      self.send(RenderViewportEvent::Recovery);
    }
  }

  fn send(&mut self, event: RenderViewportEvent) {
    if !self.sink.send(event) {
      self.is_gone = true;
    }
  }
}
