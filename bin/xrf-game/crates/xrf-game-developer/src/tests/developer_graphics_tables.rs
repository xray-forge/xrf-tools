use xrf_renderer_contract::{
  RenderAntialiasing, RenderBackend, RenderDeviceReport, RenderDlssAvailability, RenderDrawableKind,
  RenderDrawableReport, RenderFramePhases, RenderFrameReport, RenderGraphReport, RenderGroupCost, RenderLightsReport,
  RenderMemoryReport, RenderMemorySection, RenderPassCost, RenderPoolUse,
};

use crate::panel::graphics::developer_graphics_tables::DeveloperGraphicsTables;
use crate::panel::table::developer_table::DeveloperTable;
use crate::readout::developer_process_memory::DeveloperProcessMemory;

fn create_pass(name: &str, gpu_time: f32) -> RenderPassCost {
  RenderPassCost {
    name: String::from(name),
    gpu_time,
  }
}

/// Creates a report with phases, an encode group, three timed passes, sizes, lights, grass, memory and a graph.
fn create_report() -> RenderFrameReport {
  RenderFrameReport {
    cpu_time: 4.25,
    gpu_time: Some(9.5),
    render_latency: Some(21.75),
    is_reflex: true,
    phases: RenderFramePhases {
      update: 0.5,
      acquire: 1.25,
      record: 2.0,
      present: 0.125,
      ..RenderFramePhases::default()
    },
    groups: vec![RenderGroupCost {
      name: String::from("scene"),
      record: 1.5,
      finish: 0.75,
    }],
    width: 3840,
    height: 2160,
    render_width: 1920,
    render_height: 1080,
    output_width: 3840,
    output_height: 2160,
    antialiasing: RenderAntialiasing::Dlss,
    is_ray_reconstructed: true,
    is_gpu_timed: true,
    passes: vec![
      create_pass("sky", 0.25),
      create_pass("gbuffer", 3.0),
      create_pass("bloom", 0.25),
    ],
    lights: RenderLightsReport {
      in_view: 12,
      atlas: RenderPoolUse {
        used: 4096,
        capacity: 16384,
      },
      ..RenderLightsReport::default()
    },
    drawables: vec![RenderDrawableReport {
      kind: RenderDrawableKind::Grass,
      drawn: 900,
      capacity: 65536,
    }],
    memory: RenderMemoryReport {
      used: Some(1536 << 20),
      budget: Some(8 << 30),
      sections: vec![RenderMemorySection {
        name: String::from("Shadow atlas"),
        bytes: 256 << 20,
        count: 3,
      }],
      ..RenderMemoryReport::default()
    },
    graph: Some(Box::new(RenderGraphReport {
      culled: vec![String::from("debug")],
      render_pass_count: 14,
      transient_bytes: 64 << 20,
      ..RenderGraphReport::default()
    })),
    ..RenderFrameReport::default()
  }
}

/// Creates a Vulkan device with DLSS but no ray reconstruction.
fn create_device() -> RenderDeviceReport {
  RenderDeviceReport {
    backend: RenderBackend::Vulkan,
    adapter: String::from("Test GPU"),
    has_ray_queries: true,
    dlss: RenderDlssAvailability::Available,
    ray_reconstruction: RenderDlssAvailability::Unsupported,
  }
}

/// Returns `table`'s row named `name`.
fn get_row(table: &DeveloperTable, name: &str) -> Vec<String> {
  table
    .get_rows()
    .iter()
    .find(|cells| cells[0] == name)
    .unwrap_or_else(|| panic!("no row '{name}'"))
    .clone()
}

/// Returns `table`'s right-aligned column names.
fn get_number_columns(table: &DeveloperTable) -> Vec<&'static str> {
  table
    .get_columns()
    .iter()
    .filter(|column| column.is_number())
    .map(|column| column.get_name())
    .collect()
}

#[test]
fn reads_the_phases_then_the_threads_and_the_gpus_time_a_frame() {
  let report: RenderFrameReport = create_report();
  let phases: DeveloperTable = DeveloperGraphicsTables::of(&report).get_phases();
  let names: Vec<&str> = phases.get_rows().iter().map(|cells| cells[0].as_str()).collect();

  assert_eq!(
    names,
    [
      "update",
      "acquire",
      "load",
      "prepare",
      "record",
      "compose",
      "encode",
      "submit",
      "present",
      "render thread",
      "gpu",
      "render latency"
    ]
  );
  assert_eq!(get_row(&phases, "acquire"), ["acquire", "1.25"]);
  assert_eq!(get_row(&phases, "render thread"), ["render thread", "4.25"]);
  assert_eq!(get_row(&phases, "gpu"), ["gpu", "9.50"]);
  assert_eq!(get_row(&phases, "render latency"), ["render latency", "21.75"]);
  assert_eq!(get_number_columns(&phases), ["ms"]);

  let untimed: RenderFrameReport = RenderFrameReport::default();

  assert_eq!(
    get_row(&DeveloperGraphicsTables::of(&untimed).get_phases(), "gpu"),
    ["gpu", "-"]
  );
  assert_eq!(
    get_row(&DeveloperGraphicsTables::of(&untimed).get_phases(), "render latency"),
    ["render latency", "-"]
  );
}

