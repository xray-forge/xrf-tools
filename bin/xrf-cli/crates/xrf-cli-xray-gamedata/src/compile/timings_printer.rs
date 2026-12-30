use xray_asset_pipeline::{GamedataCompileTimings, LevelPartTiming};
use xrf_collections::BTreeSet;
use xrf_output::OutputOptions;
use xrf_units::format_duration;

/// Printer of compile timings: a line per rule, a line per level part, and the reasons any rays were traced on the CPU
/// instead of a GPU.
pub(crate) struct TimingsPrinter;

impl TimingsPrinter {
  /// Prints `timings`, or nothing when no unit was timed.
  pub(crate) fn print(output: &OutputOptions, timings: &GamedataCompileTimings) {
    for (rule, timing) in &timings.rules {
      if let Some(slowest) = &timing.slowest {
        xrf_output::info!(
          output,
          "{}: {} unit(s) in {} of work, the slowest {slowest} in {}",
          rule.as_str(),
          timing.units,
          format_duration(timing.duration),
          format_duration(timing.slowest_duration)
        );
      }
    }

    for part in &timings.level_parts {
      xrf_output::info!(output, "{}", Self::describe(part));
    }

    let fallbacks: BTreeSet<&str> = timings
      .level_parts
      .iter()
      .flat_map(|part| &part.steps)
      .filter_map(|step| step.traced_on.as_ref()?.get_fallback())
      .collect();

    for reason in fallbacks {
      xrf_output::warning!(output, "Rays were traced on the CPU, as no GPU could: {reason}");
    }
  }

  /// Formats a level part: its start, its duration, and each step with the device that traced its rays.
  fn describe(part: &LevelPartTiming) -> String {
    let head: String = format!(
      "{} {} at {}: {}",
      part.level,
      part.part,
      format_duration(part.start),
      format_duration(part.duration)
    );
    let steps: Vec<String> = part
      .steps
      .iter()
      .map(|step| match &step.traced_on {
        Some(device) => format!(
          "{} {} on {device}",
          step.step.get_name(),
          format_duration(step.duration)
        ),
        None => format!("{} {}", step.step.get_name(), format_duration(step.duration)),
      })
      .collect();

    match steps.is_empty() {
      true => head,
      false => format!("{head} ({})", steps.join(", ")),
    }
  }
}
