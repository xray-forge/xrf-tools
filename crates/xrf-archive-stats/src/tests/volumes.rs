use std::path::PathBuf;
use std::sync::Arc;

use xrf_archive::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject, ArchiveVolumeContents,
  ArchiveVolumeFormat,
};

use crate::report::archive_compression::ArchiveCompression;
use crate::report::archive_extension_usage::ArchiveExtensionUsage;
use crate::report::archive_statistics::ArchiveStatistics;
use crate::report::archive_volume_summary::ArchiveVolumeSummary;

fn descriptor(name: &str, size_real: u64, size_compressed: u64, is_directory: bool) -> ArchiveFileDescriptor {
  let mut descriptor: ArchiveFileDescriptor =
    ArchiveFileDescriptor::new(0, Arc::from(name), 0, size_compressed, size_real);

  descriptor.is_directory = is_directory;

  descriptor
}

/// A volume holding one of each thing a breakdown has to treat differently.
fn textures_volume() -> ArchiveVolumeContents {
  ArchiveVolumeContents {
    descriptor: ArchiveDescriptor {
      created_at: None,
      modified_at: Some(1_700_000_000_000),
      entries: 7,
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::from("gamedata/"),
      mount_prefix: String::from("gamedata\\"),
      path: PathBuf::from("C:/game/db/textures.db0"),
      size_compressed: 11_876,
      size_real: 15_848,
    },
    entries: vec![
      descriptor("textures\\wpn\\ak74.dds", 4096, 2048, false),
      descriptor("textures\\wpn\\pm.dds", 2048, 1024, false),
      descriptor("configs\\system.ltx", 1000, 100, false),
      descriptor("sounds\\ambient.ogg", 8192, 8192, false),
      descriptor("readme", 0, 0, false),
      descriptor("meshes\\actor.mdl", 512, 512, false),
      descriptor("textures\\", 0, 0, true),
    ],
    blocks: ArchiveBlockTable::default(),
  }
}

/// A volume set of [`textures_volume`] alone.
fn project() -> ArchiveProject {
  ArchiveProject::from_volumes(vec![textures_volume()], PathBuf::from("C:/game/db")).expect("the fixture merges")
}

fn row<'a>(rows: &'a [ArchiveExtensionUsage], extension: Option<&str>) -> &'a ArchiveExtensionUsage {
  rows
    .iter()
    .find(|row| row.extension.as_deref() == extension)
    .expect("the extension is reported")
}

#[test]
fn an_overview_counts_files_and_leaves_directories_out_of_the_bytes() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  assert_eq!(statistics.overview.total.files, 6, "the directory entry is not a file");
  assert_eq!(statistics.overview.directories, 1);
  assert_eq!(
    statistics.overview.total.size_real,
    4096 + 2048 + 1000 + 8192 + 512,
    "and holds no bytes to count"
  );
  assert_eq!(statistics.overview.sources, 1, "one volume answered");
  assert_eq!(statistics.overview.empty_files, 1, "the zero-length file is named");
  assert_eq!(statistics.overview.largest_file, 8192);
}

#[test]
fn an_undeclared_spelling_is_reported_as_itself() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  // `mdl` is a spelling the workspace trees ship and the extension vocabulary does not declare: folding it into an
  // `Other` row would hide the one row worth acting on.
  let undeclared: &ArchiveExtensionUsage = row(&statistics.extensions, Some("mdl"));

  assert!(!undeclared.is_declared, "the vocabulary does not declare it");
  assert_eq!(undeclared.measure.files, 1);

  assert!(row(&statistics.extensions, Some("dds")).is_declared);
  assert!(row(&statistics.extensions, Some("ltx")).is_declared);
}

#[test]
fn a_name_without_an_extension_gets_its_own_row() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());
  let none: &ArchiveExtensionUsage = row(&statistics.extensions, None);

  assert_eq!(none.measure.files, 1);
  assert!(
    !none.is_declared,
    "nothing to recognize is not the same as something unrecognized"
  );
}

#[test]
fn extensions_are_ordered_by_bytes_and_sum_back_to_the_total() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  assert_eq!(
    statistics
      .extensions
      .iter()
      .map(|row| row.extension.as_deref())
      .collect::<Vec<Option<&str>>>(),
    vec![Some("ogg"), Some("dds"), Some("ltx"), Some("mdl"), None],
    "heaviest first: one ogg outweighs two dds, which is the ordering a count column would invert"
  );

  assert_eq!(
    statistics
      .extensions
      .iter()
      .map(|row| row.measure.size_real)
      .sum::<u64>(),
    statistics.overview.total.size_real,
    "every byte is in exactly one row"
  );
  assert_eq!(
    statistics.extensions.iter().map(|row| row.measure.files).sum::<u64>(),
    statistics.overview.total.files
  );
}

