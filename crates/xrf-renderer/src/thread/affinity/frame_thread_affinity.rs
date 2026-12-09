use xrf_job::parallel;

use crate::contract::settings::render_thread_affinity::RenderThreadAffinity;
use crate::thread::affinity::cpu_topology::CpuTopology;

/// Where the render thread and the pool its encode groups record on run, the cores chosen once from the machine's
/// topology. Those threads share a frame's trackers and reference counts, whose cache lines cost most where they move
/// between last-level caches: kept under one, the slowest frames' recording shortens.
pub(crate) struct FrameThreadAffinity {
  /// The CPU sets `Auto` keeps the threads on, none where the topology suits no narrower placement.
  cpu_sets: Option<Vec<u32>>,
  processor_count: usize,
  /// The affinity last applied, none before the first.
  applied: Option<RenderThreadAffinity>,
}

impl FrameThreadAffinity {
  pub(crate) fn new() -> Self {
    let topology: CpuTopology = CpuTopology::read();

    Self {
      cpu_sets: topology.get_frame_cpu_sets(),
      processor_count: topology.get_processor_count(),
      applied: None,
    }
  }

  /// Applies `affinity` to the calling thread, which must be the render thread, and to every thread of the pool its
  /// parallel work reaches from there: the global pool, which the encode groups record on.
  pub(crate) fn apply(&mut self, affinity: RenderThreadAffinity) {
    // The first is applied whatever it asks: the pool outlives a render thread, and may keep the one before's placement.
    if self.applied.replace(affinity) == Some(affinity) {
      return;
    }

    let Some(cpu_sets) = &self.cpu_sets else {
      return;
    };
    let selected: &[u32] = match affinity {
      RenderThreadAffinity::Auto => cpu_sets,
      RenderThreadAffinity::Off => &[],
    };
    let is_selected: bool =
      Self::select(selected) && parallel::broadcast(|_| Self::select(selected)).into_iter().all(|is| is);

    match (is_selected, affinity) {
      (true, RenderThreadAffinity::Auto) => log::info!(
        "Frame threads kept on {} of {} logical processors",
        selected.len(),
        self.processor_count
      ),
      (true, RenderThreadAffinity::Off) => log::info!("Frame threads run on every logical processor"),
      (false, _) => log::warn!("Frame threads could not be placed"),
    }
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
