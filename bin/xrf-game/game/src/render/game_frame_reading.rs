use serde::Serialize;
use xrf_game_mcp::GameFrameSection;
use xrf_renderer::{
  RenderAntialiasing, RenderBackend, RenderDlssAvailability, RenderDrawableReport, RenderFramePhases,
  RenderFrameReport, RenderGraphReport, RenderGroupCost, RenderLightsReport, RenderMemoryReport, RenderParticlesReport,
  RenderPassCost, RenderStaticReport,
};

use crate::memory::game_process_memory::GameProcessMemory;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;

/// What the graphics panel shows, as an agent reads it from the latest frame report: the sections asked, named in
/// `sections`, how fast the frames came, then each section's fields borrowed from the report as it serializes. Every
/// field is present: one of a section not asked is null, and one asked but not known is null with its reason beside
/// it. The frame times come as their summary over the seconds asked, as `frame_times` says it, never as the report's
/// per-frame lists. The report's own sections keep the renderer's names: its phases and passes are milliseconds a
/// frame, its memory bytes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFrameReading<'a> {
  /// The sections answered, by the names a read takes.
  pub sections: &'a [GameFrameSection],
  /// Why every field is null: no frame reported yet; null once one was.
  pub report_absent: Option<&'static str>,
  /// Frames a second over the report's span.
  pub frames_per_second: Option<f32>,
  /// The mean frame time over the report's span.
  pub frame_time_ms: Option<f32>,
  /// The slowest frame time over the report's span.
  pub frame_time_max_ms: Option<f32>,
  /// `times`: the frames over the seconds asked.
  pub frame_times: Option<GameFrameTimesSummary>,
  /// Why the frame times are null though asked: no frame was reported in the seconds asked.
  pub frame_times_absent: Option<&'static str>,
  /// `phases`: the render thread's phases.
  pub phases: Option<&'a RenderFramePhases>,
  /// `phases`: the render thread's own work a frame.
  pub cpu_time_ms: Option<f32>,
  /// `phases`: the GPU's work a frame.
  pub gpu_time_ms: Option<f32>,
  /// Why the GPU's time is null though asked: the GPU does not time frames here.
  pub gpu_time_absent: Option<&'static str>,
  /// `groups`: what each encode group cost, in the order the frame records them.
  pub groups: Option<&'a [RenderGroupCost]>,
  /// `passes`: whether passes are timed on the GPU.
  pub is_gpu_timed: Option<bool>,
  /// `passes`: what each pass cost while they are timed.
  pub passes: Option<&'a [RenderPassCost]>,
  /// `sizes`: the window's width.
  pub width_px: Option<u32>,
  /// `sizes`: the window's height.
  pub height_px: Option<u32>,
  /// `sizes`: the width the frame renders at.
  pub render_width_px: Option<u32>,
  /// `sizes`: the height the frame renders at.
  pub render_height_px: Option<u32>,
  /// `sizes`: the width the frame resolves to.
  pub output_width_px: Option<u32>,
  /// `sizes`: the height the frame resolves to.
  pub output_height_px: Option<u32>,
  /// `sizes`: what smooths the frame.
  pub antialiasing: Option<RenderAntialiasing>,
  /// `sizes`: whether DLSS reconstructs its rays.
  pub is_ray_reconstructed: Option<bool>,
  /// `sizes`: whether DLSS is there.
  pub dlss: Option<RenderDlssAvailability>,
  /// `sizes`: whether its ray reconstruction is there.
  pub ray_reconstruction: Option<RenderDlssAvailability>,
  /// `sizes`: whether the GPU has ray queries.
  pub has_ray_queries: Option<bool>,
  /// `sizes`: the graphics API drawn with.
  pub backend: Option<RenderBackend>,
  /// `sizes`: the GPU's name.
  pub adapter: Option<&'a str>,
  /// `counts`: the level's static draws against their room.
  pub static_draws: Option<&'a RenderStaticReport>,
  /// `counts`: the level's lights against their room.
  pub lights: Option<&'a RenderLightsReport>,
  /// `counts`: the level's particles against their room.
  pub particles: Option<&'a RenderParticlesReport>,
  /// `counts`: the other drawables against their room.
  pub drawables: Option<&'a [RenderDrawableReport]>,
  /// `counts`: what the sectors took to find a frame.
  pub sector_time_ms: Option<f32>,
  /// `memory`: what the renderer holds of the GPU's memory, by section.
  pub memory: Option<&'a RenderMemoryReport>,
  /// `memory`: the bytes the process has committed of its own memory as the readout shows them, null where they could
  /// not be read.
  pub process_committed_bytes: Option<u64>,
  /// `memory`: the bytes of the process's own resident now (its private working set) as the readout shows them, null
  /// where they could not be read.
  pub process_working_set_bytes: Option<u64>,
  /// `graph`: what the frame graph made of its latest frame.
  pub graph: Option<&'a RenderGraphReport>,
  /// Why the graph is null though asked: the frame graph has drawn no frame yet.
  pub graph_absent: Option<&'static str>,
}

