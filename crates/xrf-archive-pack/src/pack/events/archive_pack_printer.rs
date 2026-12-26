use std::path::Path;
use std::sync::Arc;

use xrf_output::{OutputKind, OutputOptions};
use xrf_units::{format_bytes, format_bytes_pair};

use crate::pack::ArchivePackEntryOutcome;
use crate::pack::config::{ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::events::{ArchivePackEvent, ArchivePackListener};

/// Prints a packing run as verbose lines, worded like xrCompress: settings, directories, omissions, entries and
/// volumes.
pub struct ArchivePackPrinter;

impl ArchivePackPrinter {
  /// Returns a listener printing every event to `output`, or `None` when verbose lines are not shown.
  pub fn new_listener(output: &OutputOptions) -> Option<ArchivePackListener> {
    if !output.is_visible(OutputKind::Verbose) {
      return None;
    }

    let output: OutputOptions = output.clone();

    Some(Arc::new(move |event: &ArchivePackEvent<'_>| {
      Self::print_event(event, &output);
    }))
  }

  /// Prints one event at verbose level.
  pub fn print_event(event: &ArchivePackEvent<'_>, output: &OutputOptions) {
    match *event {
      // Only the settings that explain later lines: why a file was stored or skipped, and where a volume was cut.
      ArchivePackEvent::Settings(config) => xrf_output::verbose!(
        output,
        "Pack mode: {}, volume cap {}, skip list {}, {} excluded extension(s)",
        match config.volume_settings.mode {
          ArchivePackMode::Compress => "compress",
          ArchivePackMode::Store => "store",
        },
        Self::describe_volume_cap(&config.volume_settings),
        if config.is_with_skip_list { "on" } else { "off" },
        config.exclude_extensions.len()
      ),
      // Printed as one block, so two runs are easy to compare.
      ArchivePackEvent::Selection {
        directories,
        excluded_directories,
        skipped_files,
      } => {
        for directory in directories {
          xrf_output::verbose!(output, "Directory: {directory}");
        }

        for directory in excluded_directories {
          xrf_output::verbose!(
            output,
            "Excluded directory: {} ({} rule)",
            directory.name,
            if directory.is_recursive { "recursive" } else { "shallow" }
          );
        }

        for file in skipped_files {
          xrf_output::verbose!(output, "Skipped: {} ({})", file.name, file.reason.as_label());
        }
      }
      ArchivePackEvent::Entry {
        name,
        outcome,
        size_real,
        size_compressed,
      } => Self::print_entry(output, name, outcome, size_real, size_compressed),
      ArchivePackEvent::VolumeOpened { path } => {
        xrf_output::verbose!(output, "Opened volume: {}", Self::get_volume_name(path));
      }
      ArchivePackEvent::VolumeClosed { path, size, entries } => xrf_output::verbose!(
        output,
        "Closed volume: {}, {}, {entries} entries",
        Self::get_volume_name(path),
        format_bytes(size)
      ),
    }
  }

  /// Returns the volume cap in words.
  pub(crate) fn describe_volume_cap(settings: &ArchiveVolumeSettings) -> String {
    settings
      .get_volume_cap()
      .map_or_else(|| String::from("none"), format_bytes)
  }

  fn print_entry(
    output: &OutputOptions,
    name: &str,
    outcome: ArchivePackEntryOutcome<'_>,
    size_real: u64,
    size_compressed: u64,
  ) {
    match outcome {
      ArchivePackEntryOutcome::Compressed => {
        let (real, compressed): (String, String) = format_bytes_pair(size_real, size_compressed);

        xrf_output::verbose!(
          output,
          "Compressed: {name}, {real} -> {compressed} ({:.1}%)",
          100.0 * size_compressed as f64 / size_real as f64
        );
      }
      ArchivePackEntryOutcome::Stored => {
        xrf_output::verbose!(output, "Stored: {name}, {}", format_bytes(size_real));
      }
      ArchivePackEntryOutcome::Reverted => {
        xrf_output::verbose!(
          output,
          "Reverted: {name}, {} (compression saved nothing)",
          format_bytes(size_real)
        );
      }
      ArchivePackEntryOutcome::Empty => {
        xrf_output::verbose!(output, "Empty: {name}");
      }
      ArchivePackEntryOutcome::Aliased { source } => {
        // xrCompress prints `ALIAS (<source>)` for this outcome.
        xrf_output::verbose!(output, "Aliased: {name} -> {source}");
      }
    }
  }

  /// Returns the file name of a volume.
  fn get_volume_name(path: &Path) -> String {
    path.file_name().map_or_else(
      || path.display().to_string(),
      |name| name.to_string_lossy().into_owned(),
    )
  }
}
