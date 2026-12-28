use serde::Serialize;
use xrf_game_presentation::{
  GameFramePhasesReading, GameFrameTimesSummary, GameGpuMemoryReading, GameGroupCostReading, GameHitchCounts,
  GameParticlesReading, GamePassCostReading,
};
use xrf_process::ProcessMemory;
use xrf_renderer_contract::{
  RenderAntialiasing, RenderBackend, RenderDeviceReport, RenderDlssAvailability, RenderDrawableReport,
  RenderFrameReport, RenderGraphReport, RenderLightsReport, RenderMemoryReport, RenderStaticReport,
};

use crate::read::game_frame_section::GameFrameSection;

/// Graphics panel as agents read it, from the latest frame report and the device.
///
/// Every field is present: null when its section was not requested, or null with a reason when unknown. Every number
/// names its unit or is a count, id or ratio; views name the units for report sections whose renderer names carry none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFrameReading<'a> {
  /// Requested sections, by read name.
  pub(crate) sections: &'a [GameFrameSection],
  /// Reason the frame report's fields are null; null once a frame was reported.
  pub(crate) report_absent: Option<&'static str>,
  /// Frames per second over the report span.
  pub(crate) frames_per_second: Option<f32>,
  /// Mean frame time over the report span.
  pub(crate) frame_time_ms: Option<f32>,
  /// Slowest frame time over the report span.
  pub(crate) frame_time_max_ms: Option<f32>,
  /// `times`: frame time summary over the requested seconds.
  pub(crate) frame_times: Option<GameFrameTimesSummary>,
  /// Reason `frame_times` is null: no frame was reported in the requested seconds.
  pub(crate) frame_times_absent: Option<&'static str>,
  /// `times`: number of slow frames since the start, outside loads, by what held them.
  pub(crate) hitches: Option<GameHitchCounts>,
  /// `intervals`: present intervals over the requested seconds, oldest first, of the frames `times` sums.
  pub(crate) frame_intervals_ms: Option<Vec<f32>>,
  /// Reason `frame_intervals_ms` is null: no frame was reported in the requested seconds.
  pub(crate) frame_intervals_absent: Option<&'static str>,
  /// `phases`: render thread phases.
  pub(crate) phases: Option<GameFramePhasesReading>,
  /// `phases`: render thread CPU time per frame.
  pub(crate) cpu_time_ms: Option<f32>,
  /// `phases`: GPU time per frame.
  pub(crate) gpu_time_ms: Option<f32>,
  /// Reason `gpu_time_ms` is null: the GPU does not time frames here.
  pub(crate) gpu_time_absent: Option<&'static str>,
  /// `phases`: render latency, from a frame's camera read to the GPU finishing it or its hold's end, without
  /// its present and scanout.
  pub(crate) render_latency_ms: Option<f32>,
  /// Reason `render_latency_ms` is null: the GPU's clock cannot be placed on the CPU's here.
  pub(crate) render_latency_absent: Option<&'static str>,
  /// `phases`: whether NVIDIA Reflex paces the frames.
  pub(crate) is_reflex: Option<bool>,
  /// `phases`: NVIDIA's game-to-render latency from the driver's report, from a frame's simulation start to the GPU
  /// finishing it.
  pub(crate) reflex_latency_ms: Option<f32>,
  /// Reason `reflex_latency_ms` is null: Reflex does not pace the frames, or the driver has no whole frame yet.
  pub(crate) reflex_latency_absent: Option<&'static str>,
  /// `groups`: cost per encode group, in recording order.
  pub(crate) groups: Option<Vec<GameGroupCostReading<'a>>>,
  /// `passes`: whether passes are GPU-timed.
  pub(crate) is_gpu_timed: Option<bool>,
  /// `passes`: cost per pass while timed.
  pub(crate) passes: Option<Vec<GamePassCostReading<'a>>>,
  /// `sizes`: window width.
  pub(crate) width_px: Option<u32>,
  /// `sizes`: window height.
  pub(crate) height_px: Option<u32>,
  /// `sizes`: render width.
  pub(crate) render_width_px: Option<u32>,
  /// `sizes`: render height.
  pub(crate) render_height_px: Option<u32>,
  /// `sizes`: output width after resolve.
  pub(crate) output_width_px: Option<u32>,
  /// `sizes`: output height after resolve.
  pub(crate) output_height_px: Option<u32>,
  /// `sizes`: antialiasing method.
  pub(crate) antialiasing: Option<RenderAntialiasing>,
  /// `sizes`: whether DLSS ray reconstruction is on.
  pub(crate) is_ray_reconstructed: Option<bool>,
  /// `sizes`: DLSS availability.
  pub(crate) dlss: Option<RenderDlssAvailability>,
  /// `sizes`: DLSS ray reconstruction availability.
  pub(crate) ray_reconstruction: Option<RenderDlssAvailability>,
  /// `sizes`: whether the GPU supports ray queries.
  pub(crate) has_ray_queries: Option<bool>,
  /// `sizes`: graphics API.
  pub(crate) backend: Option<RenderBackend>,
  /// `sizes`: GPU name.
  pub(crate) adapter: Option<&'a str>,
  /// `counts`: level static draws against capacity.
  pub(crate) static_draws: Option<&'a RenderStaticReport>,
  /// `counts`: level lights against capacity.
  pub(crate) lights: Option<&'a RenderLightsReport>,
  /// `counts`: level particles against capacity.
  pub(crate) particles: Option<GameParticlesReading>,
  /// `counts`: other drawables against capacity.
  pub(crate) drawables: Option<&'a [RenderDrawableReport]>,
  /// `counts`: sector search time per frame.
  pub(crate) sector_time_ms: Option<f32>,
  /// `memory`: renderer GPU memory by section.
  pub(crate) memory: Option<GameGpuMemoryReading<'a>>,
  /// `memory`: private commit of the process in bytes, or its physical footprint on macOS; null when it could not be
  /// read.
  pub(crate) process_committed_bytes: Option<u64>,
  /// `memory`: private working set of the process in bytes; null when it could not be read.
  pub(crate) process_working_set_bytes: Option<u64>,
  /// `graph`: frame graph report of the latest frame.
  pub(crate) graph: Option<&'a RenderGraphReport>,
  /// Reason `graph` is null: the frame graph has drawn no frame yet.
  pub(crate) graph_absent: Option<&'static str>,
}

