use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_job::{JobHandle, JobOutcome};
use xrf_vfs::{XraySearchPlan, XraySourceKind};

use crate::pack::config::ArchivePackConfig;
use crate::pack::events::{ArchivePackEmitter, ArchivePackEvent};
use crate::pack::source::{ArchivePackEntry, ArchivePackNameTable, ArchivePackPayloads};
use crate::pack::volume::ArchivePublishedSet;
use crate::pack::{ArchivePackResult, ArchivePacker};
use crate::patch::archive_patch_publication::ArchivePatchPublication;
use crate::patch::compare::ArchivePatchComparison;
use crate::patch::config::{ArchivePatchConfig, ArchivePatchScope};
use crate::patch::events::{ArchivePatchEmitter, ArchivePatchEvent};
use crate::patch::world::{ArchivePatchRole, ArchivePatchWorld};
use crate::patch::{ArchivePatchOptions, ArchivePatchResult};

/// Compares two roots and writes the added or modified target entries into patch volumes.
///
/// Mount the patch volumes after the base archives, so their entries win.
pub struct ArchivePatcher;

impl ArchivePatcher {
  /// Compares the two sides and writes the difference into volumes.
  pub fn patch(config: &ArchivePatchConfig) -> XrfResult<ArchivePatchResult> {
    Self::patch_opt(config, ArchivePatchOptions::default())
  }

  /// Compares the two sides without writing.
  pub fn compare(config: &ArchivePatchConfig) -> XrfResult<ArchivePatchResult> {
    Self::compare_opt(config, ArchivePatchOptions::default())
  }

  /// Compares the two sides and writes the difference into volumes, with the given run options.
  ///
  /// Replacing an existing set requires force. An unfinished run removes its volumes unless it was forced; a forced one
  /// cannot restore what it replaced.
  ///
  /// # Errors
  ///
  /// Returns an error for an invalid configuration, a side with no entry in scope, a volume registered outside
  /// gamedata, a destination inside either root, and any read or write failure.
  pub fn patch_opt(config: &ArchivePatchConfig, options: ArchivePatchOptions) -> XrfResult<ArchivePatchResult> {
    Self::run(config, &options, ArchivePatchIntent::Publish)
  }

  /// Compares the two sides without writing, with the given run options.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::patch_opt`], except those about the destination, which is not checked.
  pub fn compare_opt(config: &ArchivePatchConfig, options: ArchivePatchOptions) -> XrfResult<ArchivePatchResult> {
    Self::run(config, &options, ArchivePatchIntent::Compare)
  }

