use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_job::parallel::in_place_scope;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobOutcome, JobScope};

use crate::pack::config::{ArchivePackConfig, ArchiveVolumeExtension, ArchiveVolumeSettings};
use crate::pack::events::{ArchivePackEmitter, ArchivePackEvent};
use crate::pack::source::{
  ArchivePackEntry, ArchivePackNameTable, ArchivePackPayloads, ArchivePackSource, ArchivePackSourceCollector,
};
use crate::pack::volume::{ArchivePublishedSet, ArchiveSetFormat, ArchiveVolumeWriter, DbSetFormat, XrfdbSetFormat};
use crate::pack::{ArchivePackOptions, ArchivePackResult};
use crate::path::is_inside_directory;

/// Writes one volume set from a source tree.
pub struct ArchivePacker;

impl ArchivePacker {
  /// Maximum entries in one window, which limits it when they are too small to reach [`Self::WINDOW_SIZE`].
  const WINDOW_ENTRIES: usize = 4096;

  /// Maximum unpacked bytes of one window of entries encoded together, while another window waits to be written. A
  /// larger entry gets a window of its own.
  ///
  /// Packing takes as long at any size from 16 to 128 MB, but packing a whole gamedata into `.db` volumes peaks at 1.5
  /// times the memory with 128 MB.
  const WINDOW_SIZE: u64 = 32 * xrf_units::BYTES_PER_MEGABYTE;

  /// Packs the configured source into the volumes of one set.
  pub fn pack(config: &ArchivePackConfig) -> XrfResult<ArchivePackResult> {
    Self::pack_opt(config, ArchivePackOptions::default())
  }

  /// Lists the volumes of this configuration's set that the destination already holds.
  pub fn list_published_volumes(config: &ArchivePackConfig) -> XrfResult<Vec<PathBuf>> {
    Ok(ArchivePublishedSet::read(config)?.get_volumes().to_vec())
  }

  /// Packs the configured source with the given run options.
  pub fn pack_opt(config: &ArchivePackConfig, options: ArchivePackOptions) -> XrfResult<ArchivePackResult> {
    config.validate_for_packing()?;
    Self::require_destination_outside_source(config)?;

    let published: ArchivePublishedSet = Self::guard_destination(config, options.is_forced)?;

    Self::settle_publication(config, &published, Self::pack_into(config, &options))
  }

