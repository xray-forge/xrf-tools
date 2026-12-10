use xrf_renderer_contract::{RenderAntialiasing, RenderFrameReport};

use crate::readout::developer_memory_line::DeveloperMemoryLine;
use crate::readout::developer_process_memory::DeveloperProcessMemory;

/// Renderer readout lines from a frame report, as xrf-editor's `RenderFrameReadout` builds them, the game's history
/// adding the 1% low: frame rate and its 1% low (else frame time), process and GPU memory (`DeveloperMemoryLine`), drawn
/// size and antialiasing, and any scene scaling.
pub struct DeveloperReadout;

impl DeveloperReadout {
  /// Returns the readout lines of `report` with `process` memory; one placeholder line before the first report. `p99` is
  /// the 99th percentile milliseconds between presented frames over the last seconds, shown as the 1% low frame rate in
  /// place of the frame time when told.
  pub fn get_lines(
    report: Option<&RenderFrameReport>,
    p99: Option<f32>,
    process: DeveloperProcessMemory,
  ) -> Vec<String> {
    let Some(report) = report else {
      return vec![String::from("Waiting for a frame")];
    };
    let rate: String = match p99 {
      Some(p99) => format!("{:.0} fps · 1% low {:.0}", report.frames_per_second, 1000.0 / p99),
      None => format!("{:.0} fps · {:.1} ms", report.frames_per_second, report.frame_time),
    };
    let mut lines: Vec<String> = vec![
      rate,
      DeveloperMemoryLine::of(process, &report.memory).describe(),
      format!(
        "{} × {} · {}",
        report.width,
        report.height,
        Self::get_antialiasing_name(report.antialiasing)
      ),
    ];

    lines.extend(Self::get_scaling_line(report));
    lines
  }

  /// Returns the scaling line when the scene renders or resolves at another size: the temporal resolve to the output,
  /// else FSR 1 to the view, omitting a target equal to the view size.
  fn get_scaling_line(report: &RenderFrameReport) -> Option<String> {
    let is_temporal: bool = report.antialiasing.is_temporal();
    let size = |width: u32, height: u32| format!("{width} × {height}");
    let target: String = if is_temporal {
      size(report.output_width, report.output_height)
    } else {
      size(report.width, report.height)
    };
    let is_scaled: bool = report.render_width > 0
      && (report.render_width != report.width
        || report.render_height != report.height
        || (is_temporal && report.output_width != report.width));

    if !is_scaled {
      return None;
    }

    let name: String = if is_temporal {
      format!(
        "{}{}",
        Self::get_antialiasing_name(report.antialiasing),
        if report.is_ray_reconstructed { " RR" } else { "" }
      )
    } else {
      String::from("FSR 1")
    };
    let source: String = size(report.render_width, report.render_height);
    let view: String = size(report.width, report.height);

    Some(if source == target || target == view {
      format!("{name} {source}")
    } else {
      format!("{name} {source} → {target}")
    })
  }

  /// Returns the antialiasing name shown by the readout and graphics panel.
  pub(crate) fn get_antialiasing_name(antialiasing: RenderAntialiasing) -> &'static str {
    match antialiasing {
      RenderAntialiasing::None => "No AA",
      RenderAntialiasing::Fxaa => "FXAA",
      RenderAntialiasing::Smaa => "SMAA",
      RenderAntialiasing::Taa => "TAA",
      RenderAntialiasing::Fsr => "FSR 3.1",
      RenderAntialiasing::Dlss => "DLSS",
    }
  }
}
