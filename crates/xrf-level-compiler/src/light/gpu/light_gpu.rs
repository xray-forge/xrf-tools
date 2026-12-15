use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_math::glam::Vec3;

use crate::light::gpu::light_gpu_batch::LightGpuBatch;
use crate::light::gpu::light_gpu_cluster::LightGpuCluster;
use crate::light::gpu::light_gpu_evaluator::LightGpuEvaluator;
use crate::light::gpu::light_gpu_point::LightGpuPoint;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::lit::light_chart_lighter::LightChartLighter;
use crate::light::lightmap::lit::light_texel_point::LightTexelPoint;
use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::lightmap::lit::lit_chart_next::LitChartNext;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_roles::LightRoles;
use crate::light::source::light_sources::LightSources;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// The lightmaps' and implicit maps' points and the placements' vertex samples lit by xrLC's rules on a started GPU.
/// The CPU's threads find the lights reaching each cluster of points; the GPU traces every point's shadow rays and sums
/// its light ([`LightGpuEvaluator`]), in dispatch-sized batches.
///
/// Each face the device meets is retested as the CPU tests it, so a point's light is the CPU's but where the GPU's
/// arithmetic parts in a last bit: one point in a few hundred on a level of trees, a few steps of light, which
/// settling a chart can carry further.
pub(crate) struct LightGpu {
  evaluator: LightGpuEvaluator,
  /// The lights the evaluator holds.
  lights: LightSources,
}

impl LightGpu {
  /// How much wider than its points a cluster's sphere is taken when selecting the lights reaching them, in meters: far
  /// more than a level's coordinate rounding, so a light reaching a point at the edge stays.
  const REACH_MARGIN: f32 = 0.01;

  /// The texel samples a chunk of charts is lit for together at most, each round of a chunk one batch or a few.
  const CHUNK_POINTS: usize = 1 << 21;

  /// What lights by `lights` through `scene`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the light shader.
  pub(crate) fn new(scene: RayGpuScene, lights: &LightSources) -> XrfResult<Self> {
    Ok(Self {
      evaluator: LightGpuEvaluator::new(scene, lights)?,
      lights: lights.clone(),
    })
  }

  /// The name of the GPU lighting.
  pub(crate) fn get_name(&self) -> &str {
    self.evaluator.scene.get_name()
  }

  /// Every chart of `charts` lit and bordered as [`LightChartLighter::light`] lights it, chunk by chunk: each chunk's
  /// charts' points lit together, each chart settled, those shrinking lit again together, each bordered, the chunk
  /// counted to `scope`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or `job` is cancelled.
  pub(crate) fn light_charts(
    &self,
    lighter: &LightChartLighter<'_>,
    charts: &[LightChart],
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<LitChart>> {
    let mut lit: Vec<LitChart> = Vec::with_capacity(charts.len());
    let mut start: usize = 0;

    while start < charts.len() {
      job.check_cancelled()?;

      let mut end: usize = start;
      let mut points: usize = 0;

      while end < charts.len() && (end == start || points < Self::CHUNK_POINTS) {
        points += (charts[end].width * charts[end].height) as usize * lighter.scene.jitter_samples.max(1) as usize;
        end += 1;
      }

      let chunk: &[LightChart] = &charts[start..end];
      let sizes: Vec<(u32, u32)> = chunk.iter().map(|chart| (chart.width, chart.height)).collect();
      let firsts: Vec<_> = self.light_layers(lighter, chunk, &sizes)?;
      let nexts: Vec<LitChartNext> = {
        xrf_profiler::scope!("charts settle");

        firsts.into_par_iter().map(|layer| lighter.settle(layer)).collect()
      };
      let (relit, sizes): (Vec<usize>, Vec<(u32, u32)>) = nexts
        .iter()
        .enumerate()
        .filter_map(|(index, next)| match next {
          LitChartNext::Relit(width, height) => Some((index, (*width, *height))),
          _ => None,
        })
        .unzip();
      let relit_charts: Vec<LightChart> = relit.iter().map(|index| chunk[*index].clone()).collect();
      let mut seconds = self.light_layers(lighter, &relit_charts, &sizes)?.into_iter();

      xrf_profiler::scope!("charts border");

      for next in nexts {
        lit.push(match next {
          LitChartNext::Lit(done) => done,
          LitChartNext::Bordered(layer) => LightChartLighter::expand(layer),
          LitChartNext::Relit(..) => LightChartLighter::expand(
            seconds
              .next()
              .ok_or_else(|| XrfError::internal("A chart lit again has no second layer"))?,
          ),
        });
      }

      scope.advance_by(chunk.len() as u64);
      start = end;
    }

    Ok(lit)
  }

  /// Each of `charts` lit at its size of `sizes`, its points lit together.
  fn light_layers(
    &self,
    lighter: &LightChartLighter<'_>,
    charts: &[LightChart],
    sizes: &[(u32, u32)],
  ) -> XrfResult<Vec<LightmapLayer>> {
    let points: Vec<Vec<LightTexelPoint>> = {
      xrf_profiler::scope!("charts points");

      charts
        .par_iter()
        .zip(sizes)
        .map(|(chart, (width, height))| lighter.get_points(chart, *width, *height))
        .collect()
    };
    let all: Vec<LightTexelPoint> = {
      xrf_profiler::scope!("charts points joined");

      points.iter().flatten().copied().collect()
    };
    let colors: Vec<LightColor> = self.light_points(lighter.ray_faces, &all)?;

    xrf_profiler::scope!("charts assemble");

    let mut offsets: Vec<usize> = Vec::with_capacity(points.len());
    let mut offset: usize = 0;

    for chart in &points {
      offsets.push(offset);
      offset += chart.len();
    }

    Ok(
      points
        .par_iter()
        .zip(sizes)
        .zip(offsets)
        .map(|((chart, (width, height)), offset)| {
          LightChartLighter::assemble(*width, *height, chart, &colors[offset..offset + chart.len()])
        })
        .collect(),
    )
  }

  /// Each of `points`' light, the face it lies on passed (its index in the ray model by `ray_faces`), in their order.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_points(
    &self,
    ray_faces: &[Option<u32>],
    points: &[LightTexelPoint],
  ) -> XrfResult<Vec<LightColor>> {
    self.light_each(
      points
        .par_iter()
        .map(|point| {
          let face: Option<u32> = ray_faces.get(point.face as usize).copied().flatten();

          LightGpuPoint::new(point.point, point.normal, self.evaluator.scene.get_skip(face))
        })
        .collect(),
    )
  }

