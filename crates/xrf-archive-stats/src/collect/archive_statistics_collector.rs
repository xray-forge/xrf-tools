use std::cmp::Reverse;

use xrf_collections::HashMap;
use xrf_extension::XrayExtension;

use crate::collect::archive_statistics_entry::ArchiveStatisticsEntry;
use crate::report::archive_compression::ArchiveCompression;
use crate::report::archive_directory_usage::ArchiveDirectoryUsage;
use crate::report::archive_extension_usage::ArchiveExtensionUsage;
use crate::report::archive_largest_entry::ArchiveLargestEntry;
use crate::report::archive_measure::ArchiveMeasure;
use crate::report::archive_origins::ArchiveOrigins;
use crate::report::archive_overview::ArchiveOverview;
use crate::report::archive_size_band::ArchiveSizeBand;
use crate::report::archive_statistics::ArchiveStatistics;
use crate::report::archive_volume_summary::ArchiveVolumeSummary;

/// How many entries the largest-files part of the report names.
const LARGEST_ENTRIES: usize = 20;

/// One group of entries keyed by something read off a name, with the stored size only while every member had one.
#[derive(Default)]
struct ArchiveGroup {
  measure: ArchiveMeasure,
  size_compressed: Option<u64>,
}

impl ArchiveGroup {
  fn add(&mut self, size_real: u64, size_compressed: Option<u64>) {
    self.size_compressed = match (self.measure.is_empty(), self.size_compressed, size_compressed) {
      (true, _, stored) => stored,
      (false, Some(total), Some(stored)) => Some(total + stored),
      _ => None,
    };

    self.measure.add(size_real);
  }
}

/// Everything one walk of a subject's entries accumulates.
#[derive(Default)]
pub(crate) struct ArchiveStatisticsCollector<'a> {
  extensions: HashMap<Option<&'a str>, ArchiveGroup>,
  directories: HashMap<Option<&'a str>, ArchiveGroup>,
  bands: [ArchiveMeasure; ArchiveSizeBand::FLOORS.len()],
  /// Every file's unpacked size, kept so the median needs no second walk.
  sizes: Vec<u64>,
  largest: Vec<ArchiveLargestEntry>,
  total: ArchiveGroup,
  directory_count: u64,
  empty_files: u64,
  stored_uncompressed: u64,
}

