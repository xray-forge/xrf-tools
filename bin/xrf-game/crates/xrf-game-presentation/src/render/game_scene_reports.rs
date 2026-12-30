use xrf_renderer_contract::{RenderLoadReport, RenderSceneId, RenderSettleReport};

/// Latest load and settle reports of the view, read for the scene it shows.
///
/// The renderer sends a report only on a change, and a level hidden and shown again may keep its scene. Hiding a level
/// therefore forgets no report: each counts whenever its scene is the one shown.
#[derive(Debug, Default)]
pub(crate) struct GameSceneReports {
  /// Scene of the shown level, or `None` while none shows.
  shown: Option<RenderSceneId>,
  /// Latest cut declared before the scene was shown. A frame drawn before may still settle it afterwards.
  declared_before: u64,
  load: Option<RenderLoadReport>,
  settle: RenderSettleReport,
}

impl GameSceneReports {
  /// Shows `scene` after the camera's cut `declared`, or none. Only a later cut counts as settled in it, even if the
  /// view drew the scene before.
  pub(crate) fn show(&mut self, scene: Option<RenderSceneId>, declared: u64) {
    self.shown = scene;
    self.declared_before = declared;
  }

  /// Takes a load report, returning whether it is the first by which the shown scene is ready.
  pub(crate) fn take_load(&mut self, report: RenderLoadReport) -> bool {
    let was_ready: bool = self.is_ready();

    self.load = Some(report);

    !was_ready && self.is_ready()
  }

  /// Takes a settle report, returning whether it changes what [`Self::get_settle`] returns.
  pub(crate) fn take_settle(&mut self, report: RenderSettleReport) -> bool {
    let before: RenderSettleReport = self.get_settle();

    self.settle = report;

    self.get_settle() != before
  }

  pub(crate) fn get_shown(&self) -> Option<RenderSceneId> {
    self.shown
  }

  /// Returns whether the shown scene is reported ready.
  pub(crate) fn is_ready(&self) -> bool {
    self.get_load().is_some_and(|load| load.is_ready)
  }

  /// Returns the load progress of the shown scene, or `None` before its first report.
  pub(crate) fn get_load(&self) -> Option<RenderLoadReport> {
    self.load.filter(|load| self.is_shown(load.scene))
  }

  /// Returns the latest cut settled in the shown scene since it was shown, 0 before any.
  pub(crate) fn get_settle(&self) -> RenderSettleReport {
    match self.is_shown(self.settle.scene) {
      true if self.settle.settled > self.declared_before => self.settle,
      true => RenderSettleReport {
        settled: 0,
        ..self.settle
      },
      false => RenderSettleReport::default(),
    }
  }

  fn is_shown(&self, scene: u32) -> bool {
    self.shown.is_some_and(|shown| shown.0 == scene)
  }
}
