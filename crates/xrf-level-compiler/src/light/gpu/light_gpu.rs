use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_math::glam::Vec3;

use crate::compile::compile_pipeline::CompilePipeline;
use crate::light::gpu::light_gpu_batch::LightGpuBatch;
use crate::light::gpu::light_gpu_cluster::LightGpuCluster;
use crate::light::gpu::light_gpu_evaluator::LightGpuEvaluator;
use crate::light::gpu::light_gpu_point::LightGpuPoint;
use crate::light::lightmap::chart::light_chart::LightChart;
use crate::light::lightmap::chart::light_texel_point::LightTexelPoint;
use crate::light::lightmap::lit::light_chart_lighter::LightChartLighter;
use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::lightmap::lit::lit_chart_next::LitChartNext;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_roles::LightRoles;
use crate::light::source::light_sources::LightSources;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// Lights points of the lightmaps, the implicit maps and the placements on a GPU by xrLC's rules.
///
/// The CPU finds the lights reaching each cluster of points. The GPU traces the shadow rays and sums each point's light
/// ([`LightGpuEvaluator`]), in dispatch-sized batches.
///
/// A face counts only when the CPU's test meets it too, so the light differs from the CPU's only by the last bit of the
/// GPU's arithmetic. On a level of trees that moves one point in a few hundred by a few steps, which settling a chart
/// can carry further.
pub(crate) struct LightGpu {
  evaluator: LightGpuEvaluator,
  /// Lights the evaluator holds.
  lights: LightSources,
}

impl LightGpu {
  /// Margin in metres added to a cluster's sphere when selecting its lights.
  ///
  /// It is far above the rounding of level coordinates, so a light reaching a point at the edge is kept.
  const REACH_MARGIN: f32 = 0.01;

  /// Samples at which a chunk of charts is full.
  const CHUNK_POINTS: usize = 1 << 21;

  /// Creates a lighter of `lights` over `scene`.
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

  /// Returns every chart lit and bordered as by [`LightChartLighter::light`], counting each to `scope`.
  ///
  /// A few chunks of charts are lit at once ([`CompilePipeline`]).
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
    let chunks: Vec<&[LightChart]> = Self::get_chunks(charts, lighter.scene.jitter_samples.max(1) as usize);
    let lit: Vec<Vec<LitChart>> = CompilePipeline::run(chunks.len(), |chunk| {
      job.check_cancelled()?;

      let lit: Vec<LitChart> = self.light_chunk(lighter, chunks[chunk])?;

      scope.advance_by(lit.len() as u64);

      Ok(lit)
    })?;

