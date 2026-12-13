use xrf_renderer_contract::{
  RenderAppliedReport, RenderEventSink, RenderFrameReport, RenderLoadReport, RenderSettleReport, RenderViewportEvent,
};

use crate::view::view_settle::ViewSettle;

/// A viewport's page, with what it was last told, so what changes seldom is sent only as it changes.
pub(crate) struct ViewportPage {
  sink: Box<dyn RenderEventSink>,
  /// What it was last told the frames cost, answered to a caller polling rather than listening.
  frame: Option<RenderFrameReport>,
  /// What it was last told the frames are drawn with, and how far the scene has loaded.
  applied: Option<RenderAppliedReport>,
  load: Option<RenderLoadReport>,
  /// How far it was told its view has caught up with its camera host's numbered cuts.
  settle: RenderSettleReport,
  /// The scene ready at the last settle told, so the frame after it drew with every part resident throughout.
  ready: Option<u32>,
  /// Whether it was told the renderer cannot draw, so it is told once.
  is_failed: bool,
  /// Whether it stopped listening, after which its viewport is detached.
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
      ready: None,
      is_failed: false,
      is_gone: false,
    }
  }

  /// What the frames cost when it was last told, none before the first time.
  pub(crate) fn get_frame(&self) -> Option<&RenderFrameReport> {
    self.frame.as_ref()
  }

  pub(crate) fn is_gone(&self) -> bool {
    self.is_gone
  }

  /// Tells it what the frames since the last report cost.
  pub(crate) fn tell_frame(&mut self, report: RenderFrameReport) {
    self.frame = Some(report.clone());
    self.send(RenderViewportEvent::Frame {
      report: Box::new(report),
    });
  }

  /// Tells it what the frames are drawn with, where that changed.
  pub(crate) fn tell_applied(&mut self, report: RenderAppliedReport) {
    if self.applied.as_ref() != Some(&report) {
      self.applied = Some(report.clone());
      self.send(RenderViewportEvent::Applied { report });
    }
  }

  /// Tells it how far the scene shown has loaded, where that changed.
  pub(crate) fn tell_load(&mut self, report: RenderLoadReport) {
    if self.load != Some(report) {
      self.load = Some(report);
      self.send(RenderViewportEvent::Load { report });
    }
  }

  /// Tells it how far its view of the scene `load` reports on has caught up with its camera host's numbered cuts, where
  /// that changed: a cut its view drew whole settles only where the scene was ready already at the last settle, so the
  /// frame drew with every part resident and a cover lifted on it shows the place whole. A scene newly shown starts
  /// with none settled. `is_hidden` says no frame of the view is drawn now (`RenderSettleReport::is_hidden`).
  pub(crate) fn tell_settle(&mut self, settle: ViewSettle, load: &RenderLoadReport, is_hidden: bool) {
    let is_ready_throughout: bool = load.is_ready && self.ready == Some(load.scene);

    let before: u64 = if self.settle.scene == load.scene {
      self.settle.settled
    } else {
      0
    };
    let report: RenderSettleReport = RenderSettleReport {
      scene: load.scene,
      settled: if is_ready_throughout {
        settle.get_drawn()
      } else {
        before
      },
      is_hidden,
    };

    self.ready = load.is_ready.then_some(load.scene);

    if self.settle != report {
      self.settle = report;
      self.send(RenderViewportEvent::Settle { report });
    }
  }

  /// Tells it the renderer cannot draw, once until it can again.
  pub(crate) fn tell_failure(&mut self, message: &str) {
    if !self.is_failed {
      self.is_failed = true;
      self.send(RenderViewportEvent::Failure {
        message: message.to_string(),
      });
    }
  }

  /// Lets a later failure be told again, once the renderer draws again.
  pub(crate) fn recover(&mut self) {
    self.is_failed = false;
  }

  fn send(&mut self, event: RenderViewportEvent) {
    if !self.sink.send(event) {
      self.is_gone = true;
    }
  }
}
