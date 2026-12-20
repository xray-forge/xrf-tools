use xrf_renderer_contract::{
  RenderBackend, RenderDeviceReport, RenderDlssAvailability, RenderDrawableKind, RenderFramePhases, RenderFrameReport,
  RenderGraphReport, RenderLightsReport, RenderMemoryReport, RenderParticlesReport, RenderPassCost, RenderPoolUse,
  RenderStaticReport,
};

use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::table::devtools_table_column::DevtoolsTableColumn;
use crate::readout::devtools_process_memory::DevtoolsProcessMemory;
use crate::readout::devtools_readout::DevtoolsReadout;

/// Graphics panel tables from one frame report: frame time, drawing, counts and memory, plus process memory beside the
/// GPU's and the GPU drawn on. Each `DevtoolsTable` is built on request, so only open sections build theirs.
#[derive(Clone, Copy, Debug)]
pub struct DevtoolsGraphicsTables<'a> {
  report: &'a RenderFrameReport,
  process: DevtoolsProcessMemory,
  device: Option<&'a RenderDeviceReport>,
  /// The renderer's GPU memory walked by section, shown in place of the report's totals; none before it is read.
  memory: Option<&'a RenderMemoryReport>,
}

impl<'a> DevtoolsGraphicsTables<'a> {
  /// Bytes per mebibyte.
  const MEBIBYTE: f64 = 1024.0 * 1024.0;

  /// State of a device feature while no GPU is started.
  const NO_DEVICE: &'static str = "no GPU started";

  /// Creates the tables of `report` without process memory or device.
  pub fn of(report: &'a RenderFrameReport) -> Self {
    Self {
      report,
      process: DevtoolsProcessMemory::default(),
      device: None,
      memory: None,
    }
  }

  /// Adds `memory`, the renderer's GPU memory walked by section, shown in place of the report's totals where read.
  pub fn with_memory(self, memory: Option<&'a RenderMemoryReport>) -> Self {
    Self { memory, ..self }
  }

  /// Adds `process` memory, each figure `None` when unreadable.
  pub fn with_process(self, process: DevtoolsProcessMemory) -> Self {
    Self { process, ..self }
  }

  /// Adds the GPU drawn on, `None` while no GPU is started.
  pub fn with_device(self, device: Option<&'a RenderDeviceReport>) -> Self {
    Self { device, ..self }
  }

  /// Returns render thread time per frame by phase, then its own and GPU work and the render latency, in mean
  /// milliseconds.
  pub fn get_phases(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("phase", &["ms"]);
    let phases: &RenderFramePhases = &self.report.phases;

    for (name, time) in [
      ("update", phases.update),
      ("acquire", phases.acquire),
      ("load", phases.load),
      ("prepare", phases.prepare),
      ("record", phases.record),
      ("compose", phases.compose),
      ("encode", phases.encode),
      ("submit", phases.submit),
      ("present", phases.present),
      ("render thread", self.report.cpu_time),
    ] {
      table.push(vec![String::from(name), Self::format_time(time)]);
    }

    for (name, time) in [
      ("gpu", self.report.gpu_time),
      ("render latency", self.report.render_latency),
    ] {
      table.push(vec![
        String::from(name),
        time.map_or_else(|| String::from("-"), Self::format_time),
      ]);
    }

    table
  }

  /// Returns render thread recording and finishing cost per encode group, in frame order.
  pub fn get_groups(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("group", &["record ms", "finish ms"]);

    for group in &self.report.groups {
      table.push(vec![
        group.name.clone(),
        Self::format_time(group.record),
        Self::format_time(group.finish),
      ]);
    }

    table
  }

  /// Returns GPU cost per pass, most expensive first; empty while passes are untimed.
  pub fn get_passes(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("pass", &["gpu ms"]);
    let mut passes: Vec<&RenderPassCost> = if self.report.is_gpu_timed {
      self.report.passes.iter().collect()
    } else {
      Vec::new()
    };

    passes.sort_by(|left, right| {
      right
        .gpu_time
        .total_cmp(&left.gpu_time)
        .then_with(|| left.name.cmp(&right.name))
    });

    for pass in passes {
      table.push(vec![pass.name.clone(), Self::format_time(pass.gpu_time)]);
    }

    table
  }