    Ok(lit.into_iter().flatten().collect())
  }

  /// Splits `charts` into runs of about [`Self::CHUNK_POINTS`] points at `samples` a texel, each at least one chart.
  fn get_chunks(charts: &[LightChart], samples: usize) -> Vec<&[LightChart]> {
    let mut chunks: Vec<&[LightChart]> = Vec::new();
    let mut rest: &[LightChart] = charts;

    while !rest.is_empty() {
      let mut points: usize = 0;
      let count: usize = rest
        .iter()
        .take_while(|chart| {
          let is_taken: bool = points < Self::CHUNK_POINTS;

          points += (chart.width * chart.height) as usize * samples;

          is_taken
        })
        .count();
      let (chunk, after) = rest.split_at(count);

      chunks.push(chunk);
      rest = after;
    }

    chunks
  }

  /// Lights and borders the charts of `chunk`: all at first size, then those that shrink again at their smaller size.
  fn light_chunk(&self, lighter: &LightChartLighter<'_>, chunk: &[LightChart]) -> XrfResult<Vec<LitChart>> {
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
    let seconds: Vec<LightmapLayer> = self.light_layers(lighter, &relit_charts, &sizes)?;

    xrf_profiler::scope!("charts border");

    // `None` for a chart lit again, whose second layer is bordered below.
    let firsts: Vec<Option<LitChart>> = nexts
      .into_par_iter()
      .map(|next| match next {
        LitChartNext::Lit(done) => Some(done),
        LitChartNext::Bordered(layer) => Some(LightChartLighter::expand(layer)),
        LitChartNext::Relit(..) => None,
      })
      .collect();
    let mut seconds = seconds
      .into_par_iter()
      .map(LightChartLighter::expand)
      .collect::<Vec<LitChart>>()
      .into_iter();

    let mut lit: Vec<LitChart> = Vec::with_capacity(chunk.len());

    for first in firsts {
      lit.push(
        first
          .or_else(|| seconds.next())
          .ok_or_else(|| XrfError::internal("A chart lit again has no second layer"))?,
      );
    }

    Ok(lit)
  }

  /// Returns the layer of each chart, lit at its entry in `sizes`.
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
        .map(|(chart, (width, height))| lighter.scene.get_points(chart, *width, *height))
        .collect()
    };
    let all: Vec<LightGpuPoint> = {
      xrf_profiler::scope!("charts points joined");

      // With millions of points, zeroed memory lets each chart's thread write its own run.
      let mut all: Vec<LightGpuPoint> = bytemuck::zeroed_vec(points.iter().map(Vec::len).sum());
      let mut rest: &mut [LightGpuPoint] = &mut all;
      let mut runs: Vec<&mut [LightGpuPoint]> = Vec::with_capacity(points.len());

      for chart in &points {
        let (run, after) = rest.split_at_mut(chart.len());

        runs.push(run);
        rest = after;
      }

      points.par_iter().zip(runs).for_each(|(chart, run)| {
        for (point, joined) in chart.iter().zip(run) {
          *joined = self.get_point(lighter.ray_faces, point);
        }
      });

      all
    };
    let colors: Vec<LightColor> = self.light_each(&all)?;

    xrf_profiler::scope!("charts assemble");

    let mut rest: &[LightColor] = &colors;
    let runs: Vec<&[LightColor]> = points
      .iter()
      .map(|chart| {
        let (run, after) = rest.split_at(chart.len());

        rest = after;

        run
      })
      .collect();

    Ok(
      points
        .into_par_iter()
        .zip(sizes)
        .zip(runs)
        .map(|((chart, (width, height)), colors)| LightChartLighter::assemble(*width, *height, &chart, colors))
        .collect(),
    )
  }

  /// Returns the light of each of `points` in order, skipping the face it lies on; `ray_faces` maps mesh faces to the
  /// ray model's.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_points(
    &self,
    ray_faces: &[Option<u32>],
    points: &[LightTexelPoint],
  ) -> XrfResult<Vec<LightColor>> {
    let points: Vec<LightGpuPoint> = points
      .par_iter()
      .map(|point| self.get_point(ray_faces, point))
      .collect();

    self.light_each(&points)
  }

  /// Returns the shader's record of `point`, with the skip code of its face.
  fn get_point(&self, ray_faces: &[Option<u32>], point: &LightTexelPoint) -> LightGpuPoint {
    let face: Option<u32> = ray_faces.get(point.face as usize).copied().flatten();

    LightGpuPoint::new(point.point, point.normal, self.evaluator.scene.get_skip(face))
  }

  /// Returns the light of each of `samples` in order, skipping no face.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch.
  pub(crate) fn light_samples(&self, samples: &[LightSamplePoint]) -> XrfResult<Vec<LightColor>> {
    let points: Vec<LightGpuPoint> = samples
      .par_iter()
      .map(|sample| LightGpuPoint::new(sample.point, sample.normal, RayGpuScene::NO_SKIP))
      .collect();

    self.light_each(&points)
  }

  /// Lights `points` in dispatch-sized batches of clusters and returns their light in order.
  fn light_each(&self, points: &[LightGpuPoint]) -> XrfResult<Vec<LightColor>> {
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

  /// Returns the lights reaching the sphere around `cluster`, by index in the evaluator's buffer of all roles.
  ///
  /// Neighbouring points lie close together, so their sphere is small.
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