  /// Refuses a destination that is the source or lies inside it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both paths.
  fn require_destination_outside_source(config: &ArchivePackConfig) -> XrfResult<()> {
    if !is_inside_directory(&config.destination, &config.source) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "Destination '{}' is inside the source '{}'. Volumes written into the tree being packed become part of it, so the \
       next run would pack this run's own output. Write them beside the source instead, such as a 'db' directory next \
       to 'gamedata'.",
      format_path(&config.destination),
      format_path(&config.source),
    )))
  }

  /// Returns the volumes of this set in the destination, refusing them unless `is_forced`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for volumes the run may not replace, or for any volume of another format even when
  /// forced, and the error of a destination that cannot be listed.
  pub(crate) fn guard_destination(config: &ArchivePackConfig, is_forced: bool) -> XrfResult<ArchivePublishedSet> {
    let published: ArchivePublishedSet = ArchivePublishedSet::read(config)?;

    if let Some(volume) = published.get_other_format() {
      return Err(XrfError::invalid(format!(
        "Destination '{}' holds '{}', a volume of another format than '{}'. Archives of two formats in one directory \
         cannot be read, so neither could this set. Pack it into a directory of its own.",
        format_path(&config.destination),
        Self::describe_volume_name(volume),
        config.single_volume_name(),
      )));
    }

    if !published.is_empty() && !is_forced {
      return Err(Self::describe_refusal(config, &published));
    }

    Ok(published)
  }

  /// Removes the volumes of an unfinished run when `published` was empty, and clears them from its result.
  pub(crate) fn settle_publication(
    config: &ArchivePackConfig,
    published: &ArchivePublishedSet,
    mut outcome: XrfResult<ArchivePackResult>,
  ) -> XrfResult<ArchivePackResult> {
    // The destination held no volume of this set before the run, so every one there now belongs to the run.
    if published.is_empty() && !Self::is_completed(&outcome) {
      Self::remove_written_volumes(config);

      if let Ok(result) = outcome.as_mut() {
        result.volumes.clear();
        result.volumes_opened.clear();
      }
    }

    outcome
  }

  /// Runs the pack from the source walk to the named set.
  fn pack_into(config: &ArchivePackConfig, options: &ArchivePackOptions) -> XrfResult<ArchivePackResult> {
    let started_at: Instant = Instant::now();
    let job: &JobHandle = &options.job;
    let emitter: ArchivePackEmitter<'_> = ArchivePackEmitter::new(
      options
        .listener
        .as_deref()
        .map(|listener| listener as &dyn Fn(&ArchivePackEvent<'_>)),
    );

    emitter.emit(ArchivePackEvent::Settings(config));

    let source: ArchivePackSource = {
      let collecting: JobScope = job.enter(ArchivePackOptions::PHASE_COLLECT, None);

      ArchivePackSourceCollector::collect_opt(config, &collecting, emitter.is_listening())?
    };

    let collected_at: Duration = started_at.elapsed();

    emitter.emit(ArchivePackEvent::Selection {
      directories: source.names.get_directories(),
      excluded_directories: source.omitted.get_directories(),
      skipped_files: source.omitted.get_files(),
    });

    // xrCompress also refuses an empty file list.
    if source.names.get_files().is_empty() {
      return Err(XrfError::invalid(format!(
        "Nothing to pack from '{}': {} file(s) matched, {} skipped by the configured rules",
        format_path(&config.source),
        source.names.get_files().len(),
        source.omitted.get_count()
      )));
    }

    // Walking a large tree can take minutes, and nothing has been created yet, so cancelling here leaves no trace.
    if job.is_cancelled() {
      return Ok(Self::describe_cancelled(
        ArchivePackResult::default(),
        &source,
        started_at,
        collected_at,
      ));
    }

    let mut result: ArchivePackResult = Self::write_set(
      config,
      &source.names,
      &ArchivePackPayloads::Host,
      job,
      &emitter,
      ArchivePackOptions::PHASE_WRITE,
    )?;

    if result.outcome == JobOutcome::Cancelled {
      return Ok(Self::describe_cancelled(result, &source, started_at, collected_at));
    }

    let written_at: Duration = started_at.elapsed();

    result.files_skipped = source.omitted.get_count();
    result.textures_skipped = source.omitted.get_textures_count();

    result.measure(started_at, collected_at, written_at);

    Ok(result)
  }

  /// Takes the next window of entries off the front of `remaining`, or returns `None` when none are left.
  fn take_window<'e>(
    payloads: &ArchivePackPayloads<'_>,
    remaining: &mut &'e [ArchivePackEntry],
  ) -> Option<&'e [ArchivePackEntry]> {
    let mut size: u64 = 0;
    let count: usize = remaining
      .iter()
      .take(Self::WINDOW_ENTRIES)
      .take_while(|entry| {
        // An entry that cannot be measured counts as empty here and fails when it is read.
        size += payloads.read_size(entry).unwrap_or(0);

        size <= Self::WINDOW_SIZE
      })
      .count()
      .max(1);
    let (window, rest): (&[ArchivePackEntry], &[ArchivePackEntry]) = remaining.split_at_checked(count)?;

    *remaining = rest;

    Some(window)
  }

  /// Reads and encodes a window on every worker, returning one result per entry in order.
  fn encode_window<F: ArchiveSetFormat>(
    format: &F,
    payloads: &ArchivePackPayloads<'_>,
    window: &[ArchivePackEntry],
  ) -> Vec<XrfResult<F::Entry>> {
    window
      .par_iter()
      .map_init(F::Encoder::default, |encoder, entry| {
        format.encode(encoder, &entry.name, payloads.read(entry)?)
      })
      .collect()
  }

  /// Writes the entries of a name table into the destination's volume set.
  ///
  /// # Errors
  ///
  /// Returns an error for a volume cap the set cannot fit within, and for any read or write failure.
  pub(crate) fn write_set(
    config: &ArchivePackConfig,
    names: &ArchivePackNameTable,
    payloads: &ArchivePackPayloads<'_>,
    job: &JobHandle,
    emitter: &ArchivePackEmitter<'_>,
    write_phase: &'static str,
  ) -> XrfResult<ArchivePackResult> {
    let settings: &ArchiveVolumeSettings = &config.volume_settings;
    let directories: &[String] = names.get_directories();

    // The format checks the cap before anything is created, so a cap that cannot be met leaves no destination behind.
    match settings.volume_extension {
      ArchiveVolumeExtension::Db | ArchiveVolumeExtension::Xdb => Self::write_set_as(
        &DbSetFormat::new(settings, directories)?,
        config,
        names,
        payloads,
        job,
        emitter,
        write_phase,
      ),
      ArchiveVolumeExtension::Xrfdb => Self::write_set_as(
        &XrfdbSetFormat::new(settings, directories)?,
        config,
        names,
        payloads,
        job,
        emitter,
        write_phase,
      ),
    }
  }

  /// Writes the set of [`Self::write_set`] in one format.
  fn write_set_as<F: ArchiveSetFormat>(
    format: &F,
    config: &ArchivePackConfig,
    names: &ArchivePackNameTable,
    payloads: &ArchivePackPayloads<'_>,
    job: &JobHandle,
    emitter: &ArchivePackEmitter<'_>,
    write_phase: &'static str,
  ) -> XrfResult<ArchivePackResult> {
    xrf_fs::create_dir_all(&config.destination)?;

    let mut writer: ArchiveVolumeWriter<'_, F> = ArchiveVolumeWriter::open(config, emitter, payloads, format)?;

    {
      let writing: JobScope = job.enter(write_phase, Some(names.get_files().len() as u64));

      let mut remaining: &[ArchivePackEntry] = names.get_files();
      let mut window: Option<&[ArchivePackEntry]> = Self::take_window(payloads, &mut remaining);
      let mut encoded: Vec<XrfResult<F::Entry>> = match window {
        Some(window) => Self::encode_window(format, payloads, window),
        None => Vec::new(),
      };

      while let Some(placed) = window {
        let next: Option<&[ArchivePackEntry]> = Self::take_window(payloads, &mut remaining);
        let mut ahead: Vec<XrfResult<F::Entry>> = Vec::new();

        // This thread writes one window in order while the workers encode the next.
        let outcome: XrfResult<JobOutcome> = in_place_scope(|scope| {
          if let Some(next) = next {
            let ahead: &mut Vec<XrfResult<F::Entry>> = &mut ahead;

            scope.spawn(move |_| *ahead = Self::encode_window(format, payloads, next));
          }

          for (entry, encoded) in placed.iter().zip(encoded) {
            // Checked only between entries, so no payload is half written.
            if job.is_cancelled() {
              return Ok(JobOutcome::Cancelled);
            }

            job.set_detail(Some(entry.name.clone()));
            writer.write_entry(entry, &encoded?)?;
            writing.advance();
          }

          Ok(JobOutcome::Completed)
        });

        if outcome? == JobOutcome::Cancelled {
          let mut abandoned: ArchivePackResult = writer.abandon();

          abandoned.outcome = JobOutcome::Cancelled;

          return Ok(abandoned);
        }

        window = next;
        encoded = ahead;
      }
    }

    // Keeps the phase open until the function returns. `let _ =` would drop the scope at once.
    let _finalizing: JobScope = job.enter(ArchivePackOptions::PHASE_FINALIZE, None);

    job.set_detail(None);

    // The writer does not know the entry count, so it is set here; the caller adds the durations.
    let mut result: ArchivePackResult = writer.finish()?;

    result.files_total = names.get_files().len();

    // A set of one volume is published without an index.
    if let [only] = result.volumes.as_slice() {
      let renamed: PathBuf = config.destination.join(config.single_volume_name());

      xrf_fs::rename(only, &renamed)?;

      result.volumes = vec![renamed.clone()];
      result.volumes_opened = vec![renamed];
    }

    Ok(result)
  }

  /// Returns whether a run finished its work.
  fn is_completed(outcome: &XrfResult<ArchivePackResult>) -> bool {
    matches!(outcome, Ok(result) if result.outcome == JobOutcome::Completed)
  }

  /// Removes every volume of the set from the destination, logging a failure to list it.
  fn remove_written_volumes(config: &ArchivePackConfig) {
    match ArchivePublishedSet::read(config) {
      Ok(written) => written.remove_all(),
      Err(error) => log::warn!(
        "Could not list '{}' to remove what a failed archive pack wrote: {error}",
        format_path(&config.destination)
      ),
    }
  }

  /// Returns the error for a run that would replace an existing set.
  fn describe_refusal(config: &ArchivePackConfig, published: &ArchivePublishedSet) -> XrfError {
    let names: Vec<String> = published
      .get_volumes()
      .iter()
      .map(|volume| Self::describe_volume_name(volume))
      .collect();

    XrfError::invalid(format!(
      "Destination '{}' already holds {} volume(s) of the archive set '{}': {}. Packing replaces them and cannot put \
       them back if it fails partway, so publishing over them has to be asked for.",
      format_path(&config.destination),
      names.len(),
      config.single_volume_name(),
      names.join(", ")
    ))
  }

  fn describe_volume_name(volume: &Path) -> String {
    volume
      .file_name()
      .unwrap_or(volume.as_os_str())
      .to_string_lossy()
      .into_owned()
  }

  /// Returns the result of a cancelled run, with its counts and durations.
  fn describe_cancelled(
    mut result: ArchivePackResult,
    source: &ArchivePackSource,
    started_at: Instant,
    collected_at: Duration,
  ) -> ArchivePackResult {
    result.outcome = JobOutcome::Cancelled;
    result.files_total = source.names.get_files().len();
    result.files_skipped = source.omitted.get_count();
    result.textures_skipped = source.omitted.get_textures_count();

    result.measure_stopped(started_at, collected_at);

    result
  }
}
