use serde::Serialize;
use xrf_game_mcp::GameFrameSection;
use xrf_renderer::{
  RenderAntialiasing, RenderBackend, RenderDlssAvailability, RenderDrawableReport, RenderFramePhases,
  RenderFrameReport, RenderGraphReport, RenderGroupCost, RenderLightsReport, RenderMemoryReport, RenderParticlesReport,
  RenderPassCost, RenderStaticReport,
};

use crate::memory::game_process_memory::GameProcessMemory;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;

/// What the graphics panel shows, as an agent reads it from the latest frame report: how fast the frames came, always,
/// then each section asked, borrowed from the report as it serializes, and none of the rest. The frame times come as
/// their summary over the seconds asked, as `frame_times` says it, never as the report's per-frame lists. Means are
/// milliseconds a frame, sizes device pixels, memory bytes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFrameReading<'a> {
  pub frames_per_second: f32,
  pub frame_time_ms: f32,
  pub frame_time_max_ms: f32,
  /// `times`: the frames over the seconds asked, none where none was reported in them.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub frame_times: Option<GameFrameTimesSummary>,
  /// `phases`: the render thread's phases, then its own work and the GPU's a frame, the GPU's where it is timed.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub phases: Option<&'a RenderFramePhases>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub cpu_time_ms: Option<f32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub gpu_time_ms: Option<f32>,
  /// `groups`: what each encode group cost, in the order the frame records them.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub groups: Option<&'a [RenderGroupCost]>,
  /// `passes`: whether passes are timed on the GPU, and what each cost while they are.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub is_gpu_timed: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub passes: Option<&'a [RenderPassCost]>,
  /// `sizes`: the sizes drawn, rendered and resolved at, and what draws and smooths the frame.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub width: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub height: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub render_width: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub render_height: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub output_width: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub output_height: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub antialiasing: Option<RenderAntialiasing>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub is_ray_reconstructed: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub dlss: Option<RenderDlssAvailability>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub ray_reconstruction: Option<RenderDlssAvailability>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub has_ray_queries: Option<bool>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub backend: Option<RenderBackend>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub adapter: Option<&'a str>,
  /// `counts`: the level's static draws, lights, particles and other drawables against their room.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub static_draws: Option<&'a RenderStaticReport>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub lights: Option<&'a RenderLightsReport>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub particles: Option<&'a RenderParticlesReport>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub drawables: Option<&'a [RenderDrawableReport]>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sector_time_ms: Option<f32>,
  /// `memory`: what the renderer holds of the GPU's memory, in bytes, and by section, with the bytes the process has
  /// committed of its own memory as the readout shows them, none where they could not be read.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub memory: Option<&'a RenderMemoryReport>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub process_committed_bytes: Option<u64>,
  /// `graph`: what the frame graph made of its latest frame, none before its first.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub graph: Option<&'a RenderGraphReport>,
}

impl<'a> GameFrameReading<'a> {
  /// The reading of `report`'s `sections`, the frame times as `frame_times` sums them.
  pub(crate) fn of(
    report: &'a RenderFrameReport,
    frame_times: Option<GameFrameTimesSummary>,
    sections: &[GameFrameSection],
  ) -> Self {
    let has = |section: GameFrameSection| sections.contains(&section);
    let phases: bool = has(GameFrameSection::Phases);
    let passes: bool = has(GameFrameSection::Passes);
    let sizes: bool = has(GameFrameSection::Sizes);
    let counts: bool = has(GameFrameSection::Counts);

    Self {
      frames_per_second: report.frames_per_second,
      frame_time_ms: report.frame_time,
      frame_time_max_ms: report.frame_time_max,
      frame_times: frame_times.filter(|_| has(GameFrameSection::Times)),
      phases: phases.then_some(&report.phases),
      cpu_time_ms: phases.then_some(report.cpu_time),
      gpu_time_ms: report.gpu_time.filter(|_| phases),
      groups: has(GameFrameSection::Groups).then_some(report.groups.as_slice()),
      is_gpu_timed: passes.then_some(report.is_gpu_timed),
      passes: passes.then_some(report.passes.as_slice()),
      width: sizes.then_some(report.width),
      height: sizes.then_some(report.height),
      render_width: sizes.then_some(report.render_width),
      render_height: sizes.then_some(report.render_height),
      output_width: sizes.then_some(report.output_width),
      output_height: sizes.then_some(report.output_height),
      antialiasing: sizes.then_some(report.antialiasing),
      is_ray_reconstructed: sizes.then_some(report.is_ray_reconstructed),
      dlss: sizes.then_some(report.dlss),
      ray_reconstruction: sizes.then_some(report.ray_reconstruction),
      has_ray_queries: sizes.then_some(report.has_ray_queries),
      backend: sizes.then_some(report.backend),
      adapter: sizes.then_some(report.adapter.as_str()),
      static_draws: counts.then_some(&report.static_draws),
      lights: counts.then_some(&report.lights),
      particles: counts.then_some(&report.particles),
      drawables: counts.then_some(report.drawables.as_slice()),
      sector_time_ms: counts.then_some(report.sector_time),
      memory: has(GameFrameSection::Memory).then_some(&report.memory),
      process_committed_bytes: None,
      graph: report.graph.as_deref().filter(|_| has(GameFrameSection::Graph)),
    }
  }

  /// This reading with `process`'s memory as last read, in the memory section where it is asked.
  pub(crate) fn with_process_memory(self, process: Option<GameProcessMemory>) -> Self {
    Self {
      process_committed_bytes: process
        .filter(|_| self.memory.is_some())
        .map(|process| process.committed),
      ..self
    }
  }
}