#[test]
fn sorts_the_passes_by_their_gpu_time_the_dearest_first_and_shows_none_untimed() {
  let report: RenderFrameReport = create_report();

  assert_eq!(
    DeveloperGraphicsTables::of(&report).get_passes().get_rows(),
    [["gbuffer", "3.00"], ["bloom", "0.25"], ["sky", "0.25"]]
  );

  let untimed: RenderFrameReport = RenderFrameReport {
    is_gpu_timed: false,
    ..create_report()
  };

  assert!(DeveloperGraphicsTables::of(&untimed).get_passes().is_empty());
}

#[test]
fn reads_the_groups_sizes_and_what_draws_the_frame_its_states_as_text() {
  let report: RenderFrameReport = create_report();
  let device: RenderDeviceReport = create_device();
  let tables: DeveloperGraphicsTables<'_> = DeveloperGraphicsTables::of(&report).with_device(Some(&device));
  let features: DeveloperTable = tables.get_features();

  assert_eq!(tables.get_groups().get_rows(), [["scene", "1.50", "0.75"]]);
  assert_eq!(
    tables.get_sizes().get_rows(),
    [
      ["drawn", "3840", "2160"],
      ["rendered", "1920", "1080"],
      ["output", "3840", "2160"]
    ]
  );
  assert_eq!(get_row(&features, "antialiasing"), ["antialiasing", "DLSS RR"]);
  assert_eq!(get_row(&features, "reflex"), ["reflex", "on"]);
  assert_eq!(get_row(&features, "dlss"), ["dlss", "available"]);
  assert_eq!(
    get_row(&features, "ray reconstruction"),
    ["ray reconstruction", "unsupported"]
  );
  assert_eq!(get_row(&features, "ray queries"), ["ray queries", "yes"]);
  assert_eq!(get_row(&features, "backend"), ["backend", "Vulkan"]);
  assert_eq!(get_row(&features, "adapter"), ["adapter", "Test GPU"]);
  assert!(get_number_columns(&features).is_empty(), "a state is text");
  assert_eq!(
    get_row(
      &DeveloperGraphicsTables::of(&RenderFrameReport::default()).get_features(),
      "reflex"
    ),
    ["reflex", "off"]
  );
}

#[test]
fn says_no_gpu_is_started_for_the_devices_features_while_none_is() {
  let report: RenderFrameReport = create_report();
  let features: DeveloperTable = DeveloperGraphicsTables::of(&report).get_features();

  assert_eq!(get_row(&features, "antialiasing"), ["antialiasing", "DLSS RR"]);
  assert_eq!(get_row(&features, "dlss"), ["dlss", "no GPU started"]);
  assert_eq!(get_row(&features, "adapter"), ["adapter", "no GPU started"]);
}

#[test]
fn reads_the_counts_against_their_capacity_where_they_have_one() {
  let report: RenderFrameReport = create_report();
  let counts: DeveloperTable = DeveloperGraphicsTables::of(&report).get_counts();

  assert_eq!(get_row(&counts, "lights in view"), ["lights in view", "12", ""]);
  assert_eq!(
    get_row(&counts, "shadow atlas texels"),
    ["shadow atlas texels", "4096", "16384"]
  );
  assert_eq!(get_row(&counts, "grass drawn"), ["grass drawn", "900", "65536"]);
  assert_eq!(get_number_columns(&counts), ["used", "capacity"]);
}

#[test]
fn reads_memory_in_mebibytes_and_a_dash_where_the_backend_says_nothing() {
  let report: RenderFrameReport = create_report();
  let tables: DeveloperGraphicsTables<'_> = DeveloperGraphicsTables::of(&report);
  let memory: DeveloperTable = tables.get_memory();

  assert_eq!(get_row(&memory, "process used"), ["process used", "1536.0"]);
  assert_eq!(get_row(&memory, "budget"), ["budget", "8192.0"]);
  assert_eq!(get_row(&memory, "gpu total"), ["gpu total", "-"]);
  assert_eq!(get_row(&memory, "process commit"), ["process commit", "-"]);
  assert_eq!(
    tables.get_memory_sections().get_rows(),
    [["Shadow atlas", "256.0", "3"]]
  );
}

#[test]
fn reads_the_processs_commit_and_working_set_first_among_the_memory_where_they_were_read() {
  let report: RenderFrameReport = create_report();
  let memory: DeveloperTable = DeveloperGraphicsTables::of(&report)
    .with_process(DeveloperProcessMemory {
      committed: Some(1_843 * 1024 * 1024),
      working_set: Some(1_200 * 1024 * 1024),
    })
    .get_memory();

  assert_eq!(memory.get_rows()[0], ["process commit", "1843.0"]);
  assert_eq!(memory.get_rows()[1], ["process working set", "1200.0"]);

  let unread: DeveloperTable = DeveloperGraphicsTables::of(&report).get_memory();

  assert_eq!(get_row(&unread, "process working set"), ["process working set", "-"]);
}

#[test]
fn reads_the_graphs_counts_and_its_transients_bytes_and_no_rows_before_its_first_frame() {
  let report: RenderFrameReport = create_report();
  let graph: DeveloperTable = DeveloperGraphicsTables::of(&report).get_graph();

  assert_eq!(get_row(&graph, "culled"), ["culled", "1", ""]);
  assert_eq!(get_row(&graph, "render passes"), ["render passes", "14", ""]);
  assert_eq!(get_row(&graph, "transients"), ["transients", "0", "64.0"]);

  let before: RenderFrameReport = RenderFrameReport::default();
  let empty: DeveloperTable = DeveloperGraphicsTables::of(&before).get_graph();

  assert!(empty.is_empty());
  assert_eq!(empty.get_columns().len(), 3, "a header still names its columns");
}
