//! What checking and rendering a host path costs, per name taken from data.
//!
//! Writing below a destination, staging and replacing files are the filesystem's cost, not this crate's, and have no
//! bench.

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_utils::{HostFileName, HostRelativePath, format_path, format_portable_path, resolve_absolute_path};

/// Names per iteration, about an archive's entries in one directory tree.
const ITEMS: usize = 4096;

/// Entry names as an archive or a level's sources spell them.
fn entry_names() -> Vec<String> {
  (0..ITEMS)
    .map(|index| format!("meshes\\dynamics\\weapons\\wpn_{index}\\wpn_{index}_hud.ogf"))
    .collect()
}

fn bench_host_path(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("host_path");
  let names: Vec<String> = entry_names();
  let file_names: Vec<String> = (0..ITEMS).map(|index| format!("ui_icon_{index}.dds")).collect();
  let paths: Vec<HostRelativePath> = names
    .iter()
    .map(|name| HostRelativePath::new(name, "Entry").expect("a safe relative path"))
    .collect();
  let relative: Vec<PathBuf> = paths
    .iter()
    .map(|path| PathBuf::from("out").join("..").join(path.as_path()))
    .collect();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("relative_path_new", |bencher| {
    bencher.iter(|| {
      names
        .iter()
        .map(|name| {
          HostRelativePath::new(black_box(name), "Entry")
            .expect("a safe relative path")
            .is_empty()
        })
        .filter(|is_empty| !is_empty)
        .count()
    });
  });
  group.bench_function("file_name_new", |bencher| {
    bencher.iter(|| {
      file_names
        .iter()
        .map(|name| {
          HostFileName::new(black_box(name), "Sprite")
            .expect("one file name")
            .as_str()
            .len()
        })
        .sum::<usize>()
    });
  });
  group.bench_function("format_path", |bencher| {
    bencher.iter(|| {
      paths
        .iter()
        .map(|path| format_path(black_box(path.as_path())).to_string().len())
        .sum::<usize>()
    });
  });
  group.bench_function("format_portable_path", |bencher| {
    bencher.iter(|| {
      paths
        .iter()
        .map(|path| format_portable_path(black_box(path.as_path())).len())
        .sum::<usize>()
    });
  });
  group.bench_function("resolve_absolute_path", |bencher| {
    bencher.iter(|| {
      relative
        .iter()
        .map(|path| {
          resolve_absolute_path(black_box(path))
            .expect("resolves")
            .as_os_str()
            .len()
        })
        .sum::<usize>()
    });
  });

  group.finish();
}

criterion_group!(benches, bench_host_path);
criterion_main!(benches);
