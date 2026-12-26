use std::num::NonZeroUsize;

use xrf_job::parallel::ThreadPool;
use xrf_job::{CpuSets, CpuTopology, ExecutionRequest, ThreadPriority};
use xrf_renderer_contract::RenderThreadAffinity;
use xrf_streaming::LoadWorkers;

/// Threads a frame runs on: the render thread and a pool for its parallel work, both kept on cores chosen from the
/// machine's topology.
///
/// These threads share a frame's trackers and reference counts, which are slowest when their cache lines move between
/// last-level caches, so they are kept under one cache. The frame has its own pool, as wide as those cores, so its work
/// does not queue behind the application's loaders. Both run at `FRAME_PRIORITY`, so background work cannot hold a
/// frame back.
pub(crate) struct FrameThreads {
  /// CPU sets used by `Auto`, or `None` when the topology suits no narrower placement.
  cpu_sets: Option<CpuSets>,
  processor_count: usize,
  /// Affinity applied last.
  applied: Option<RenderThreadAffinity>,
  /// Frame pool for the applied affinity; `None` before the first one or when its workers failed to start.
  pool: Option<ThreadPool>,
  /// Application's pool, used while the frame has none of its own.
  workers: LoadWorkers,
}

impl FrameThreads {
  /// Thread name prefix of the frame pool, as shown by profilers.
  const POOL_NAME: &'static str = "xrf-frame";
  /// Priority of the render thread and the frame pool.
  const FRAME_PRIORITY: ThreadPriority = ThreadPriority::AboveNormal;
  /// Logical processors that are enough to record a frame, whatever share of the machine they are: one CCD of a two-CCD
  /// Ryzen matched the median frame time of all its cores.
  const RECORDING_PROCESSORS: usize = 16;

  pub(crate) fn new(workers: &LoadWorkers) -> Self {
    let topology: CpuTopology = CpuTopology::read();

    Self {
      cpu_sets: topology.get_fastest_cache_domain(Self::RECORDING_PROCESSORS),
      processor_count: topology.get_processor_count(),
      applied: None,
      pool: None,
      workers: workers.clone(),
    }
  }

  /// Returns the frame's own pool, or the application's while there is none.
  pub(crate) fn get_pool(&self) -> &ThreadPool {
    self.pool.as_ref().unwrap_or_else(|| self.workers.get_pool())
  }

  /// Applies `affinity` to the calling thread, which must be the render thread, and rebuilds the frame pool to match.
  pub(crate) fn apply(&mut self, affinity: RenderThreadAffinity) {
    if self.applied.replace(affinity) == Some(affinity) {
      return;
    }

    let selected: CpuSets = match (&self.cpu_sets, affinity) {
      (Some(cpu_sets), RenderThreadAffinity::Auto) => cpu_sets.clone(),
      _ => CpuSets::ANYWHERE,
    };
    let kept: usize = selected.get_ids().len();
    let width: NonZeroUsize = NonZeroUsize::new(kept).unwrap_or_else(|| ExecutionRequest::Auto.resolve().get_workers());
    let is_placed: bool = selected.select_for_current_thread();
    let priority: &str = if Self::FRAME_PRIORITY.set_for_current_thread() {
      "above normal"
    } else {
      "normal"
    };

    // The old pool's workers finish their work and exit when it is dropped, after the new pool starts.
    self.pool = Self::build_pool(width, selected);

    match (&self.pool, is_placed, kept) {
      (None, ..) => log::warn!("Frame pool did not start: the frame runs on the application's pool"),
      (Some(_), false, _) => log::warn!("Frame threads could not be placed"),
      (Some(_), true, 0) => log::info!("Frame threads run on every logical processor, {width} workers, {priority}"),
      (Some(_), true, kept) => log::info!(
        "Frame threads kept on {kept} of {} logical processors, {width} workers, {priority}",
        self.processor_count
      ),
    }
  }

  /// Builds a pool of `width` workers at `FRAME_PRIORITY`, each bound to `cpu_sets` when they name any.
  fn build_pool(width: NonZeroUsize, cpu_sets: CpuSets) -> Option<ThreadPool> {
    ExecutionRequest::Workers(width)
      .resolve()
      .build_pool_with(Self::POOL_NAME, move |index| {
        Self::FRAME_PRIORITY.set_for_current_thread();

        if !cpu_sets.is_anywhere() && !cpu_sets.select_for_current_thread() {
          log::warn!("Frame worker {index} could not be placed");
        }
      })
      .inspect_err(|error| log::warn!("{error}"))
      .ok()
  }
}