impl<'a> ArchiveStatisticsCollector<'a> {
  /// Accumulates every entry of a subject.
  pub(crate) fn collect<E: ArchiveStatisticsEntry + 'a>(entries: impl Iterator<Item = &'a E>) -> Self {
    let mut collector: Self = Self::default();

    for entry in entries {
      collector.add(entry);
    }

    collector
  }

  /// Turns the walk into the report, completed by what only the subject itself knows: how many sources it counts,
  /// its volumes, and where its files come from.
  pub(crate) fn into_report(
    self,
    sources: u64,
    volumes: Option<Vec<ArchiveVolumeSummary>>,
    origins: ArchiveOrigins,
  ) -> ArchiveStatistics {
    ArchiveStatistics {
      // Read before the walk is taken apart: these borrow what the moves below consume.
      compression: self.to_compression(),
      sizes: self.to_size_bands(),
      overview: ArchiveOverview {
        total: self.total.measure,
        sources,
        directories: self.directory_count,
        empty_files: self.empty_files,
        largest_file: self.largest.first().map(|entry| entry.size_real).unwrap_or_default(),
        mean_file: self.total.measure.to_mean(),
        median_file: Self::find_median(self.sizes),
      },
      extensions: Self::list_extension_usage(self.extensions),
      directories: Self::list_directory_usage(self.directories),
      largest: self.largest,
      volumes,
      origins,
    }
  }

  fn add<E: ArchiveStatisticsEntry>(&mut self, entry: &'a E) {
    if entry.is_directory() {
      self.directory_count += 1;

      return;
    }

    let name: &str = entry.get_name();
    let size: u64 = entry.get_size_real();
    let stored: Option<u64> = entry.get_size_compressed();

    self.total.add(size, stored);
    self.sizes.push(size);
    self.bands[ArchiveSizeBand::index_of(size)].add(size);

    if size == 0 {
      self.empty_files += 1;
    }

    // A volume of either format keeps a payload compressed only where it shrank. Not a defect: the extended tree stores
    // every `geom`, `cform` and `ai` payload uncompressed.
    if stored == Some(size) {
      self.stored_uncompressed += 1;
    }

    self
      .extensions
      .entry(Self::extension_of(name))
      .or_default()
      .add(size, stored);
    self
      .directories
      .entry(Self::directory_of(name))
      .or_default()
      .add(size, stored);

    self.keep_if_largest(name, size, stored);
  }

  /// Keeps the running largest entries, bounded, rather than sorting every name once the walk is over.
  ///
  /// Equal sizes are ordered by name as every other part of the report is, so the same files are named whatever order
  /// the walk met them in.
  fn keep_if_largest(&mut self, name: &str, size_real: u64, size_compressed: Option<u64>) {
    let at: usize = self
      .largest
      .partition_point(|held| (Reverse(held.size_real), held.name.as_str()) < (Reverse(size_real), name));

    if at == LARGEST_ENTRIES {
      return;
    }

    self.largest.insert(
      at,
      ArchiveLargestEntry {
        name: name.to_string(),
        size_real,
        size_compressed,
      },
    );
    self.largest.truncate(LARGEST_ENTRIES);
  }

  /// The middle size, the upper of the two where there is an even count, or zero where there are none.
  fn find_median(mut sizes: Vec<u64>) -> u64 {
    if sizes.is_empty() {
      return 0;
    }

    let middle: usize = sizes.len() / 2;

    *sizes.select_nth_unstable(middle).1
  }

  fn to_size_bands(&self) -> Vec<ArchiveSizeBand> {
    self
      .bands
      .iter()
      .enumerate()
      .filter(|(_, measure)| !measure.is_empty())
      .map(|(band, measure)| ArchiveSizeBand {
        from: ArchiveSizeBand::FLOORS[band],
        to: ArchiveSizeBand::ceiling(band),
        measure: *measure,
      })
      .collect()
  }

  fn to_compression(&self) -> Option<ArchiveCompression> {
    self.total.size_compressed.map(|size_compressed| ArchiveCompression {
      size_compressed,
      size_real: self.total.measure.size_real,
      stored_uncompressed: self.stored_uncompressed,
    })
  }

  fn list_extension_usage(groups: HashMap<Option<&str>, ArchiveGroup>) -> Vec<ArchiveExtensionUsage> {
    Self::sort_heaviest_first(groups)
      .map(|(extension, group)| ArchiveExtensionUsage {
        is_declared: extension.is_some_and(|spelling| XrayExtension::parse(spelling).is_some()),
        extension: extension.map(str::to_string),
        measure: group.measure,
        size_compressed: group.size_compressed,
      })
      .collect()
  }

  fn list_directory_usage(groups: HashMap<Option<&str>, ArchiveGroup>) -> Vec<ArchiveDirectoryUsage> {
    Self::sort_heaviest_first(groups)
      .map(|(directory, group)| ArchiveDirectoryUsage {
        directory: directory.map(str::to_string),
        measure: group.measure,
        size_compressed: group.size_compressed,
      })
      .collect()
  }

  /// Heaviest first, with the key breaking ties so two readings of one subject order equal groups the same way.
  fn sort_heaviest_first(
    groups: HashMap<Option<&str>, ArchiveGroup>,
  ) -> impl Iterator<Item = (Option<&str>, ArchiveGroup)> {
    let mut groups: Vec<(Option<&str>, ArchiveGroup)> = groups.into_iter().collect();

    groups.sort_by(|(first_key, first), (second_key, second)| {
      second
        .measure
        .size_real
        .cmp(&first.measure.size_real)
        .then_with(|| first_key.cmp(second_key))
    });

    groups.into_iter()
  }

  /// The extension an engine path's last segment spells, as it spells it, or `None` when it has none.
  fn extension_of(name: &str) -> Option<&str> {
    let base: &str = name.rsplit(['\\', '/']).next()?;
    let dot: usize = base.rfind('.')?;

    (dot > 0).then(|| &base[dot + 1..]).filter(|it| !it.is_empty())
  }

  /// The first segment of an engine path, or `None` for a file sitting at the root.
  fn directory_of(name: &str) -> Option<&str> {
    let (directory, _) = name.split_once(['\\', '/'])?;

    (!directory.is_empty()).then_some(directory)
  }
}

