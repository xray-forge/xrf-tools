use std::sync::Arc;

use xrf_fs::format_path;
use xrf_output::{OutputKind, OutputOptions};

use crate::pack::events::ArchivePackPrinter;
use crate::patch::compare::ArchivePatchChange;
use crate::patch::events::{ArchivePatchEvent, ArchivePatchListener};
use crate::patch::world::ArchivePatchRole;

/// Prints a patch run as verbose lines: roots, settings, added and modified entries, and totals. [`ArchivePackPrinter`]
/// prints the volumes it writes.
pub struct ArchivePatchPrinter;

impl ArchivePatchPrinter {
  /// Maximum entries printed for each kind of change. The result keeps all of them.
  const ENTRY_CAP: usize = 40;

  /// Returns a listener printing every event to `output`, or `None` when verbose lines are not shown.
  pub fn new_listener(output: &OutputOptions) -> Option<ArchivePatchListener> {
    if !output.is_visible(OutputKind::Verbose) {
      return None;
    }

    let output: OutputOptions = output.clone();

    Some(Arc::new(move |event: &ArchivePatchEvent<'_>| {
      Self::print_event(event, &output);
    }))
  }

  /// Prints one event at verbose level.
  pub fn print_event(event: &ArchivePatchEvent<'_>, output: &OutputOptions) {
    match event {
      ArchivePatchEvent::Settings {
        config,
        base_root,
        target_root,
      } => {
        for (role, root) in [
          (ArchivePatchRole::Base, base_root),
          (ArchivePatchRole::Target, target_root),
        ] {
          xrf_output::verbose!(output, "{}: {}", role.as_label(), format_path(root));
        }

        xrf_output::verbose!(
          output,
          "Patch '{}', volume cap {}, {} scope prefix(es), {} ignored prefix(es), {} excluded extension(s)",
          config.name,
          ArchivePackPrinter::describe_volume_cap(&config.volume_settings),
          config.include.len(),
          config.ignore.len(),
          config.exclude_extensions.len()
        );
      }
      ArchivePatchEvent::Comparison {
        added,
        modified,
        carried,
        unchanged,
        payloads_read,
      } => {
        Self::print_class(output, "added", added);
        Self::print_class(output, "modified", modified);

        xrf_output::verbose!(
          output,
          "Compared: {carried} carried, {unchanged} unchanged, {payloads_read} payload(s) read to decide"
        );
      }
      ArchivePatchEvent::Pack(event) => ArchivePackPrinter::print_event(event, output),
    }
  }

  /// Prints the changes of one kind, at most [`Self::ENTRY_CAP`] of them.
  fn print_class(output: &OutputOptions, label: &str, changes: &[ArchivePatchChange]) {
    for change in changes.iter().take(Self::ENTRY_CAP) {
      xrf_output::verbose!(output, "  {label}: {}", change.name);
    }

    if changes.len() > Self::ENTRY_CAP {
      xrf_output::verbose!(
        output,
        "  {label}: and {} more, see the report",
        changes.len() - Self::ENTRY_CAP
      );
    }
  }
}
