use xrf_collections::HashMap;

use crate::context::gpu_memory_budget::GpuMemoryBudget;
use crate::contract::report::frame::render_memory_report::RenderMemoryReport;
use crate::contract::report::frame::render_memory_section::RenderMemorySection;

/// What the renderer holds on the GPU and what the GPU's own memory holds and allows, where the backend and driver say.
///
/// Its totals come from wgpu's running counters, kept as resources are made and freed, so they cost a few reads and are
/// taken with every frame report. Its reserve and sections walk every allocation the allocator holds, copying their
/// names under the lock every resource made or freed takes (a third of a millisecond at a level's few thousand): they
/// are read only when asked for, never in the frame.
#[derive(Clone, Debug, Default)]
pub(crate) struct GpuMemory {
  /// Bytes allocated for the renderer's buffers, textures and acceleration structures.
  pub allocated: Option<u64>,
  /// Buffers and textures the renderer holds.
  pub resources: Option<u64>,
  /// Bytes the allocator reserved in its blocks; none unless walked.
  pub reserved: Option<u64>,
  /// What it holds allocated by the names the resources were made under; none listed unless walked.
  pub sections: Vec<RenderMemorySection>,
  pub budget: Option<GpuMemoryBudget>,
}

impl GpuMemory {
  /// Sections listed, the largest first; the rest are summed into one.
  pub(crate) const SECTIONS_MOST: usize = 24;
  /// The section the rest are summed into.
  pub(crate) const OTHER: &'static str = "Other";

  /// The totals as wgpu counts them and the adapter's memory: cheap enough for every frame report.
  pub(crate) fn count(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
    let (allocated, resources): (Option<u64>, Option<u64>) = Self::read_counters(adapter, device);

    Self {
      allocated,
      resources,
      reserved: None,
      sections: Vec::new(),
      budget: GpuMemoryBudget::read(adapter),
    }
  }

  /// The totals, and the allocator walked for its reserve and its allocations by name: for a reader that asks.
  pub(crate) fn walk(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
    let counted: Self = Self::count(adapter, device);
    let Some(report) = device.generate_allocator_report() else {
      return counted;
    };

    Self {
      reserved: Some(report.total_reserved_bytes),
      sections: Self::list_sections(
        report
          .allocations
          .iter()
          .map(|allocation| (allocation.name.as_str(), allocation.size)),
      ),
      ..counted
    }
  }

  /// Its report, with `peak_allocated` the most allocated seen so far.
  pub(crate) fn report(&self, peak_allocated: Option<u64>) -> RenderMemoryReport {
    RenderMemoryReport {
      total: self.budget.map(|budget| budget.total),
      budget: self.budget.map(|budget| budget.budget),
      used: self.budget.map(|budget| budget.used),
      allocated: self.allocated,
      resources: self.resources,
      reserved: self.reserved,
      peak_allocated,
      sections: self.sections.clone(),
    }
  }

  /// Bytes allocated and the buffers and textures held, as wgpu's counters keep them; none on a backend that counts
  /// no memory (Metal counts only its indirect command buffers, GL nothing).
  fn read_counters(adapter: &wgpu::Adapter, device: &wgpu::Device) -> (Option<u64>, Option<u64>) {
    if !matches!(adapter.get_info().backend, wgpu::Backend::Dx12 | wgpu::Backend::Vulkan) {
      return (None, None);
    }

    let hal: wgpu::HalCounters = device.get_internal_counters().hal;
    let read = |counter: &wgpu::wgt::InternalCounter| u64::try_from(counter.read()).unwrap_or(0);

    (
      Some(read(&hal.buffer_memory) + read(&hal.texture_memory) + read(&hal.acceleration_structure_memory)),
      Some(read(&hal.buffers) + read(&hal.textures)),
    )
  }

  /// The allocations summed by their name, a trailing number and the space before it dropped so that the sides of a
  /// history and the faces of a map read as one: the `SECTIONS_MOST` largest, the rest in `OTHER`.
  pub(crate) fn list_sections<'a>(allocations: impl Iterator<Item = (&'a str, u64)>) -> Vec<RenderMemorySection> {
    let mut by_name: HashMap<String, (u64, u32)> = HashMap::new();

    for (name, size) in allocations {
      let entry: &mut (u64, u32) = by_name
        .entry(
          name
            .trim_end_matches(|it: char| it.is_ascii_digit())
            .trim_end()
            .to_string(),
        )
        .or_default();

      entry.0 += size;
      entry.1 += 1;
    }

    let mut sections: Vec<RenderMemorySection> = by_name
      .into_iter()
      .map(|(name, (bytes, count))| RenderMemorySection { name, bytes, count })
      .collect();

    sections.sort_by(|first, second| {
      second
        .bytes
        .cmp(&first.bytes)
        .then_with(|| first.name.cmp(&second.name))
    });

    if sections.len() > Self::SECTIONS_MOST {
      let rest: Vec<RenderMemorySection> = sections.split_off(Self::SECTIONS_MOST - 1);

      sections.push(RenderMemorySection {
        name: Self::OTHER.to_string(),
        bytes: rest.iter().map(|it| it.bytes).sum(),
        count: rest.iter().map(|it| it.count).sum(),
      });
    }

    sections
  }
}
