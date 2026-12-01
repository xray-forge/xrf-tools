use std::sync::Arc;

use xrf_renderer::RenderFrameReport;

use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_ask::DeveloperGraphicsAsk;
use crate::panel::graphics::developer_setting::DeveloperSetting;
use crate::panel::table::developer_table::DeveloperTable;
use crate::readout::developer_process_memory::DeveloperProcessMemory;

/// What the graphics panel shows, as the game fills it: the recent frame times as a strip, the latest frame report the
/// renderer sent, which its tables are read from (`DeveloperGraphicsTables`), with what the process holds of its own
/// memory as the readout shows it, the game loop's tick times and the main thread's times as the game tabulates them,
/// and the render, view and upscaling settings as the game's store holds them, with whether the passes are timed on
/// the GPU. What the panel asks of the settings is kept for the game to take (`take_asked`). It names no egui type, so
/// it is tested without one.
#[derive(Debug, Default)]
pub struct DeveloperGraphics {
  strip: DeveloperFrameStrip,
  report: Option<Arc<RenderFrameReport>>,
  process: DeveloperProcessMemory,
  ticks: DeveloperTable,
  main: DeveloperTable,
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

  /// What the process holds of its own memory, each figure none where it could not be read.
  pub fn get_process_memory(&self) -> DeveloperProcessMemory {
    self.process
  }

  /// Shows what `process` holds of its own memory from the next build, as the readout shows it.
  pub fn set_process_memory(&mut self, process: DeveloperProcessMemory) {
    self.process = process;
  }

  /// What the game loop's ticks cost by span, as the game tabulates it; no rows while no game runs.
  pub fn get_ticks(&self) -> &DeveloperTable {
    &self.ticks
  }

  /// Shows `ticks` from the next build.
  pub fn set_ticks(&mut self, ticks: DeveloperTable) {
    self.ticks = ticks;
  }

  /// What the main thread's iterations and the developer layer's builds cost by part, as the game tabulates it.
  pub fn get_main(&self) -> &DeveloperTable {
    &self.main
  }

  /// Shows `main` from the next build.
  pub fn set_main(&mut self, main: DeveloperTable) {
    self.main = main;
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