#[test]
fn directories_group_by_the_first_segment_and_a_root_file_sits_in_none() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  let directories: Vec<Option<&str>> = statistics
    .directories
    .iter()
    .map(|row| row.directory.as_deref())
    .collect();

  assert_eq!(
    directories,
    vec![Some("sounds"), Some("textures"), Some("configs"), Some("meshes"), None]
  );
  assert_eq!(
    statistics.directories.iter().map(|row| row.measure.files).sum::<u64>(),
    statistics.overview.total.files,
    "every file is in exactly one directory row"
  );
}

#[test]
fn compression_reads_the_stored_sizes_the_format_records() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());
  let compression: ArchiveCompression = statistics.compression.expect("a volume set records stored sizes");

  // The zero-length file adds nothing to either total, yet still counts as stored uncompressed below.
  assert_eq!(compression.size_compressed, 2048 + 1024 + 100 + 8192 + 512);
  assert_eq!(compression.size_real, statistics.overview.total.size_real);
  assert_eq!(
    compression.stored_uncompressed, 3,
    "the ogg, the mdl and the empty file are each stored at their own size"
  );
}

#[test]
fn a_volume_row_reads_the_volume_descriptor_rather_than_recounting_the_merged_table() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());
  let volumes: Vec<ArchiveVolumeSummary> = statistics.volumes.expect("a volume set has volumes");

  assert_eq!(volumes.len(), 1);
  assert_eq!(volumes[0].entries, 7, "including the directory entry the table holds");
  assert_eq!(volumes[0].modified_at, Some(1_700_000_000_000));
  assert_eq!(volumes[0].path, PathBuf::from("C:/game/db/textures.db0"));
}

#[test]
fn a_volume_set_answers_where_its_entries_come_from() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  // A volume set is an ordered stack of volumes exactly as a world is an ordered stack of mounts, so it answers the
  // same question. Nothing here is loose, which is a fact rather than a gap.
  assert!(statistics.origins.loose.is_empty());
  assert_eq!(statistics.origins.archived, statistics.overview.total);
  assert!(
    statistics.origins.hidden.is_empty(),
    "this set merged nothing away, so it hides nothing"
  );

  assert_eq!(
    statistics
      .origins
      .sources
      .iter()
      .map(|source| source.source.as_str())
      .collect::<Vec<&str>>(),
    vec!["C:/game/db/textures.db0"]
  );
  assert!(
    statistics.origins.sources.iter().all(|source| !source.is_loose),
    "a volume set has no loose source"
  );
}

#[test]
fn a_volume_set_reports_the_copies_its_merge_displaced() {
  // A base volume behind the textures volume, holding the copy a patch displaced in it.
  let base: ArchiveVolumeContents = ArchiveVolumeContents {
    descriptor: ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 1,
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::from("gamedata/"),
      mount_prefix: String::from("gamedata\\"),
      path: PathBuf::from("C:/game/db/base.db0"),
      size_compressed: 100,
      size_real: 900,
    },
    entries: vec![descriptor("configs\\system.ltx", 900, 100, false)],
    blocks: ArchiveBlockTable::default(),
  };
  let project: ArchiveProject =
    ArchiveProject::from_volumes(vec![base, textures_volume()], PathBuf::from("C:/game/db")).expect("the set merges");

  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project);

  // Counted apart from the totals: the merged table never held it, so no other section can see it.
  assert_eq!(statistics.origins.hidden.files, 1);
  assert_eq!(statistics.origins.hidden.size_real, 900);
  assert_eq!(statistics.origins.archived, statistics.overview.total);

  // Reverse merge order, so the volume that wins leads and the one it buried sits under it.
  assert_eq!(
    statistics
      .origins
      .sources
      .iter()
      .map(|source| (source.source.as_str(), source.wins.files, source.hides.files))
      .collect::<Vec<(&str, u64, u64)>>(),
    vec![("C:/game/db/textures.db0", 6, 0), ("C:/game/db/base.db0", 0, 1)]
  );
}

#[test]
fn largest_entries_are_ordered_and_addressed_by_engine_path() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  assert_eq!(
    statistics
      .largest
      .iter()
      .map(|entry| entry.name.as_str())
      .collect::<Vec<&str>>(),
    vec![
      "sounds\\ambient.ogg",
      "textures\\wpn\\ak74.dds",
      "textures\\wpn\\pm.dds",
      "configs\\system.ltx",
      "meshes\\actor.mdl",
      "readme"
    ]
  );
}

#[test]
fn size_bands_omit_what_nothing_fell_into_and_keep_empty_files_apart() {
  let statistics: ArchiveStatistics = ArchiveStatistics::of_volumes(&project());

  assert_eq!(
    statistics.sizes.first().map(|band| (band.from, band.measure.files)),
    Some((0, 1)),
    "the zero-length file is its own band"
  );
  assert!(
    statistics.sizes.iter().all(|band| !band.measure.is_empty()),
    "a band nothing fell into is not reported"
  );
  assert_eq!(
    statistics.sizes.iter().map(|band| band.measure.files).sum::<u64>(),
    statistics.overview.total.files
  );
}