#[cfg(test)]
mod tests {
  use super::{ArchiveGroup, ArchiveStatisticsCollector, LARGEST_ENTRIES};

  #[test]
  fn an_extension_is_read_off_the_last_segment() {
    assert_eq!(
      ArchiveStatisticsCollector::extension_of("textures\\wpn\\ak74.dds"),
      Some("dds")
    );
    assert_eq!(ArchiveStatisticsCollector::extension_of("ak74.dds"), Some("dds"));
    assert_eq!(
      ArchiveStatisticsCollector::extension_of("levels\\l01_escape\\level.geom"),
      Some("geom"),
      "a dotted directory above it does not decide the answer"
    );
  }

  #[test]
  fn a_name_without_an_extension_reports_none() {
    assert_eq!(ArchiveStatisticsCollector::extension_of("configs\\readme"), None);
    assert_eq!(
      ArchiveStatisticsCollector::extension_of("configs\\.gitignore"),
      None,
      "a leading dot is a name"
    );
    assert_eq!(
      ArchiveStatisticsCollector::extension_of("configs\\trailing."),
      None,
      "and a trailing dot spells nothing"
    );
  }

  #[test]
  fn a_directory_is_the_first_segment() {
    assert_eq!(
      ArchiveStatisticsCollector::directory_of("textures\\wpn\\ak74.dds"),
      Some("textures")
    );
    assert_eq!(
      ArchiveStatisticsCollector::directory_of("system.ltx"),
      None,
      "a file at the root sits in no directory"
    );
  }

  #[test]
  fn a_group_keeps_a_stored_size_only_while_every_member_supplies_one() {
    let mut group: ArchiveGroup = ArchiveGroup::default();

    group.add(100, Some(40));
    group.add(200, Some(60));

    assert_eq!(group.size_compressed, Some(100));

    group.add(300, None);

    assert_eq!(
      group.size_compressed, None,
      "a partial sum would pass for the whole group's"
    );

    group.add(400, Some(80));

    assert_eq!(group.size_compressed, None, "and a later member cannot bring it back");
    assert_eq!(group.measure.files, 4);
  }

  /// The order entries arrive in decides neither which equal sizes are named nor how they are listed.
  #[test]
  fn largest_entries_of_one_size_are_ordered_by_name() {
    let names: Vec<String> = (0..LARGEST_ENTRIES + 5)
      .map(|index| format!("file_{index:02}"))
      .collect();
    let list = |names: &mut dyn Iterator<Item = &String>| -> Vec<String> {
      let mut collector: ArchiveStatisticsCollector<'_> = ArchiveStatisticsCollector::default();

      for name in names {
        collector.keep_if_largest(name, 1024, None);
      }

      collector.largest.into_iter().map(|entry| entry.name).collect()
    };

    assert_eq!(list(&mut names.iter()), names[..LARGEST_ENTRIES]);
    assert_eq!(list(&mut names.iter().rev()), names[..LARGEST_ENTRIES]);
  }

  #[test]
  fn the_largest_entries_stay_bounded_and_ordered() {
    let mut collector: ArchiveStatisticsCollector<'_> = ArchiveStatisticsCollector::default();

    for size in 0..(LARGEST_ENTRIES as u64 + 5) {
      collector.keep_if_largest(&format!("file_{size}"), size, None);
    }

    let sizes: Vec<u64> = collector.largest.iter().map(|entry| entry.size_real).collect();

    assert_eq!(sizes.len(), LARGEST_ENTRIES);
    assert_eq!(sizes.first(), Some(&(LARGEST_ENTRIES as u64 + 4)), "largest first");
    assert!(
      sizes.windows(2).all(|pair| pair[0] > pair[1]),
      "and descending throughout"
    );
  }
}