  /// Returns the frame, scene render and resolve sizes before rescaling.
  pub fn get_sizes(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("size", &["width", "height"]);
    let report: &RenderFrameReport = self.report;

    for (name, width, height) in [
      ("drawn", report.width, report.height),
      ("rendered", report.render_width, report.render_height),
      ("output", report.output_width, report.output_height),
    ] {
      table.push(vec![String::from(name), width.to_string(), height.to_string()]);
    }

    table
  }

  /// Returns antialiasing and upscaling, whether NVIDIA Reflex paces the frames, then the device's DLSS and ray
  /// reconstruction availability, ray queries, backend and adapter, each stating that no GPU is started while none is.
  pub fn get_features(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("feature"),
      DevtoolsTableColumn::text("state"),
    ]);
    let report: &RenderFrameReport = self.report;
    let antialiasing: String = format!(
      "{}{}",
      DevtoolsReadout::get_antialiasing_name(report.antialiasing),
      if report.is_ray_reconstructed { " RR" } else { "" }
    );
    let device =
      |state: fn(&RenderDeviceReport) -> String| self.device.map_or_else(|| String::from(Self::NO_DEVICE), state);

    for (name, state) in [
      ("antialiasing", antialiasing),
      ("reflex", String::from(if report.is_reflex { "on" } else { "off" })),
      ("dlss", device(|device| Self::get_availability_name(device.dlss))),
      (
        "ray reconstruction",
        device(|device| Self::get_availability_name(device.ray_reconstruction)),
      ),
      (
        "ray queries",
        device(|device| String::from(if device.has_ray_queries { "yes" } else { "no" })),
      ),
      ("backend", device(|device| Self::get_backend_name(device.backend))),
      ("adapter", device(|device| device.adapter.clone())),
    ] {
      table.push(vec![String::from(name), state]);
    }

    table
  }

  /// Returns light, particle, static draw and other drawable counts, against their capacities where bounded.
  pub fn get_counts(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("count", &["used", "capacity"]);
    let lights: &RenderLightsReport = &self.report.lights;
    let particles: &RenderParticlesReport = &self.report.particles;
    let draws: &RenderStaticReport = &self.report.static_draws;
    let count = |name: &str, used: u32| vec![String::from(name), used.to_string(), String::new()];
    let pool =
      |name: &str, pool: RenderPoolUse| vec![String::from(name), pool.used.to_string(), pool.capacity.to_string()];

    for row in [
      count("lights in view", lights.in_view),
      count("lights shadowed", lights.shadowed),
      count("lights volumetric", lights.volumetric),
      count("lights past the most", lights.excess),
      pool("shadow atlas texels", lights.atlas),
      count("full light clusters", lights.full_clusters),
      count("lights dropped", lights.dropped),
      count("particle effects", particles.effects),
      count("particles", particles.particles),
      count("effects simulated", particles.simulated),
      count("effects drawn", particles.drawn),
      pool("static slots", draws.slots),
      pool("static places", draws.places),
      pool("static rows", draws.rows),
      pool("static lods", draws.lods),
      pool("static clusters", draws.clusters),
      pool("surface list", draws.surface_list),
      count("indirect draws", draws.commands),
      count("clusters kept", draws.kept_clusters),
      count("triangles kept", draws.kept_triangles),
      count("clusters occluded", draws.occluded_clusters),
      count("triangles occluded", draws.occluded_triangles),
    ] {
      table.push(row);
    }

    for drawable in &self.report.drawables {
      let name: &str = match drawable.kind {
        RenderDrawableKind::Grass => "grass drawn",
      };

      table.push(pool(
        name,
        RenderPoolUse {
          used: drawable.drawn,
          capacity: drawable.capacity,
        },
      ));
    }

    table
  }

  /// Returns memory in mebibytes: process committed and resident, as the readout shows, GPU usage against budget, and
  /// the renderer's own, its reserve only once walked. A dash marks unread or unreported figures.
  pub fn get_memory(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("memory", &["MiB"]);
    let memory: &RenderMemoryReport = self.get_gpu_memory();

    for (name, bytes) in [
      ("process commit", self.process.committed),
      ("process working set", self.process.working_set),
      ("process used", memory.used),
      ("budget", memory.budget),
      ("gpu total", memory.total),
      ("allocated", memory.allocated),
      ("reserved", memory.reserved),
      ("peak allocated", memory.peak_allocated),
    ] {
      table.push(vec![
        String::from(name),
        bytes.map_or_else(|| String::from("-"), Self::format_size),
      ]);
    }

    table
  }

  /// Returns the streaming pools of the levels' textures and sectors: each one's size, all it holds, and what it keeps
  /// that no level uses; empty before the renderer first sized them.
  pub fn get_streaming_pools(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("streaming pool", &["size MiB", "held MiB", "released MiB"]);
    let memory: &RenderMemoryReport = self.get_gpu_memory();

    for (name, pool) in [("textures", memory.texture_pool), ("sectors", memory.geometry_pool)] {
      if let Some(pool) = pool {
        table.push(vec![
          String::from(name),
          Self::format_size(pool.size),
          Self::format_size(pool.held),
          Self::format_size(pool.released),
        ]);
      }
    }

    table
  }

  /// Returns renderer allocator memory by resource name, largest first; empty until the memory is walked.
  pub fn get_memory_sections(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("section", &["MiB", "count"]);

    for section in &self.get_gpu_memory().sections {
      table.push(vec![
        section.name.clone(),
        Self::format_size(section.bytes),
        section.count.to_string(),
      ]);
    }

    table
  }

  /// Returns the latest frame graph: passes, culled passes, encode groups, render passes, and transients with their
  /// pooled resources; empty before the first frame.
  pub fn get_graph(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = Self::create("graph", &["count", "MiB"]);

    let Some(graph) = self.report.graph.as_deref() else {
      return table;
    };
    let RenderGraphReport {
      passes,
      culled,
      groups,
      render_pass_count,
      transients,
      transient_bytes,
      pooled_count,
      pooled_bytes,
    } = graph;

    for (name, count, bytes) in [
      ("passes", passes.len(), None),
      ("culled", culled.len(), None),
      ("encode groups", groups.len(), None),
      ("render passes", *render_pass_count as usize, None),
      ("transients", transients.len(), Some(*transient_bytes)),
      ("pooled", *pooled_count as usize, Some(*pooled_bytes)),
    ] {
      table.push(vec![
        String::from(name),
        count.to_string(),
        bytes.map_or_else(String::new, Self::format_size),
      ]);
    }

    table
  }

  /// Creates a table with text column `name` followed by number columns `numbers`.
  fn create(name: &'static str, numbers: &[&'static str]) -> DevtoolsTable {
    DevtoolsTable::new(
      std::iter::once(DevtoolsTableColumn::text(name))
        .chain(numbers.iter().copied().map(DevtoolsTableColumn::number))
        .collect(),
    )
  }

  /// Formats milliseconds for the tables.
  fn format_time(time: f32) -> String {
    format!("{time:.2}")
  }

  /// The GPU memory shown: the walked memory once read, the report's totals before.
  fn get_gpu_memory(&self) -> &'a RenderMemoryReport {
    self.memory.unwrap_or(&self.report.memory)
  }

  /// Formats `bytes` as mebibytes for the tables.
  fn format_size(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / Self::MEBIBYTE)
  }

  fn get_availability_name(availability: RenderDlssAvailability) -> String {
    String::from(match availability {
      RenderDlssAvailability::Available => "available",
      RenderDlssAvailability::Unbuilt => "not built",
      RenderDlssAvailability::Unsupported => "unsupported",
    })
  }

  fn get_backend_name(backend: RenderBackend) -> String {
    String::from(match backend {
      RenderBackend::D3d12 => "Direct3D 12",
      RenderBackend::Vulkan => "Vulkan",
      RenderBackend::Metal => "Metal",
    })
  }
}