  fn run(
    config: &ArchivePatchConfig,
    options: &ArchivePatchOptions,
    intent: ArchivePatchIntent,
  ) -> XrfResult<ArchivePatchResult> {
    config.validate_for_patching()?;

    let started_at: Instant = Instant::now();
    let job: &JobHandle = &options.job;
    let emitter: ArchivePatchEmitter<'_> = ArchivePatchEmitter::new(
      options
        .listener
        .as_deref()
        .map(|listener| listener as &dyn Fn(&ArchivePatchEvent<'_>)),
    );
    let scope: ArchivePatchScope = config.to_scope()?;

    let sides: ArchivePatchSides = Self::mount_sides(config)?;

    if intent == ArchivePatchIntent::Publish {
      Self::require_destination_outside(config, &sides)?;
    }

    emitter.emit(ArchivePatchEvent::Settings {
      config,
      base_root: sides.base.get_root(),
      target_root: sides.target.get_root(),
    });

    let comparison: ArchivePatchComparison =
      ArchivePatchComparison::of(&sides.base, &sides.target, &scope, job, options.is_verifying_payload)?;

    Self::require_both_sides_hold_entries(config, &comparison, &sides, &scope)?;
    emitter.emit(ArchivePatchEvent::Comparison {
      added: &comparison.added,
      modified: &comparison.modified,
      carried: comparison.get_carried_count(),
      unchanged: comparison.unchanged,
      payloads_read: comparison.payloads_read,
    });

    let compare_duration: Duration = started_at.elapsed();
    let published_at: Instant = Instant::now();
    let publication: ArchivePatchPublication = if intent == ArchivePatchIntent::Compare || job.is_cancelled() {
      ArchivePatchPublication::Compared
    } else if comparison.get_carried_count() == 0 {
      ArchivePatchPublication::Unnecessary
    } else {
      ArchivePatchPublication::Published(Self::publish(config, &comparison, &sides.target, options, &emitter)?)
    };

    // Computed before the lists move into the result.
    let size_carried: u64 = comparison.get_carried_size();

    let result: ArchivePatchResult = ArchivePatchResult {
      outcome: Self::get_outcome(job, &publication),
      added: comparison.added,
      modified: comparison.modified,
      unchanged: comparison.unchanged,
      origins: comparison.origins.into_entries(),
      payloads_read: comparison.payloads_read,
      size_carried,
      pack_duration: if publication.is_published() {
        published_at.elapsed()
      } else {
        Duration::ZERO
      },
      publication,
      compare_duration,
      duration: started_at.elapsed(),
    };

    Ok(result)
  }

  /// Lists the volumes of this configuration's set that the destination already holds.
  ///
  /// # Errors
  ///
  /// Returns the error of a destination that cannot be listed.
  pub fn list_published_volumes(config: &ArchivePatchConfig) -> XrfResult<Vec<PathBuf>> {
    ArchivePacker::list_published_volumes(&config.to_publication())
  }

  /// Mounts both sides: the input against the target, or one input split into its archives and its loose files.
  ///
  /// The split reads `fsgame.ltx` only once, so both halves agree on what the installation declares.
  ///
  /// # Errors
  ///
  /// Returns planning and mount errors, including a side that mounted nothing.
  fn mount_sides(config: &ArchivePatchConfig) -> XrfResult<ArchivePatchSides> {
    let input: &Path = &config.input;

    match config.target.as_deref() {
      Some(target) => Ok(ArchivePatchSides {
        base: ArchivePatchWorld::mount(input, ArchivePatchRole::Base)?,
        target: ArchivePatchWorld::mount(target, ArchivePatchRole::Target)?,
      }),
      None => {
        let plan: XraySearchPlan = ArchivePatchWorld::plan(input, ArchivePatchRole::Base)?;
        let archived: XraySearchPlan = plan.of_kind(XraySourceKind::Archive);

        // Most likely a gamedata directory named instead of the game, so this says so before the general error for an
        // empty mount.
        if archived.count_sources() == 0 {
          return Err(XrfError::invalid(format!(
            "'{}' holds no archive volumes, so its loose files have nothing to override. Point at the game \
             installation instead, or name this tree as the target of one.",
            format_path(input)
          )));
        }

        Ok(ArchivePatchSides {
          base: ArchivePatchWorld::of_plan(&archived, input, ArchivePatchRole::Base)?,
          target: ArchivePatchWorld::of_plan(
            &plan.of_kind(XraySourceKind::Directory),
            input,
            ArchivePatchRole::Target,
          )?,
        })
      }
    }
  }

  /// Writes the added and modified entries with the packer's destination checks and rollback.
  fn publish(
    config: &ArchivePatchConfig,
    comparison: &ArchivePatchComparison,
    target: &ArchivePatchWorld,
    options: &ArchivePatchOptions,
    emitter: &ArchivePatchEmitter<'_>,
  ) -> XrfResult<ArchivePackResult> {
    let publication: ArchivePackConfig = config.to_publication();
    let carried: Vec<&str> = comparison.to_carried_names();
    let names: ArchivePackNameTable = ArchivePackNameTable::register(
      &publication,
      carried.iter().copied().map(ArchivePackEntry::of_mounted).collect(),
      ArchivePatchComparison::list_carried_directories(&carried),
    )?;

    let guarded: ArchivePublishedSet = ArchivePacker::guard_destination(&publication, options.is_forced)?;
    // The packer's events are passed on to the patch's listener.
    let forward = |event: &ArchivePackEvent<'_>| emitter.emit(ArchivePatchEvent::Pack(*event));
    let pack_emitter: ArchivePackEmitter<'_> = ArchivePackEmitter::new(
      emitter
        .is_listening()
        .then_some(&forward as &dyn Fn(&ArchivePackEvent<'_>)),
    );
    let written: XrfResult<ArchivePackResult> = ArchivePacker::write_set(
      &publication,
      &names,
      &ArchivePackPayloads::Mounted(target.get_search()),
      &options.job,
      &pack_emitter,
      ArchivePatchOptions::PHASE_PACK,
    );

    ArchivePacker::settle_publication(&publication, &guarded, written)
  }

  /// Returns the outcome of the run, which is cancelled whenever the job was.
  fn get_outcome(job: &JobHandle, publication: &ArchivePatchPublication) -> JobOutcome {
    if job.is_cancelled() {
      return JobOutcome::Cancelled;
    }

    publication
      .get_published()
      .map_or(JobOutcome::Completed, |published| published.outcome)
  }

  /// Refuses a destination inside the root of either side.
  ///
  /// Both halves of a split input have the same root, so the message calls it the game and not the base or target root.
  fn require_destination_outside(config: &ArchivePatchConfig, sides: &ArchivePatchSides) -> XrfResult<()> {
    for world in sides.both() {
      if !world.contains(&config.destination) {
        continue;
      }

      let inside: String = if config.is_splitting_input() {
        format!("the game '{}'", format_path(world.get_root()))
      } else {
        format!("the {} root '{}'", world.get_role(), format_path(world.get_root()))
      };

      return Err(XrfError::invalid(format!(
        "Destination '{}' is inside {inside}. A patch written into a tree it compares becomes part of that tree, so \
         the next run would read this run's own output as a difference. Write it elsewhere and copy it in.",
        format_path(&config.destination),
      )));
    }

    Ok(())
  }

  /// Refuses a side with no entry in scope, because every entry of the other side would count as a difference.
  fn require_both_sides_hold_entries(
    config: &ArchivePatchConfig,
    comparison: &ArchivePatchComparison,
    sides: &ArchivePatchSides,
    scope: &ArchivePatchScope,
  ) -> XrfResult<()> {
    for world in sides.both() {
      if comparison.get_listed_count(world.get_role()) > 0 {
        continue;
      }

      // An installation without loose files is a mod with no changes yet, not a mistyped path, so it gets its own
      // message.
      if config.is_splitting_input() && world.get_role() == ArchivePatchRole::Target {
        return Err(XrfError::invalid(format!(
          "The loose tree of '{}' holds no file to compare, so there is nothing to publish. Put the files you \
           changed into its 'gamedata' directory, or name a target to build the patch from somewhere else.",
          world.describe_root()
        )));
      }

      return Err(XrfError::invalid(if scope.is_narrowed() {
        format!(
          "The comparison scope matched no entry on the {} side ('{}'). A scope naming nothing on one side makes \
           every entry of the other a difference.",
          world.get_role(),
          world.describe_root()
        )
      } else {
        format!(
          "The {} root '{}' holds no entry to compare. Every entry of the other side would become a difference, \
           which is not a comparison.",
          world.get_role(),
          world.describe_root()
        )
      }));
    }

    Ok(())
  }
}

/// Whether a run writes the difference or only reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArchivePatchIntent {
  Compare,
  Publish,
}

/// Mounted sides of a comparison: the base that the patch overrides and the target that supplies its entries.
struct ArchivePatchSides {
  base: ArchivePatchWorld,
  target: ArchivePatchWorld,
}

impl ArchivePatchSides {
  /// Returns both sides, the base first.
  const fn both(&self) -> [&ArchivePatchWorld; 2] {
    [&self.base, &self.target]
  }
}
