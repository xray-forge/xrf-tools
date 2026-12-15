use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_level::LevelLightRole;

use crate::light::implicit::implicit_lighter::ImplicitLighter;
use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::lit::light_chart_lighter::LightChartLighter;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_point::LightPoint;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::ray::ray_device::RayDevice;
use crate::ray::ray_tracing::RayTracing;

/// What lights the light step's points through the level's ray model, for the lightmaps, the implicit maps and the
/// placements' vertices: the CPU, a run of points on each thread, every light first tested against the face that last
/// stopped it; or a GPU (`LightGpu`, with the `gpu` feature), points in batches. Started from a lighter's own ray scene
/// and lights, it lights with that lighter alone.
pub(crate) struct LightBackend {
  #[cfg(feature = "gpu")]
  gpu: Option<crate::light::gpu::light_gpu::LightGpu>,
}

impl LightBackend {
  /// What a job reports the lightmaps under: the charts lit.
  pub(crate) const PROGRESS_CHARTS: &'static str = "lightmap charts";

  /// The backend `tracing` names, started with `lighter`'s ray scene where it traces on a GPU; `Auto` on the CPU where
  /// the GPU does not start.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where this build has none, no GPU traces rays, or the GPU refuses the ray
  /// model or the light shader.
  pub(crate) fn start(tracing: &RayTracing<'_>, lighter: &LightChartLighter<'_>) -> XrfResult<Self> {
    let what: &str = "the light step's shadow rays";

    #[cfg(feature = "gpu")]
    {
      Ok(Self {
        gpu: RayDevice::start_gpu(tracing, lighter.rays, what, |scene| {
          crate::light::gpu::light_gpu::LightGpu::new(scene, lighter.lights)
        })?,
      })
    }

    #[cfg(not(feature = "gpu"))]
    {
      RayDevice::start(tracing, lighter.rays, what)?;

      Ok(Self {})
    }
  }

  /// The name of the GPU lighting, none for the CPU.
  pub(crate) fn get_name(&self) -> Option<String> {
    #[cfg(feature = "gpu")]
    {
      self.gpu.as_ref().map(|gpu| gpu.get_name().to_owned())
    }

    #[cfg(not(feature = "gpu"))]
    {
      None
    }
  }

  /// Every one of `charts` lit and bordered by `lighter`, the one the backend was started with, each counted to `job`
  /// as it is done.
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

    #[cfg(feature = "gpu")]
    if let Some(gpu) = &self.gpu {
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

  /// The implicit map of texture `name` by `implicit` ([`ImplicitLighter::light`]), whose lighter is the one the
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
    #[cfg(feature = "gpu")]
    if let Some(gpu) = &self.gpu {
      return implicit.light_on_gpu(gpu, name, base, width, height, faces);
    }

    implicit.light(name, base, width, height, faces)
  }

  /// Each of `samples`' light from every light of `lighter`, the one the backend was started with, in their order:
  /// points lying on no face of the ray model, such as a placement's vertex samples.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_samples(
    &self,
    lighter: &LightChartLighter<'_>,
    samples: &[LightSamplePoint],
  ) -> XrfResult<Vec<LightColor>> {
    #[cfg(feature = "gpu")]
    if let Some(gpu) = &self.gpu {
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
