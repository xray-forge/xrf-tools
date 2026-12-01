use xrf_renderer::{
  RenderBackend, RenderDlssAvailability, RenderDrawableKind, RenderFramePhases, RenderFrameReport, RenderGraphReport,
  RenderLightsReport, RenderMemoryReport, RenderParticlesReport, RenderPassCost, RenderPoolUse, RenderStaticReport,
};

use crate::panel::table::developer_table::DeveloperTable;
use crate::panel::table::developer_table_column::DeveloperTableColumn;
use crate::readout::developer_process_memory::DeveloperProcessMemory;
use crate::readout::developer_readout::DeveloperReadout;

/// The graphics panel's tables, read from one frame report: where the frame's time went, what drew it, what it counted
/// and what it holds, with what the process holds of its own memory beside the GPU's, each a `DeveloperTable` made
/// when asked, so only the sections open make theirs.
#[derive(Clone, Copy, Debug)]
pub struct DeveloperGraphicsTables<'a> {
  report: &'a RenderFrameReport,
  process: DeveloperProcessMemory,
}

impl<'a> DeveloperGraphicsTables<'a> {
  /// Bytes in a mebibyte, as memory is shown.
  const MEBIBYTE: f64 = 1024.0 * 1024.0;

  /// The tables `report` makes, the process's own memory not read.
  pub fn of(report: &'a RenderFrameReport) -> Self {
    Self {
      report,
      process: DeveloperProcessMemory::default(),
    }
  }

  /// These tables with what `process` holds of its own memory, each figure none where it could not be read.
  pub fn with_process(self, process: DeveloperProcessMemory) -> Self {
    Self { process, ..self }
  }

  /// Where the render thread's time goes a frame, then its own work and the GPU's a frame, mean milliseconds.
  pub fn get_phases(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("phase", &["ms"]);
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

    table.push(vec![
      String::from("gpu"),
      self
        .report
        .gpu_time
        .map_or_else(|| String::from("-"), Self::format_time),
    ]);

    table
  }

  /// What each encode group cost the render thread a frame, recording and finishing, in the order the frame records
  /// them.
  pub fn get_groups(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("group", &["record ms", "finish ms"]);

    for group in &self.report.groups {
      table.push(vec![
        group.name.clone(),
        Self::format_time(group.record),
        Self::format_time(group.finish),
      ]);
    }

    table
  }

  /// What each pass cost on the GPU, the dearest first; none while the passes are not timed.
  pub fn get_passes(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("pass", &["gpu ms"]);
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

  /// The sizes the frame is drawn at, the scene rendered at, and resolved at before it is rescaled.
  pub fn get_sizes(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("size", &["width", "height"]);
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

  /// What smooths and upscales the frame, whether DLSS and its ray reconstruction are there to, and what draws it.
  pub fn get_features(&self) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("feature"),
      DeveloperTableColumn::text("state"),
    ]);
    let report: &RenderFrameReport = self.report;
    let antialiasing: String = format!(
      "{}{}",
      DeveloperReadout::get_antialiasing_name(report.antialiasing),
      if report.is_ray_reconstructed { " RR" } else { "" }
    );

    for (name, state) in [
      ("antialiasing", antialiasing),
      ("dlss", Self::get_availability_name(report.dlss)),
      (
        "ray reconstruction",
        Self::get_availability_name(report.ray_reconstruction),
      ),
      (
        "ray queries",
        String::from(if report.has_ray_queries { "yes" } else { "no" }),
      ),
      ("backend", Self::get_backend_name(report.backend)),
      ("adapter", report.adapter.clone()),
    ] {
      table.push(vec![String::from(name), state]);
    }

    table
  }

  /// What the level's lights, particles, static draws and other drawables came to, each against the room it has where
  /// it has a bound.
  pub fn get_counts(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("count", &["used", "capacity"]);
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

  /// What the process has committed of its own memory and holds of it resident, as the readout shows them, what it
  /// holds of the GPU's memory against what it may hold, and what the renderer's allocator holds, in mebibytes; a dash
  /// where a figure was not read or the backend says nothing.
  pub fn get_memory(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("memory", &["MiB"]);
    let memory: &RenderMemoryReport = &self.report.memory;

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

  /// What the renderer's allocator holds by the names the resources were made under, the largest first.
  pub fn get_memory_sections(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("section", &["MiB", "count"]);

    for section in &self.report.memory.sections {
      table.push(vec![
        section.name.clone(),
        Self::format_size(section.bytes),
        section.count.to_string(),
      ]);
    }

    table
  }

  /// What the frame graph made of its latest frame: its passes, those culled, its encode groups and render passes,
  /// and its transients with the pooled resources they share; no rows before the graph's first frame.
  pub fn get_graph(&self) -> DeveloperTable {
    let mut table: DeveloperTable = Self::create("graph", &["count", "MiB"]);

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

  /// A table naming its rows under the text column `name`, then a column of numbers under each of `numbers`.
  fn create(name: &'static str, numbers: &[&'static str]) -> DeveloperTable {
    DeveloperTable::new(
      std::iter::once(DeveloperTableColumn::text(name))
        .chain(numbers.iter().copied().map(DeveloperTableColumn::number))
        .collect(),
    )
  }

  /// Milliseconds as the tables show them.
  fn format_time(time: f32) -> String {
    format!("{time:.2}")
  }

  /// `bytes` in mebibytes as the tables show them.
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
