use std::collections::BTreeSet;

use xrf_asset_pipeline::{GamedataCompileTimings, LevelPartTiming};
use xrf_output::OutputOptions;
use xrf_units::format_duration;

/// Prints where a compile's time went: a line for each rule's units, and one for each level's part it settled, then
/// why any of its rays were traced on the CPU in a GPU's place.
pub(crate) struct TimingsPrinter;

impl TimingsPrinter {
  /// Prints `timings`, or nothing where nothing settled.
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

  /// A level's part: when it started, how long it took, and each step with where its rays were traced.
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
