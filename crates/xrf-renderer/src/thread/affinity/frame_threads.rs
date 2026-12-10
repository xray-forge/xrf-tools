use std::num::NonZeroUsize;

use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;

use crate::contract::settings::render_thread_affinity::RenderThreadAffinity;
use crate::thread::affinity::cpu_topology::CpuTopology;
use crate::thread::queue::render_workers::RenderWorkers;

/// The threads a frame runs on: the render thread, and the pool its parallel work (the particle step, then the encode
/// groups) runs on, both kept on the cores chosen once from the machine's topology. Those threads share a frame's
/// trackers and reference counts, whose cache lines cost most where they move between last-level caches: kept under
/// one, the slowest frames' recording shortens. The pool is the frame's own, as wide as the cores it is kept on, so its
/// work neither spreads past them nor queues behind the application's loaders.
pub(crate) struct FrameThreads {
  /// The CPU sets `Auto` keeps the threads on, none where the topology suits no narrower placement.
  cpu_sets: Option<Vec<u32>>,
  processor_count: usize,
  /// The affinity last applied, none before the first.
  applied: Option<RenderThreadAffinity>,
  /// The frame's pool, built for the affinity applied; none before the first, or where its workers did not start.
  pool: Option<ThreadPool>,
  /// The application's pool, which the frame's work runs on while the frame has none of its own.
  workers: RenderWorkers,
}

impl FrameThreads {
  /// The prefix of the frame pool's thread names, as a profiler lists them.
  const POOL_NAME: &'static str = "xrf-frame";

  pub(crate) fn new(workers: &RenderWorkers) -> Self {
    let topology: CpuTopology = CpuTopology::read();

    Self {
      cpu_sets: topology.get_frame_cpu_sets(),
      processor_count: topology.get_processor_count(),
      applied: None,
      pool: None,
      workers: workers.clone(),
    }
  }

  /// The pool a frame's parallel work runs on: the frame's own, else the application's.
  pub(crate) fn get_pool(&self) -> &ThreadPool {
    self.pool.as_ref().unwrap_or_else(|| self.workers.get_pool())
  }

  /// Applies `affinity`: keeps the calling thread, which must be the render thread, where it asks, and builds the
  /// frame's pool again with its workers kept there.
  pub(crate) fn apply(&mut self, affinity: RenderThreadAffinity) {
    if self.applied.replace(affinity) == Some(affinity) {
      return;
    }

    let selected: Vec<u32> = match (&self.cpu_sets, affinity) {
      (Some(cpu_sets), RenderThreadAffinity::Auto) => cpu_sets.clone(),
      _ => Vec::new(),
    };
    let width: NonZeroUsize =
      NonZeroUsize::new(selected.len()).unwrap_or_else(|| ExecutionRequest::Auto.resolve().get_workers());
    let is_placed: bool = Self::select(&selected);
    let kept: usize = selected.len();

    // The old pool's workers finish what they hold and end as it drops, after the new one starts.
    self.pool = Self::build_pool(width, selected);

    match (&self.pool, is_placed, kept) {
      (None, ..) => log::warn!("Frame pool did not start: the frame runs on the application's pool"),
      (Some(_), false, _) => log::warn!("Frame threads could not be placed"),
      (Some(_), true, 0) => log::info!("Frame threads run on every logical processor, {width} workers"),
      (Some(_), true, kept) => log::info!(
        "Frame threads kept on {kept} of {} logical processors, {width} workers",
        self.processor_count
      ),
    }
  }

  /// A pool of `width` workers, each kept on `cpu_sets` as it starts where they name any.
  fn build_pool(width: NonZeroUsize, cpu_sets: Vec<u32>) -> Option<ThreadPool> {
    ExecutionRequest::Workers(width)
      .resolve()
      .build_pool_with(Self::POOL_NAME, move |index| {
        if !cpu_sets.is_empty() && !Self::select(&cpu_sets) {
          log::warn!("Frame worker {index} could not be placed");
        }
      })
      .inspect_err(|error| log::warn!("{error}"))
      .ok()
  }

  fn select(cpu_sets: &[u32]) -> bool {
    #[cfg(windows)]
    {
      crate::thread::affinity::windows_cpu_sets::WindowsCpuSets::select_for_current_thread(cpu_sets)
    }

    #[cfg(not(windows))]
    {
      cpu_sets.is_empty()
    }
  }
}