  /// Each of `samples`' light, in their order, as [`Self::light_points`] lights a point lying on no face of the ray
  /// model.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_samples(&self, samples: &[LightSamplePoint]) -> XrfResult<Vec<LightColor>> {
    self.light_each(
      samples
        .par_iter()
        .map(|sample| LightGpuPoint::new(sample.point, sample.normal, RayGpuScene::NO_SKIP))
        .collect(),
    )
  }

  /// Each of `points`' light, in their order: clustered as they come, each cluster with the lights reaching it, and lit
  /// in dispatch-sized batches.
  fn light_each(&self, points: Vec<LightGpuPoint>) -> XrfResult<Vec<LightColor>> {
    let reaching: Vec<LightRoles<Vec<u32>>> = {
      xrf_profiler::scope!("light clusters");

      points
        .par_chunks(LightGpuCluster::MOST_POINTS)
        .map(|cluster| self.select_reaching(cluster))
        .collect()
    };
    let mut colors: Vec<LightColor> = Vec::with_capacity(points.len());
    let mut batch: LightGpuBatch = LightGpuBatch::starting_at(0);

    for (cluster, reaching) in points.chunks(LightGpuCluster::MOST_POINTS).zip(&reaching) {
      if batch.is_full() {
        self
          .evaluator
          .evaluate(&batch, &points[batch.points.clone()], &mut colors)?;
        batch = LightGpuBatch::starting_at(batch.points.end);
      }

      batch.push(cluster.len(), reaching);
    }

    self
      .evaluator
      .evaluate(&batch, &points[batch.points.clone()], &mut colors)?;

    Ok(colors)
  }

  /// The lights reaching any of `cluster`'s points, each role's by their place among every role's lights in turn. The
  /// points lie close together, on a chart or a few or along a model, so only the lights reaching their sphere give them
  /// light.
  fn select_reaching(&self, cluster: &[LightGpuPoint]) -> LightRoles<Vec<u32>> {
    let (low, high): (Vec3, Vec3) = cluster.iter().map(LightGpuPoint::get_position).fold(
      (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
      |(low, high), position| (low.min(position), high.max(position)),
    );
    let center: Vec3 = (low + high) * 0.5;
    let mut reaching: LightRoles<Vec<u32>> = self
      .lights
      .select_reaching(center, center.distance(high) + Self::REACH_MARGIN);
    let hemi_start: u32 = self.lights.rgb.len() as u32;
    let sun_start: u32 = hemi_start + self.lights.hemi.len() as u32;

    reaching.hemi.iter_mut().for_each(|light| *light += hemi_start);
    reaching.sun.iter_mut().for_each(|light| *light += sun_start);

    reaching
  }
}
