use std::sync::Arc;

use xrf_renderer::RenderFrameReport;

use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_ask::DeveloperGraphicsAsk;
use crate::panel::graphics::developer_setting::DeveloperSetting;
use crate::panel::table::developer_table::DeveloperTable;

/// What the graphics panel shows, as the game fills it: the recent frame times as a strip, the latest frame report the
/// renderer sent, which its tables are read from (`DeveloperGraphicsTables`), with the bytes the process has committed
/// of its own memory as the readout shows them, the game loop's tick times as the game tabulates them, and the render,
/// view and upscaling settings as the game's store holds them, with whether the passes are timed on the GPU. What the
/// panel asks of the settings is kept for the game to take (`take_asked`). It names no egui type, so it is tested
/// without one.
#[derive(Debug, Default)]
pub struct DeveloperGraphics {
  strip: DeveloperFrameStrip,
  report: Option<Arc<RenderFrameReport>>,
  committed: Option<u64>,
  ticks: DeveloperTable,
  settings: Vec<DeveloperSetting>,
  is_gpu_timed: bool,
  asked: Vec<DeveloperGraphicsAsk>,
}

impl DeveloperGraphics {
  pub fn get_strip(&self) -> &DeveloperFrameStrip {
    &self.strip
  }

  /// Shows `strip` from the next build.
  pub fn set_strip(&mut self, strip: DeveloperFrameStrip) {
    self.strip = strip;
  }

  /// The latest frame report, none before the first.
  pub fn get_report(&self) -> Option<&RenderFrameReport> {
    self.report.as_deref()
  }

  /// Shows `report` from the next build; shared with the readout, which shows the same report.
  pub fn set_report(&mut self, report: Option<Arc<RenderFrameReport>>) {
    self.report = report;
  }

  /// The bytes the process has committed of its own memory, none where they could not be read.
  pub fn get_committed(&self) -> Option<u64> {
    self.committed
  }

  /// Shows `committed` bytes from the next build, as the readout shows them.
  pub fn set_committed(&mut self, committed: Option<u64>) {
    self.committed = committed;
  }

  /// What the game loop's ticks cost by span, as the game tabulates it; no rows while no game runs.
  pub fn get_ticks(&self) -> &DeveloperTable {
    &self.ticks
  }

  /// Shows `ticks` from the next build.
  pub fn set_ticks(&mut self, ticks: DeveloperTable) {
    self.ticks = ticks;
  }

  /// The settings shown, in path order.
  pub fn get_settings(&self) -> &[DeveloperSetting] {
    &self.settings
  }

  /// Shows `settings` from the next build, in the order given.
  pub fn set_settings(&mut self, settings: Vec<DeveloperSetting>) {
    self.settings = settings;
  }

  /// Whether the settings time each pass on the GPU, as the switch shows it.
  pub fn is_gpu_timed(&self) -> bool {
    self.is_gpu_timed
  }

  pub fn set_gpu_timed(&mut self, is_gpu_timed: bool) {
    self.is_gpu_timed = is_gpu_timed;
  }

  /// Keeps `ask` for the game to take, after those asked before it.
  pub fn ask(&mut self, ask: DeveloperGraphicsAsk) {
    self.asked.push(ask);
  }

  /// What the panel asked of the settings since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperGraphicsAsk> {
    std::mem::take(&mut self.asked)
  }
}
