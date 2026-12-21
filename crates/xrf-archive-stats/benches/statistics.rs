//! What a breakdown costs over as many files as an installation lists, for each of its two subjects.

use std::hint::black_box;
use std::path::PathBuf;
use std::sync::Arc;

use xrf_archive::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject, ArchiveVolumeContents,
  ArchiveVolumeFormat,
};
use xrf_archive_stats::{ArchiveStatistics, ArchiveStatisticsEntry, ArchiveWorldStatisticsEntry};
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_vfs::XrayAssetContainer;

/// Files a lookup reaches, about what the extended tree lists.
const FILES: usize = 100_000;

/// Volumes those files are spread over.
const VOLUMES: usize = 40;

/// One file in this many also has a copy the order hides.
const OVERRIDDEN: usize = 10;

const DIRECTORIES: [&str; 8] = [
  "configs", "levels", "meshes", "scripts", "shaders", "sounds", "spawns", "textures",
];

const EXTENSIONS: [&str; 10] = ["dds", "ogg", "ogf", "ltx", "xml", "script", "thm", "omf", "ogm", "geom"];

/// A world's file as a consumer retains it.
struct WorldFile {
  name: String,
  size_real: u64,
  container: XrayAssetContainer,
  shadowed: Vec<(XrayAssetContainer, u64)>,
}

impl ArchiveStatisticsEntry for WorldFile {
  fn get_name(&self) -> &str {
    &self.name
  }

  fn get_size_real(&self) -> u64 {
    self.size_real
  }
}

impl ArchiveWorldStatisticsEntry for WorldFile {
  fn get_container(&self) -> &XrayAssetContainer {
    &self.container
  }

  fn list_shadowed(&self) -> impl Iterator<Item = (&XrayAssetContainer, u64)> {
    self.shadowed.iter().map(|(container, size)| (container, *size))
  }
}

fn name_of(index: usize) -> String {
  format!(
    "{}\\group_{}\\file_{index}.{}",
    DIRECTORIES[index % DIRECTORIES.len()],
    index % 97,
    EXTENSIONS[index % EXTENSIONS.len()]
  )
}

/// Sizes spread over every band, in no order a sort could profit from.
fn size_of(index: usize) -> u32 {
  (index as u32).wrapping_mul(2_654_435_761) >> (index % 32)
}

fn volume_path(volume: usize) -> PathBuf {
  PathBuf::from(format!("C:/Games/Stalker/db/volume_{volume}.db0"))
}

/// One volume's share of the files, with a copy of every overridden file of the volume after it.
fn volume(volume: usize) -> ArchiveVolumeContents {
  let entries: Vec<ArchiveFileDescriptor> = (0..FILES)
    .filter(|index| index % VOLUMES == volume || (index % OVERRIDDEN == 0 && (index + 1) % VOLUMES == volume))
    .map(|index| {
      let size: u64 = u64::from(size_of(index));

      ArchiveFileDescriptor::new(0, Arc::from(name_of(index).as_str()), 0, size / 2, size)
    })
    .collect();

  ArchiveVolumeContents {
    descriptor: ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: entries.len(),
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::from("gamedata/"),
      mount_prefix: String::from("gamedata\\"),
      path: volume_path(volume),
      size_compressed: 0,
      size_real: 0,
    },
    entries,
    blocks: ArchiveBlockTable::default(),
  }
}

/// A file in the loose tree or in a volume, every [`OVERRIDDEN`]th one hiding a volume's copy.
fn world_file(index: usize) -> WorldFile {
  let archived: XrayAssetContainer = XrayAssetContainer::Archive {
    path: volume_path(index % VOLUMES),
  };
  let is_overridden: bool = index.is_multiple_of(OVERRIDDEN);
  let name: String = name_of(index);

  WorldFile {
    size_real: u64::from(size_of(index)),
    container: if is_overridden {
      XrayAssetContainer::Directory {
        root: PathBuf::from("C:/Games/Stalker/gamedata"),
        relative_path: PathBuf::from(&name),
      }
    } else {
      archived.clone()
    },
    shadowed: if is_overridden {
      vec![(archived, 1024)]
    } else {
      Vec::new()
    },
    name,
  }
}

fn bench_statistics(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("statistics");
  let project: ArchiveProject =
    ArchiveProject::from_volumes((0..VOLUMES).map(volume).collect(), PathBuf::from("C:/Games/Stalker/db"))
      .expect("the volumes merge");
  let files: Vec<WorldFile> = (0..FILES).map(world_file).collect();
  let mounts: Vec<String> = vec![String::from("gamedata"), String::from("db")];
  let sources: Vec<String> = std::iter::once(String::from("C:/Games/Stalker/gamedata"))
    .chain((0..VOLUMES).map(|volume| volume_path(volume).display().to_string()))
    .collect();

  for statistics in [
    ArchiveStatistics::of_volumes(&project),
    ArchiveStatistics::of_world(&files, &mounts, &sources),
  ] {
    assert_eq!(statistics.overview.total.files, FILES as u64);
    assert_eq!(statistics.origins.hidden.files, (FILES / OVERRIDDEN) as u64);
    assert_eq!(statistics.extensions.len(), EXTENSIONS.len());
  }

  group.throughput(Throughput::Elements(FILES as u64));
  group.bench_function("of_volumes", |bencher| {
    bencher.iter(|| ArchiveStatistics::of_volumes(black_box(&project)));
  });
  group.bench_function("of_world", |bencher| {
    bencher.iter(|| ArchiveStatistics::of_world(black_box(&files), &mounts, &sources));
  });
  group.finish();
}

bench_main!(bench_statistics);
