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

/// Traces the corner nodes' rays on a GPU ([`AiCoverGpuTracer`]) for the same covers as the CPU's pass.
///
/// The CPU finds and aims at each node's targets, and sums the covers in its own pass's order.
pub(crate) struct AiCoverGpu {
  tracer: AiCoverGpuTracer,
  /// Batches not in use, kept with their memory; at most as many as were traced at once.
  idle: Mutex<Vec<AiCoverGpuBatch>>,
}

impl AiCoverGpu {
  /// Corner nodes in a batch.
  const BATCH_NODES: usize = 256;

  /// Creates a tracer over `scene`.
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

  /// Returns the covers of `corners` in their order, a few batches at once ([`CompilePipeline`]), counting each to
  /// `scope`.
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
    // One query a thread, reused across batches: its marks cover every node of the map.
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

  /// Returns the nodes each of `corners` traces to, without itself, in query order.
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

  /// Locks the idle batches; hold the lock only to take or return one.
  fn lock_idle(&self) -> XrfResult<MutexGuard<'_, Vec<AiCoverGpuBatch>>> {
    self
      .idle
      .lock()
      .map_err(|_| XrfError::internal("A cover batch failed while taking its buffers"))
  }
}