impl<'a> GameFrameReading<'a> {
  /// Why a reading has no fields: no report yet.
  pub(crate) const NO_FRAME: &'static str = "no frame reported yet";

  /// Why the frame times asked are null.
  const NO_TIMES: &'static str = "no frame was reported in the seconds asked";

  /// Why the GPU's time asked is null.
  const NO_GPU_TIME: &'static str = "the GPU does not time frames here";

  /// Why the graph asked is null.
  const NO_GRAPH: &'static str = "the frame graph has drawn no frame yet";

  /// The reading of `report`'s `sections`, none before the first, the frame times as `frame_times` sums them, the
  /// process's memory as last read.
  pub(crate) fn of(
    report: Option<&'a RenderFrameReport>,
    frame_times: Option<GameFrameTimesSummary>,
    process: Option<GameProcessMemory>,
    sections: &'a [GameFrameSection],
  ) -> Self {
    let has = |section: GameFrameSection| report.filter(|_| sections.contains(&section));
    let times: bool = has(GameFrameSection::Times).is_some();
    let phases: Option<&RenderFrameReport> = has(GameFrameSection::Phases);
    let passes: Option<&RenderFrameReport> = has(GameFrameSection::Passes);
    let sizes: Option<&RenderFrameReport> = has(GameFrameSection::Sizes);
    let counts: Option<&RenderFrameReport> = has(GameFrameSection::Counts);
    let memory: Option<&RenderFrameReport> = has(GameFrameSection::Memory);
    let graph: Option<&RenderFrameReport> = has(GameFrameSection::Graph);
    let frame_times: Option<GameFrameTimesSummary> = frame_times.filter(|_| times);

    Self {
      sections,
      report_absent: report.is_none().then_some(Self::NO_FRAME),
      frames_per_second: report.map(|report| report.frames_per_second),
      frame_time_ms: report.map(|report| report.frame_time),
      frame_time_max_ms: report.map(|report| report.frame_time_max),
      frame_times_absent: (times && frame_times.is_none()).then_some(Self::NO_TIMES),
      frame_times,
      phases: phases.map(|report| &report.phases),
      cpu_time_ms: phases.map(|report| report.cpu_time),
      gpu_time_ms: phases.and_then(|report| report.gpu_time),
      gpu_time_absent: phases
        .filter(|report| report.gpu_time.is_none())
        .map(|_| Self::NO_GPU_TIME),
      groups: has(GameFrameSection::Groups).map(|report| report.groups.as_slice()),
      is_gpu_timed: passes.map(|report| report.is_gpu_timed),
      passes: passes.map(|report| report.passes.as_slice()),
      width_px: sizes.map(|report| report.width),
      height_px: sizes.map(|report| report.height),
      render_width_px: sizes.map(|report| report.render_width),
      render_height_px: sizes.map(|report| report.render_height),
      output_width_px: sizes.map(|report| report.output_width),
      output_height_px: sizes.map(|report| report.output_height),
      antialiasing: sizes.map(|report| report.antialiasing),
      is_ray_reconstructed: sizes.map(|report| report.is_ray_reconstructed),
      dlss: sizes.map(|report| report.dlss),
      ray_reconstruction: sizes.map(|report| report.ray_reconstruction),
      has_ray_queries: sizes.map(|report| report.has_ray_queries),
      backend: sizes.map(|report| report.backend),
      adapter: sizes.map(|report| report.adapter.as_str()),
      static_draws: counts.map(|report| &report.static_draws),
      lights: counts.map(|report| &report.lights),
      particles: counts.map(|report| &report.particles),
      drawables: counts.map(|report| report.drawables.as_slice()),
      sector_time_ms: counts.map(|report| report.sector_time),
      memory: memory.map(|report| &report.memory),
      process_committed_bytes: memory.and(process).map(|process| process.committed),
      process_working_set_bytes: memory.and(process).and_then(|process| process.working_set),
      graph: graph.and_then(|report| report.graph.as_deref()),
      graph_absent: graph.filter(|report| report.graph.is_none()).map(|_| Self::NO_GRAPH),
    }
  }
}
