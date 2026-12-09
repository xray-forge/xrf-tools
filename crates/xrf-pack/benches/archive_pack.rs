//! What packing a tree and comparing two trees for a patch cost, over trees made here.
//!
//! The tree holds 512 configs, which the packer compresses (LZHUF), and 512 textures, which it stores, each a few
//! kilobytes, about a mod's `configs` beside a texture pack. The patch compares that tree with a copy where every tenth
//! file changed, as a mod's update does; equality is by size and CRC32, which reads every loose file.

use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_pack::{ArchivePackConfig, ArchivePacker, ArchivePatchConfig, ArchivePatchResult, ArchivePatcher};
use xrf_testing::GeneratedResources;

/// Configs and textures the tree holds, each.
const FILES: usize = 512;

/// A config's text: sections of fields, as compressible as real configs.
fn config(index: usize, revision: usize) -> String {
  (0..40)
    .map(|section| {
      format!(
        "[item_{index}_{section}]:base_item\ninv_name = st_item_{index}_{section}\ncost = {}\ninv_weight = 0.{section}\n\n",
        index * 10 + section + revision
      )
    })
    .collect()
}

/// A texture's bytes: a header-sized prefix and a body that does not compress, as DXT data does not.
fn texture(index: usize, revision: usize) -> Vec<u8> {
  (0..4096_u32)
    .map(|at| (at.wrapping_mul(2_654_435_761).wrapping_add(index as u32) >> 24) as u8 ^ revision as u8)
    .collect()
}

fn write_tree(root: &Path, changed_every: Option<usize>) {
  for index in 0..FILES {
    let revision: usize = changed_every.filter(|every| index % every == 0).map_or(0, |_| 1);
    let configs: PathBuf = root.join("configs").join(format!("group_{:02}", index % 16));
    let textures: PathBuf = root.join("textures").join(format!("set_{:02}", index % 16));

    fs::create_dir_all(&configs).expect("a config directory");
    fs::create_dir_all(&textures).expect("a texture directory");
    fs::write(configs.join(format!("items_{index:03}.ltx")), config(index, revision)).expect("a config");
    fs::write(textures.join(format!("item_{index:03}.dds")), texture(index, revision)).expect("a texture");
  }
}

fn reset(path: &Path) {
  if path.exists() {
    fs::remove_dir_all(path).expect("a destination can be emptied");
  }
}

fn bench_pack(criterion: &mut Criterion) {
  let base: PathBuf = GeneratedResources::create_dir("bench/archive_pack/base").expect("a base tree");
  let target: PathBuf = GeneratedResources::create_dir("bench/archive_pack/target").expect("a target tree");
  let packed: PathBuf = GeneratedResources::path("bench/archive_pack/db");
  let patches: PathBuf = GeneratedResources::path("bench/archive_pack/patches");

  write_tree(&base, None);
  write_tree(&target, Some(10));
  reset(&packed);

  let compare: ArchivePatchConfig = ArchivePatchConfig::new(&base, &patches, "patch").with_target(&target);
  let preview: ArchivePatchResult = ArchivePatcher::compare(&compare).expect("a comparison");

  assert_eq!(
    preview.modified.len(),
    2 * FILES.div_ceil(10),
    "every tenth file of each kind changed"
  );
  assert_eq!(
    ArchivePacker::pack(&ArchivePackConfig::new(&base, &packed, "bench"))
      .expect("a packed tree")
      .files_total,
    2 * FILES,
    "every file packed"
  );

  let mut group = criterion.benchmark_group("archive_pack");

  group.sample_size(10);
  group.throughput(Throughput::Elements((2 * FILES) as u64));
  group.bench_function("pack", |bencher| {
    bencher.iter_batched(
      || reset(&packed),
      |()| black_box(ArchivePacker::pack(&ArchivePackConfig::new(&base, &packed, "bench")).expect("a packed tree")),
      BatchSize::PerIteration,
    );
  });
  group.bench_function("compare", |bencher| {
    bencher.iter(|| black_box(ArchivePatcher::compare(black_box(&compare)).expect("a comparison")));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_pack
}
criterion_main!(benches);
