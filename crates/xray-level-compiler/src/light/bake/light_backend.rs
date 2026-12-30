use xray_level::LevelLightRole;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};

use crate::light::gpu::light_gpu::LightGpu;
use crate::light::implicit::implicit_lighter::ImplicitLighter;
use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::lit::light_chart_lighter::LightChartLighter;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_point::LightPoint;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::ray::ray_device::RayDevice;
use crate::ray::ray_trace_device::RayTraceDevice;
use crate::ray::ray_tracing::RayTracing;

/// Lights points of the lightmaps, the implicit maps and the placements' vertices through the level's ray model.
///
/// The CPU lights runs of points on its threads, first testing each light against the face that last stopped it. A GPU
/// (`LightGpu`) lights points in batches. A backend works only with the lighter it was started from.
pub(crate) struct LightBackend {
  device: RayDevice<LightGpu>,
}

impl LightBackend {
  /// Progress label of lighting the lightmap charts.
  pub(crate) const PROGRESS_CHARTS: &'static str = "lightmap charts";

  /// Starts the backend of `tracing` with `lighter`'s ray scene, falling back to the CPU under `Auto` when the GPU does
  /// not start.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend when no GPU traces rays, or the GPU refuses the ray model or the light
  /// shader.
  pub(crate) fn start(tracing: &RayTracing, lighter: &LightChartLighter<'_>) -> XrfResult<Self> {
    let what: &str = "the light step's shadow rays";

    Ok(Self {
      device: RayDevice::start(tracing, lighter.rays, what, |scene| {
        LightGpu::new(scene, lighter.lights)
      })?,
    })
  }

  /// Returns the tracing device, for reports.
  pub(crate) fn get_traced_on(&self) -> &RayTraceDevice {
    self.device.get_traced_on()
  }

  /// Returns every chart lit and bordered, counting each to `job`; `lighter` must be the one the backend was started
  /// with.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or the job is cancelled.
  pub(crate) fn light_charts(
    &self,
    lighter: &LightChartLighter<'_>,
    charts: &[LightChart],
    job: &JobHandle,
  ) -> XrfResult<Vec<LitChart>> {
    let scope: JobScope = job.enter(Self::PROGRESS_CHARTS, Some(charts.len() as u64));

    if let Some(gpu) = self.device.get_gpu() {
      return gpu.light_charts(lighter, charts, job, &scope);
    }

    charts
      .par_iter()
      .map(|chart| {
        job.check_cancelled()?;

        let lit: LitChart = lighter.light(chart);

        scope.advance();

        Ok(lit)
      })
      .collect()
  }

  /// Returns the implicit map of texture `name` ([`ImplicitLighter::light`]); `implicit` must hold the lighter the
  /// backend was started with.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or the job is cancelled.
  pub(crate) fn light_implicit(
    &self,
    implicit: &ImplicitLighter<'_>,
    name: String,
    base: Vec<[u8; 4]>,
    width: u32,
    height: u32,
    faces: &[u32],
  ) -> XrfResult<ImplicitMap> {
    if let Some(gpu) = self.device.get_gpu() {
      return implicit.light_on_gpu(gpu, name, base, width, height, faces);
    }

    implicit.light(name, base, width, height, faces)
  }

  /// Returns the light of each of `samples` from every light, in order, skipping no face of the ray model.
  ///
  /// `lighter` must be the one the backend was started with.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_samples(
    &self,
    lighter: &LightChartLighter<'_>,
    samples: &[LightSamplePoint],
  ) -> XrfResult<Vec<LightColor>> {
    if let Some(gpu) = self.device.get_gpu() {
      return gpu.light_samples(samples);
    }

    Ok(LightPoint::LEVEL.light_all(
      samples,
      lighter.lights,
      &LevelLightRole::ALL,
      lighter.rays.tracer,
      |hit| lighter.rays.shadows.get_opacity(hit),
    ))
  }
}
