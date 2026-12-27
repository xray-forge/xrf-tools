use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  RenderAppliedFog, RenderAppliedLighting, RenderAppliedReport, RenderFrameReport, RenderGraphReport,
  RenderLightScales, RenderLighting, RenderMemoryReport, RenderPassCost, RenderRect, RenderSceneId,
};
use xrf_renderer_core::{ExecutedGroup, GraphOwner, GraphPassTime};

use super::RenderViewport;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_summary::FrameSummary;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::scene::level::level_scene::LevelScene;
use crate::view::scene_view::SceneView;
use crate::view::view_id::ViewId;
use crate::view::view_reports::ViewReports;
use crate::viewport::reported_graph::ReportedGraph;
use crate::viewport::reported_reflex::ReportedReflex;

impl RenderViewport {
  /// Counts a presented frame for the next report: its `interval`, render thread time (`cpu`), latest GPU span, phases
  /// and encode groups.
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

  /// Notes whether the picture is covered in the next counted frame, presented at `now`.
  pub(crate) fn follow_cover(&mut self, is_covered: bool, now: Instant) {
    self.statistics.follow_cover(is_covered, now);
  }

  /// Records the state of NVIDIA Reflex for the next report.
  pub(crate) fn note_reflex(&mut self, reflex: ReportedReflex) {
    self.reflex = reflex;
  }

  /// Returns whether the next report is due.
  pub(crate) fn is_report_due(&self, now: Instant) -> bool {
    self.statistics.is_due(now)
  }

  /// Sends the report of the frames since the last one, if due, from the renderer's `memory` totals, the `scenes` and
  /// the frame graph's figures ([`ReportedGraph`]).
  pub(crate) fn report(
    &mut self,
    now: Instant,
    memory: Option<&RenderMemoryReport>,
    scenes: &mut HashMap<RenderSceneId, LevelScene>,
    ReportedGraph {
      timer,
      composition,
      graph,
      late_pipelines,
    }: ReportedGraph<'_>,
  ) {
    let Some(summary) = self.statistics.take(now) else {
      return;
    };
    let shown: Option<(&mut LevelScene, &mut SceneView)> = self
      .shown
      .as_mut()
      .and_then(|shown| Some((scenes.get_mut(&shown.scene)?, &mut *shown.view)));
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
    let owner: GraphOwner = ViewId::Own(self.id).get_graph_owner();
    let mut times: Vec<GraphPassTime> = timer.take(owner);

    // The capture's pass times are not part of the viewport's own frame, so they are taken and dropped.
    timer.take(ViewId::Capture(self.id).get_graph_owner());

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
      is_covered,
      cpu_time,
      cpu_times,
      gpu_time,
      gpu_times,
      render_latency,
      phases,
      groups,
    } = summary;
    let rect: RenderRect = self.layout.as_ref().map(|layout| layout.rect).unwrap_or_default();
    // The applied settings are sent only while a view is shown.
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
      is_covered,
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
      late_pipelines,
      static_draws,
      lights,
      particles,
      drawables,
      sector_time,
      graph: graph.map(|graph| Box::new(RenderGraphReport::of(graph, owner))),
      memory: memory.cloned().unwrap_or_default(),
      meter,
      job: self.get_job(),
    };

    self.page.tell_frame(report);

    if is_shown {
      self.publish_applied(applied);
    }
  }

  /// Sends the page the `applied` settings of its frames, with the weather's light added.
  fn publish_applied(&mut self, mut applied: RenderAppliedReport) {
    if self.options.asset.lighting.is_none() {
      applied.lighting = Some(Self::get_applied_lighting(
        &self.world.lighting,
        &self.options.features.light_scales,
      ));
    }

    self.page.tell_applied(applied);
  }

  /// Returns the lighting values that `lighting` gives the passes.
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
