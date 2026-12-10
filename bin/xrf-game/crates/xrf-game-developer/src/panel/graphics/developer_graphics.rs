use std::sync::Arc;

use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport, RenderMemoryReport};

use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_request::DeveloperGraphicsRequest;
use crate::panel::graphics::developer_setting::DeveloperSetting;
use crate::panel::table::developer_table::DeveloperTable;
use crate::readout::developer_process_memory::DeveloperProcessMemory;

/// Graphics panel data filled by the game: frame strip, latest renderer frame report (`DeveloperGraphicsTables`), the
/// GPU drawn on, the renderer's GPU memory walked by section while the panel shows it, process memory, loop tick and
/// main thread timings, render, view and upscaling settings, and GPU pass timing. Setting requests queue for
/// `take_asked`. It uses no egui types, so tests need none.
#[derive(Debug, Default)]
pub struct DeveloperGraphics {
  strip: DeveloperFrameStrip,
  report: Option<Arc<RenderFrameReport>>,
  device: Option<RenderDeviceReport>,
  /// The renderer's GPU memory with its reserve and sections, the latest the game was answered; none before.
  memory: Option<RenderMemoryReport>,
  /// Whether the memory section was drawn since the game last took it, so it asks for the sections only while shown.
  is_memory_shown: bool,
  process: DeveloperProcessMemory,
  ticks: DeveloperTable,
  main: DeveloperTable,
  settings: Vec<DeveloperSetting>,
  is_gpu_timed: bool,
  asked: Vec<DeveloperGraphicsRequest>,
}

impl DeveloperGraphics {
  pub fn get_strip(&self) -> &DeveloperFrameStrip {
    &self.strip
  }

  /// Shows `strip` from the next build.
  pub fn set_strip(&mut self, strip: DeveloperFrameStrip) {
    self.strip = strip;
  }

  /// Returns the latest frame report, if any.
  pub fn get_report(&self) -> Option<&RenderFrameReport> {
    self.report.as_deref()
  }

  /// Shows `report` from the next build; the readout shares it.
  pub fn set_report(&mut self, report: Option<Arc<RenderFrameReport>>) {
    self.report = report;
  }

  /// Returns the GPU drawn on, `None` while no GPU is started.
  pub fn get_device(&self) -> Option<&RenderDeviceReport> {
    self.device.as_ref()
  }

  /// Shows `device` from the next build.
  pub fn set_device(&mut self, device: Option<RenderDeviceReport>) {
    self.device = device;
  }

  /// Returns the renderer's GPU memory walked by section, `None` before the first answer.
  pub fn get_memory(&self) -> Option<&RenderMemoryReport> {
    self.memory.as_ref()
  }

  /// Shows `memory`, walked by section, from the next build.
  pub fn set_memory(&mut self, memory: Option<RenderMemoryReport>) {
    self.memory = memory;
  }

  /// Notes the memory section drawn in this build.
  pub fn note_memory_shown(&mut self) {
    self.is_memory_shown = true;
  }

  /// Takes whether the memory section was drawn since the last take.
  pub fn take_memory_shown(&mut self) -> bool {
    std::mem::take(&mut self.is_memory_shown)
  }

  /// Returns process memory figures, each `None` when unreadable.
  pub fn get_process_memory(&self) -> DeveloperProcessMemory {
    self.process
  }

  /// Shows `process` memory from the next build, as the readout does.
  pub fn set_process_memory(&mut self, process: DeveloperProcessMemory) {
    self.process = process;
  }

  /// Returns loop tick costs by span; empty while no game runs.
  pub fn get_ticks(&self) -> &DeveloperTable {
    &self.ticks
  }

  /// Shows `ticks` from the next build.
  pub fn set_ticks(&mut self, ticks: DeveloperTable) {
    self.ticks = ticks;
  }

  /// Returns main thread iteration and layer build costs by part.
  pub fn get_main(&self) -> &DeveloperTable {
    &self.main
  }

  /// Shows `main` from the next build.
  pub fn set_main(&mut self, main: DeveloperTable) {
    self.main = main;
  }

  /// Returns the shown settings in path order.
  pub fn get_settings(&self) -> &[DeveloperSetting] {
    &self.settings
  }

  /// Shows `settings` from the next build, in the given order.
  pub fn set_settings(&mut self, settings: Vec<DeveloperSetting>) {
    self.settings = settings;
  }

  /// Returns whether passes are timed on the GPU.
  pub fn is_gpu_timed(&self) -> bool {
    self.is_gpu_timed
  }

  pub fn set_gpu_timed(&mut self, is_gpu_timed: bool) {
    self.is_gpu_timed = is_gpu_timed;
  }

  /// Queues `ask` after earlier requests.
  pub fn ask(&mut self, ask: DeveloperGraphicsRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's setting requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperGraphicsRequest> {
    std::mem::take(&mut self.asked)
  }
}
