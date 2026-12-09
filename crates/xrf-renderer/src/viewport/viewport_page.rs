use crate::contract::report::applied::render_applied_report::RenderAppliedReport;
use crate::contract::report::frame::render_frame_report::RenderFrameReport;
use crate::contract::report::load::render_load_report::RenderLoadReport;
use crate::contract::viewport::render_viewport_event::RenderViewportEvent;
use crate::host::render_event_sink::RenderEventSink;

/// A viewport's page, with what it was last told, so what changes seldom is sent only as it changes.
pub(crate) struct ViewportPage {
  sink: Box<dyn RenderEventSink>,
  /// What it was last told the frames cost, answered to a caller polling rather than listening.
  frame: Option<RenderFrameReport>,
  /// What it was last told the frames are drawn with, and how far the scene has loaded.
  applied: Option<RenderAppliedReport>,
  load: Option<RenderLoadReport>,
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
