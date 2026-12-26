use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderMemoryReport, RenderMemorySection};

use crate::context::gpu_memory_budget::GpuMemoryBudget;

/// GPU memory held by the renderer, and the GPU's own totals and budget, where the backend and driver report them.
///
/// The totals come from wgpu's running counters and are cheap enough for every frame report. The reserve and the
/// sections walk every allocation under the allocator's lock (0.3 ms at a level's few thousand), so they are read only
/// on request.
#[derive(Clone, Debug, Default)]
pub(crate) struct GpuMemory {
  /// Bytes allocated for buffers, textures and acceleration structures.
  pub allocated: Option<u64>,
  /// Number of buffers and textures held.
  pub resources: Option<u64>,
  /// Bytes the allocator reserved in its blocks; `None` unless walked.
  pub reserved: Option<u64>,
  /// Allocations grouped by resource name; empty unless walked.
  pub sections: Vec<RenderMemorySection>,
  pub budget: Option<GpuMemoryBudget>,
}

impl GpuMemory {
  /// Maximum number of listed sections, largest first; the smallest are summed into the last one.
  pub(crate) const SECTIONS_MOST: usize = 24;
  /// Name of the section that sums the smallest ones.
  pub(crate) const OTHER: &'static str = "Other";

  /// Reads the totals and the adapter's memory, cheaply enough for every frame report.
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

  /// Reads the totals and walks the allocator for its reserve and named sections; too slow for every frame.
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

  /// Returns the memory report, with `peak_allocated` as the highest allocation seen so far.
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
      texture_pool: None,
      geometry_pool: None,
    }
  }

  /// Reads the allocated bytes and the number of buffers and textures from wgpu's counters.
  ///
  /// Both are `None` on a backend that counts no memory: Metal counts only its indirect command buffers, GL nothing.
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

  /// Sums allocations by name and returns the largest sections, with those beyond `SECTIONS_MOST` merged into `OTHER`.
  ///
  /// A trailing number and the space before it are dropped from the name, so the sides of a history or the faces of a
  /// cube map count as one section.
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
