use std::borrow::Cow;
use std::path::Path;

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_vfs::XrayAssetContainer;

use crate::collect::archive_statistics_entry::ArchiveStatisticsEntry;
use crate::collect::archive_world_statistics_entry::ArchiveWorldStatisticsEntry;
use crate::report::archive_measure::ArchiveMeasure;
use crate::report::archive_origins::ArchiveOrigins;
use crate::report::archive_source_usage::ArchiveSourceUsage;

/// Winning and hidden copies counted so far for one source.
#[derive(Default)]
struct SourceTally {
  is_loose: bool,
  wins: ArchiveMeasure,
  hides: ArchiveMeasure,
}

/// Counts winning and hidden copies per source.
#[derive(Default)]
pub(crate) struct ArchiveOriginsCollector<'a> {
  origins: ArchiveOrigins,
  /// Tally of each source, keyed by its name in the report.
  tallies: HashMap<Cow<'a, str>, SourceTally>,
}

impl<'a> ArchiveOriginsCollector<'a> {
  /// Collects the origins of a mounted world, with `sources` in search priority order.
  pub(crate) fn collect_world<E: ArchiveWorldStatisticsEntry>(entries: &'a [E], sources: &[String]) -> ArchiveOrigins {
    let mut collector: Self = Self::default();

    for entry in entries.iter().filter(|entry| !entry.is_directory()) {
      let container: &XrayAssetContainer = entry.get_container();

      collector.add_winner(
        Self::source_of(container),
        Self::is_loose(container),
        entry.get_size_real(),
      );

      for (container, size) in entry.list_shadowed() {
        collector.add_hidden(Self::source_of(container), Self::is_loose(container), size);
      }
    }

    collector.into_origins(sources)
  }

  /// Collects the origins of a volume set, with the copies its merge hides.
  pub(crate) fn collect_volumes(project: &'a ArchiveProject) -> ArchiveOrigins {
    let mut collector: Self = Self::default();

    for descriptor in project.list_files().filter(|descriptor| !descriptor.is_directory()) {
      collector.add_winner(Self::volume_of(project, descriptor), false, descriptor.get_size_real());
    }

    for descriptor in project.list_shadowed() {
      collector.add_hidden(Self::volume_of(project, descriptor), false, descriptor.get_size_real());
    }

    // Reverse merge order, because a later volume wins and so has the higher priority.
    let sources: Vec<String> = project
      .list_archives()
      .iter()
      .rev()
      .map(|volume| volume.path.display().to_string())
      .collect();

    collector.into_origins(&sources)
  }

  /// Counts a winning entry for its source.
  fn add_winner(&mut self, source: Cow<'a, str>, is_loose: bool, size: u64) {
    if is_loose {
      self.origins.loose.add(size);
    } else {
      self.origins.archived.add(size);
    }

    self.tally(source, is_loose).wins.add(size);
  }

  /// Counts a hidden copy for its source.
  fn add_hidden(&mut self, source: Cow<'a, str>, is_loose: bool, size: u64) {
    self.origins.hidden.add(size);
    self.tally(source, is_loose).hides.add(size);
  }

  /// Returns the tally of a source, creating it when missing.
  fn tally(&mut self, source: Cow<'a, str>, is_loose: bool) -> &mut SourceTally {
    let tally: &mut SourceTally = self.tallies.entry(source).or_default();

    tally.is_loose = is_loose;

    tally
  }

  /// Builds the report with one row per source in the order given; sources missing from `sources` follow by name.
  fn into_origins(mut self, sources: &[String]) -> ArchiveOrigins {
    let mut named: Vec<String> = sources.to_vec();
    let mut unnamed: Vec<String> = self
      .tallies
      .keys()
      .filter(|source| !named.iter().any(|name| name == *source))
      .map(|source| source.to_string())
      .collect();

    // Sorted, because hash map order would make the report differ between runs.
    unnamed.sort();
    named.append(&mut unnamed);

    self.origins.sources = named
      .into_iter()
      .map(|source| {
        let tally: SourceTally = self.tallies.remove(source.as_str()).unwrap_or_default();

        ArchiveSourceUsage {
          source,
          is_loose: tally.is_loose,
          wins: tally.wins,
          hides: tally.hides,
        }
      })
      .collect();

    self.origins
  }

  /// Returns the path of the volume file holding an entry.
  fn volume_of(project: &'a ArchiveProject, descriptor: &ArchiveFileDescriptor) -> Cow<'a, str> {
    project
      .list_archives()
      .get(descriptor.volume as usize)
      .map_or(project.get_root(), |volume| volume.path.as_path())
      .to_string_lossy()
  }

  /// Returns the loose root or volume path a container names.
  fn source_of(container: &'a XrayAssetContainer) -> Cow<'a, str> {
    let path: &Path = match container {
      XrayAssetContainer::Directory { root, .. } => root,
      XrayAssetContainer::Archive { path } => path,
    };

    path.to_string_lossy()
  }

  fn is_loose(container: &XrayAssetContainer) -> bool {
    matches!(container, XrayAssetContainer::Directory { .. })
  }
}