impl<'a> GameFrameReading<'a> {
  /// Reason a reading has no fields before the first report.
  pub(crate) const NO_FRAME: &'static str = "no frame reported yet";

  /// Reason requested frame times or intervals are null.
  const NO_TIMES: &'static str = "no frame was reported in the seconds asked";

  /// Reason the requested GPU time is null.
  const NO_GPU_TIME: &'static str = "the GPU does not time frames here";

  /// Reason the requested render latency is null.
  const NO_RENDER_LATENCY: &'static str = "the GPU's clock cannot be placed on the CPU's here";

  /// Reason the requested Reflex latency is null.
  const NO_REFLEX_LATENCY: &'static str =
    "NVIDIA Reflex does not pace the frames, or the driver has no whole frame yet";

  /// Reason the requested graph is null.
  const NO_GRAPH: &'static str = "the frame graph has drawn no frame yet";

  /// Creates the reading of `sections` from `report`, which is absent before the first frame.
  ///
  /// `frame_times` are the present intervals over the requested seconds, oldest first; they are summarized and listed.
  pub(crate) fn of(
    report: Option<&'a RenderFrameReport>,
    frame_times: Vec<f32>,
    process: Option<ProcessMemory>,
    sections: &'a [GameFrameSection],
  ) -> Self {
    let has = |section: GameFrameSection| report.filter(|_| sections.contains(&section));
    let times: bool = has(GameFrameSection::Times).is_some();
    let intervals: bool = has(GameFrameSection::Intervals).is_some();
    let phases: Option<&RenderFrameReport> = has(GameFrameSection::Phases);
    let passes: Option<&RenderFrameReport> = has(GameFrameSection::Passes);
    let sizes: Option<&RenderFrameReport> = has(GameFrameSection::Sizes);
    let counts: Option<&RenderFrameReport> = has(GameFrameSection::Counts);
    let memory: Option<&RenderFrameReport> = has(GameFrameSection::Memory);
    let graph: Option<&RenderFrameReport> = has(GameFrameSection::Graph);
    let is_timed: bool = !frame_times.is_empty();
    let summary: Option<GameFrameTimesSummary> =
      times.then(|| GameFrameTimesSummary::of(frame_times.clone())).flatten();

    Self {
      sections,
      report_absent: report.is_none().then_some(Self::NO_FRAME),
      frames_per_second: report.map(|report| report.frames_per_second),
      frame_time_ms: report.map(|report| report.frame_time),
      frame_time_max_ms: report.map(|report| report.frame_time_max),
      frame_times_absent: (times && !is_timed).then_some(Self::NO_TIMES),
      frame_times: summary,
      hitches: None,
      frame_intervals_absent: (intervals && !is_timed).then_some(Self::NO_TIMES),
      frame_intervals_ms: (intervals && is_timed).then_some(frame_times),
      phases: phases.map(|report| GameFramePhasesReading::of(&report.phases)),
      cpu_time_ms: phases.map(|report| report.cpu_time),
      gpu_time_ms: phases.and_then(|report| report.gpu_time),
      gpu_time_absent: phases
        .filter(|report| report.gpu_time.is_none())
        .map(|_| Self::NO_GPU_TIME),
      render_latency_ms: phases.and_then(|report| report.render_latency),
      render_latency_absent: phases
        .filter(|report| report.render_latency.is_none())
        .map(|_| Self::NO_RENDER_LATENCY),
      is_reflex: phases.map(|report| report.is_reflex),
      reflex_latency_ms: phases.and_then(|report| report.reflex_latency),
      reflex_latency_absent: phases
        .filter(|report| report.reflex_latency.is_none())
        .map(|_| Self::NO_REFLEX_LATENCY),
      groups: has(GameFrameSection::Groups).map(|report| report.groups.iter().map(GameGroupCostReading::of).collect()),
      is_gpu_timed: passes.map(|report| report.is_gpu_timed),
      passes: passes.map(|report| report.passes.iter().map(GamePassCostReading::of).collect()),
      width_px: sizes.map(|report| report.width),
      height_px: sizes.map(|report| report.height),
      render_width_px: sizes.map(|report| report.render_width),
      render_height_px: sizes.map(|report| report.render_height),
      output_width_px: sizes.map(|report| report.output_width),
      output_height_px: sizes.map(|report| report.output_height),
      antialiasing: sizes.map(|report| report.antialiasing),
      is_ray_reconstructed: sizes.map(|report| report.is_ray_reconstructed),
      dlss: None,
      ray_reconstruction: None,
      has_ray_queries: None,
      backend: None,
      adapter: None,
      static_draws: counts.map(|report| &report.static_draws),
      lights: counts.map(|report| &report.lights),
      particles: counts.map(|report| GameParticlesReading::of(&report.particles)),
      drawables: counts.map(|report| report.drawables.as_slice()),
      sector_time_ms: counts.map(|report| report.sector_time),
      memory: memory.map(|report| GameGpuMemoryReading::of(&report.memory)),
      process_committed_bytes: memory.and(process).map(|process| process.committed),
      process_working_set_bytes: memory.and(process).and_then(|process| process.private_working_set),
      graph: graph.and_then(|report| report.graph.as_deref()),
      graph_absent: graph.filter(|report| report.graph.is_none()).map(|_| Self::NO_GRAPH),
    }
  }

