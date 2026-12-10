use xrf_renderer_contract::{RenderFrameReport, RenderMemoryReport};

use crate::readout::developer_memory_line::DeveloperMemoryLine;
use crate::readout::developer_process_memory::DeveloperProcessMemory;
use crate::readout::developer_readout::DeveloperReadout;

/// Bytes per gibibyte.
const GIB: u64 = 1024 * 1024 * 1024;

/// Creates an 81 fps report with GPU memory `used` of `budget` and the allocator holding `allocated`.
fn create_report(used: Option<u64>, budget: Option<u64>, allocated: Option<u64>) -> RenderFrameReport {
  RenderFrameReport {
    frames_per_second: 81.0,
    frame_time: 12.3,
    width: 3840,
    height: 2160,
    memory: RenderMemoryReport {
      used,
      budget,
      allocated,
      ..RenderMemoryReport::default()
    },
    ..RenderFrameReport::default()
  }
}

/// Creates process memory with `committed` bytes, `working_set` of them resident.
fn process(committed: u64, working_set: u64) -> DeveloperProcessMemory {
  DeveloperProcessMemory {
    committed: Some(committed),
    working_set: Some(working_set),
  }
}

#[test]
fn shows_the_processs_commit_and_working_set_and_the_gpus_memory_against_its_budget_under_the_frame_rate() {
  let report: RenderFrameReport = create_report(Some(GIB * 31 / 10), Some(GIB * 152 / 10), Some(GIB * 2));
  let lines: Vec<String> = DeveloperReadout::get_lines(Some(&report), None, process(GIB * 18 / 10, GIB * 12 / 10));

  assert_eq!(lines[0], "81 fps · 12.3 ms");
  assert_eq!(lines[1], "Commit  1.8 GB · WS  1.2 GB · VRAM  3.1 / 15.2 GB");
}

#[test]
fn shows_the_1_percent_low_frame_rate_in_place_of_the_frame_time_when_told() {
  let report: RenderFrameReport = create_report(None, None, None);
  let lines: Vec<String> = DeveloperReadout::get_lines(Some(&report), Some(12.5), process(GIB, GIB));

  assert_eq!(lines[0], "81 fps · 1% low 80");
  assert!(lines[1].starts_with("Commit"), "{}", lines[1]);
}

#[test]
fn shows_the_gpus_memory_alone_where_the_driver_tells_no_budget_and_the_renderers_where_it_tells_nothing() {
  let used: RenderFrameReport = create_report(Some(GIB * 31 / 10), None, Some(GIB * 2));
  let renderer: RenderFrameReport = create_report(None, None, Some(GIB * 25 / 10));

  assert_eq!(
    DeveloperReadout::get_lines(Some(&used), None, process(GIB, GIB / 2))[1],
    "Commit  1.0 GB · WS  0.5 GB · VRAM  3.1 GB"
  );
  assert_eq!(
    DeveloperReadout::get_lines(Some(&renderer), None, process(GIB, GIB / 2))[1],
    "Commit  1.0 GB · WS  0.5 GB · Renderer GPU  2.5 GB"
  );
}

#[test]
fn shows_a_dash_never_a_zero_for_a_figure_not_read() {
  let nothing: RenderFrameReport = create_report(None, None, None);
  let line: String =
    DeveloperReadout::get_lines(Some(&nothing), None, DeveloperProcessMemory::default()).swap_remove(1);

  assert_eq!(line, "Commit    – GB · WS    – GB · VRAM    – GB");
  assert!(!line.contains('0'), "{line}");

  let committed_alone: DeveloperProcessMemory = DeveloperProcessMemory {
    working_set: None,
    ..process(GIB, GIB)
  };

  assert_eq!(
    DeveloperReadout::get_lines(Some(&nothing), None, committed_alone)[1],
    "Commit  1.0 GB · WS    – GB · VRAM    – GB",
    "a working set the system does not tell is a dash beside the commit"
  );
}

#[test]
fn keeps_the_memory_lines_width_as_its_digits_change() {
  let widths: Vec<usize> = [
    (0, 0, 0, 1),
    (GIB / 10, GIB / 20, GIB / 3, GIB * 4),
    (GIB * 18 / 10, GIB * 12 / 10, GIB * 31 / 10, GIB * 152 / 10),
    (GIB * 42, GIB * 40, GIB * 15, GIB * 99),
  ]
  .into_iter()
  .map(|(committed, working_set, used, budget)| {
    DeveloperMemoryLine {
      process: process(committed, working_set),
      gpu_used: Some(used),
      gpu_budget: Some(budget),
      renderer: None,
    }
    .describe()
    .chars()
    .count()
  })
  .collect();

  assert!(widths.iter().all(|width| *width == widths[0]), "{widths:?}");
  assert_eq!(
    DeveloperMemoryLine::default().describe().chars().count(),
    "Commit  1.8 GB · WS  1.2 GB · VRAM  3.1 GB".chars().count(),
    "a figure not read takes its number's room"
  );
}

#[test]
fn waits_for_the_first_report_before_any_figure() {
  assert_eq!(
    DeveloperReadout::get_lines(None, Some(16.0), process(GIB, GIB)),
    ["Waiting for a frame"]
  );
}
