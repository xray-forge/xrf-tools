use std::sync::{Mutex, MutexGuard};

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope, parallel};

use crate::ai::cover::ai_cover_node::AiCoverNode;
use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::trace::ai_cover_query::AiCoverQuery;
use crate::ai::cover::trace::gpu::ai_cover_gpu_batch::AiCoverGpuBatch;
use crate::ai::cover::trace::gpu::ai_cover_gpu_tracer::AiCoverGpuTracer;
use crate::compile::compile_pipeline::CompilePipeline;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// The corner nodes' rays traced on a started GPU by xrAI's rules, answered as the CPU's pass answers them: the CPU's
/// threads find each node's targets and aim at them, the GPU traces ([`AiCoverGpuTracer`]), and the CPU sums the covers
/// in its own pass's order.
pub(crate) struct AiCoverGpu {
  tracer: AiCoverGpuTracer,
  /// Batches none is using, each with its memory; as many as were ever traced at once.
  idle: Mutex<Vec<AiCoverGpuBatch>>,
}

impl AiCoverGpu {
  /// Corner nodes traced together.
  const BATCH_NODES: usize = 256;

  /// What traces through `scene`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses the cover shader.
  pub(crate) fn new(scene: RayGpuScene) -> XrfResult<Self> {
    Ok(Self {
      tracer: AiCoverGpuTracer::new(scene)?,
      idle: Mutex::new(Vec::new()),
    })
  }

  /// The name of the GPU tracing.
  pub(crate) fn get_name(&self) -> &str {
    self.tracer.scene.get_name()
  }

  /// Every corner node's covers, in the order `corners` lists them, batch by batch, a few at once
  /// ([`CompilePipeline`]), each counted to `scope`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or the job is cancelled.
  pub(crate) fn trace_corners(
    &self,
    nodes: &[AiCoverNode],
    corners: &[u32],
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<AiNodeCovers>> {
    // One flood's marks a thread, kept across batches: a node count's worth is too large to make again each time.
    let queries: Vec<Mutex<AiCoverQuery>> = (0..parallel::current_num_threads())
      .map(|_| Mutex::new(AiCoverQuery::new(nodes.len())))
      .collect();
    let batches: Vec<&[u32]> = corners.chunks(Self::BATCH_NODES).collect();
    let covers: Vec<Vec<AiNodeCovers>> = CompilePipeline::run(batches.len(), |index| {
      job.check_cancelled()?;

      let corners: &[u32] = batches[index];
      let targets: Vec<Vec<u32>> = Self::find_targets(nodes, corners, &queries)?;
      let mut batch: AiCoverGpuBatch = self.lock_idle()?.pop().unwrap_or_default();

      batch.fill(nodes, corners, &targets);

      let covers: Vec<AiNodeCovers> = self.tracer.trace(&mut batch)?;

      self.lock_idle()?.push(batch);
      scope.advance_by(corners.len() as u64);

      Ok(covers)
    })?;

    Ok(covers.into_iter().flatten().collect())
  }

  /// The nodes each of `corners` traces to, itself left out, in the flood's order.
  fn find_targets(nodes: &[AiCoverNode], corners: &[u32], queries: &[Mutex<AiCoverQuery>]) -> XrfResult<Vec<Vec<u32>>> {
    xrf_profiler::scope!("cover targets");

    corners
      .par_iter()
      .map(|corner| {
        let mut query = queries[parallel::current_thread_index().unwrap_or(0) % queries.len()]
          .lock()
          .map_err(|_| XrfError::internal("An AI-map flood failed while holding its marks"))?;

        query.perform(nodes, *corner);

        Ok(query.list.iter().copied().filter(|other| other != corner).collect())
      })
      .collect()
  }

  /// The idle batches, locked only to take or give back one.
  fn lock_idle(&self) -> XrfResult<MutexGuard<'_, Vec<AiCoverGpuBatch>>> {
    self
      .idle
      .lock()
      .map_err(|_| XrfError::internal("A cover batch failed while taking its buffers"))
  }
}