  /// Adds `device`'s GPU and its capabilities to a requested `sizes` section, which stay null while no GPU is started.
  pub(crate) fn with_device(self, device: Option<&'a RenderDeviceReport>) -> Self {
    let device: Option<&RenderDeviceReport> = device.filter(|_| self.sections.contains(&GameFrameSection::Sizes));

    Self {
      dlss: device.map(|device| device.dlss),
      ray_reconstruction: device.map(|device| device.ray_reconstruction),
      has_ray_queries: device.map(|device| device.has_ray_queries),
      backend: device.map(|device| device.backend),
      adapter: device.map(|device| device.adapter.as_str()),
      ..self
    }
  }

  /// Adds the slow frames counted so far to a requested `times` section.
  pub(crate) fn with_hitches(self, hitches: GameHitchCounts) -> Self {
    Self {
      hitches: self.sections.contains(&GameFrameSection::Times).then_some(hitches),
      ..self
    }
  }

  /// Replaces the frame report's memory totals with `memory`, the renderer's full walk, when the `memory` section was
  /// requested and a report came.
  pub(crate) fn with_memory(self, memory: Option<&'a RenderMemoryReport>) -> Self {
    match memory.filter(|_| self.memory.is_some()) {
      Some(memory) => Self {
        memory: Some(GameGpuMemoryReading::of(memory)),
        ..self
      },
      None => self,
    }
  }
}
