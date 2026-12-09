use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_core::{ExecutedGroup, GraphPassTime};

use super::RenderViewport;
use crate::contract::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::contract::report::applied::render_applied_fog::RenderAppliedFog;
use crate::contract::report::applied::render_applied_lighting::RenderAppliedLighting;
use crate::contract::report::applied::render_applied_report::RenderAppliedReport;
use crate::contract::report::frame::render_frame_report::RenderFrameReport;
use crate::contract::report::frame::render_memory_report::RenderMemoryReport;
use crate::contract::report::frame::render_pass_cost::RenderPassCost;
use crate::contract::report::graph::render_graph_report::RenderGraphReport;
use crate::contract::viewport::render_rect::RenderRect;
use crate::frame::readback::gpu_memory::GpuMemory;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_summary::FrameSummary;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::view::scene_view::SceneView;
use crate::scene::level::view::view_reports::ViewReports;
use crate::viewport::reported_graph::ReportedGraph;
use crate::viewport::reported_reflex::ReportedReflex;

impl RenderViewport {
  /// Counts a frame presented and notes it for the next report: its `interval`, its time on the render thread (`cpu`),
  /// the GPU's latest span read back, phases and encode groups.
  pub(crate) fn count_frame(
    &mut self,
    interval: Duration,
    cpu: Duration,
    span: Option<FrameSpan>,
    phases: &FramePhases,
    groups: &[ExecutedGroup],
  ) {
    self.frame += 1;
    self.statistics.record(interval, cpu, span, phases, groups);
  }

  /// Notes what NVIDIA Reflex is doing, which the next report states.
  pub(crate) fn note_reflex(&mut self, reflex: ReportedReflex) {
    self.reflex = reflex;
  }

  /// Whether its next report is due.
  pub(crate) fn is_report_due(&self, now: Instant) -> bool {
    self.statistics.is_due(now)
  }

  /// Reports the frames since the last report, once one is due: `allocator` what the GPU allocator and the GPU's own
  /// memory hold, `scenes` every scene, its own among them, `timer` what the frames' passes cost, its own taken from
  /// it, `composition` what the windows' own passes cost this report round, and `graph` what the frame graph made of
  /// the latest described frame.
  pub(crate) fn report(
    &mut self,
    now: Instant,
    allocator: Option<&GpuMemory>,
    scenes: &mut HashMap<RenderSceneId, LevelScene>,
    ReportedGraph {
      timer,
      composition,
      graph,
    }: ReportedGraph<'_>,
  ) {
    let Some(summary) = self.statistics.take(now) else {
      return;
    };
    let shown: Option<(&mut LevelScene, &mut SceneView)> = self
      .shown
      .as_mut()
      .and_then(|shown| Some((scenes.get_mut(&shown.scene)?, &mut shown.view)));
    let (reports, sector_time): (Option<ViewReports>, f32) = match shown {
      Some((scene, view)) => {
        let is_driving: bool = scene.get_driver() == Some(self.id);

        (
          Some(view.take_reports(scene, &self.options, is_driving)),
          scene.get_sector_time(),
        )
      }
      None => (None, 0.0),
    };
    let mut times: Vec<GraphPassTime> = timer.take(self.get_graph_owner());

    times.extend_from_slice(composition);

    let is_gpu_timed: bool = timer.is_timing();
    let passes: Vec<RenderPassCost> = times
      .into_iter()
      .map(|time| RenderPassCost {
        name: time.name,
        gpu_time: time.gpu_time,
      })
      .collect();
    let FrameSummary {
      frames_per_second,
      frame_time,
      frame_time_max,
      frame_times,
      cpu_time,
      cpu_times,
      gpu_time,
      gpu_times,
      render_latency,
      phases,
      groups,
    } = summary;
    let rect: RenderRect = self.layout.as_ref().map(|layout| layout.rect).unwrap_or_default();
    // What its frames are drawn with is told the page only while a view is shown.
    let is_shown: bool = reports.is_some();
    let ViewReports {
      static_draws,
      lights,
      particles,
      drawables,
      meter,
      render_size,
      output_size,
      antialiasing,
      is_ray_reconstructed,
      applied,
    } = reports.unwrap_or_default();
    let (render_width, render_height): (u32, u32) = render_size.unwrap_or((rect.width, rect.height));
    let (output_width, output_height): (u32, u32) = output_size.unwrap_or((rect.width, rect.height));
    let report: RenderFrameReport = RenderFrameReport {
      frames_per_second,
      frame_time,
      frame_time_max,
      frame_times,
      cpu_time,
      cpu_times,
      gpu_time,
      gpu_times,
      render_latency,
      is_reflex: self.reflex.is_pacing,
      reflex_latency: self.reflex.latency,
      phases,
      groups,
      width: rect.width,
      height: rect.height,
      render_width,
      render_height,
      output_width,
      output_height,
      antialiasing,
      is_ray_reconstructed,
      is_gpu_timed,
      passes,
      static_draws,
      lights,
      particles,
      drawables,
      sector_time,
      graph: graph.map(|graph| Box::new(RenderGraphReport::of(graph, self.get_graph_owner()))),
      memory: RenderMemoryReport::of(allocator),
      meter,
      job: self.get_job(),
    };

    self.page.tell_frame(report);

    if is_shown {
      self.publish_applied(applied);
    }
  }

  /// Tells the page what its frames are drawn with (`applied`, the weather's light added here).
  fn publish_applied(&mut self, mut applied: RenderAppliedReport) {
    if self.options.asset.lighting.is_none() {
      applied.lighting = Some(Self::get_applied_lighting(
        &self.world.lighting,
        &self.options.features.light_scales,
      ));
    }

    self.page.tell_applied(applied);
  }

  /// What `lighting` lights a scene with, as the passes bind it.
  fn get_applied_lighting(lighting: &RenderLighting, scales: &RenderLightScales) -> RenderAppliedLighting {
    RenderAppliedLighting {
      sun_direction: lighting.get_sun_direction().to_array(),
      sun_color: lighting.get_sun_color(scales).to_array(),
      ambient: lighting.get_ambient(scales).to_array(),
      hemisphere: lighting.get_environment(scales).to_array(),
      fog: lighting.fog.as_ref().map(|fog| RenderAppliedFog {
        color: fog.color.to_array(),
        distance: fog.get_total_distance(),
        density: fog.density,
      }),
      rain_density: lighting.rain.as_ref().map_or(0.0, |rain| rain.density),
      tree_sway: lighting.trees.as_ref().map_or(0.0, |trees| trees.amplitude),
      water_intensity: lighting.water_intensity,
    }
  }
}
