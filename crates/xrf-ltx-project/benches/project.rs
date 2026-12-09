//! What opening, resolving and verifying a config project costs, over a tree made here.
//!
//! The tree is shaped like a modded `configs`: `system.ltx` includes a base file and 40 group files, each including 8
//! configs of 25 sections that inherit from the bases, 8,000 sections in 321 files. It is served through a search that
//! keeps parsed configs, as the editor's and the game's do, so after the first open a figure is the project's own work,
//! not the disk.

use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayCachePolicy, XrayLogicalPath, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

const GROUPS: usize = 40;
const FILES: usize = 8;
const SECTIONS: usize = 25;

fn write(root: &Path, relative: &str, contents: &str) {
  let path: PathBuf = root.join(relative.replace('\\', "/"));

  fs::create_dir_all(path.parent().expect("a file sits in a directory")).expect("a creatable directory");
  fs::write(path, contents).expect("a writable config");
}

/// One config of a group: sections inheriting the bases, each overriding some of their fields.
fn config(group: usize, file: usize) -> String {
  let mut text: String = String::new();

  for section in 0..SECTIONS {
    let base: &str = if section % 2 == 0 { "base_item" } else { "base_weapon" };

    writeln!(text, "[item_{group}_{file}_{section}]:{base}").expect("a written section");
    writeln!(text, "inv_name = st_item_{group}_{file}_{section}").expect("a written field");
    writeln!(text, "cost = {}", group * 100 + section).expect("a written field");
    writeln!(text, "inv_weight = {file}.{section}").expect("a written field");
    writeln!(text, "visual = dynamics\\items\\item_{section}").expect("a written field");
    writeln!(text, "upgrades = up_{group}_a, up_{group}_b, up_{group}_c\n").expect("a written field");
  }

  text
}

const BASES: &str = "[base_item]
class = II_ATTCH
cost = 10
inv_weight = 0.5
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1
visual = dynamics\\items\\default
description = st_default_descr

[base_weapon]:base_item
class = WP_AK74
fire_modes = 1, -1
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
ammo_mag_size = 30
rpm = 600
";

/// The tree, written once under the generated test resources.
fn tree() -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir("xrf_ltx_project/bench_project").expect("a tree root");
  let mut system: String = String::from("#include \"bases.ltx\"\n");

  write(&root, "bases.ltx", BASES);

  for group in 0..GROUPS {
    let includes: String = (0..FILES)
      .map(|file| format!("#include \"group_{group:02}\\file_{file}.ltx\"\n"))
      .collect();

    write(&root, &format!("items\\group_{group:02}.ltx"), &includes);

    for file in 0..FILES {
      write(
        &root,
        &format!("items\\group_{group:02}\\file_{file}.ltx"),
        &config(group, file),
      );
    }

    writeln!(system, "#include \"items\\group_{group:02}.ltx\"").expect("a written include");
  }

  write(&root, "system.ltx", &system);

  root
}

fn bench_project(criterion: &mut Criterion) {
  let root: PathBuf = tree();
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", &root).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let open = || LtxProject::open_at_search_opt(&root, &search, None, LtxProjectOptions::new()).expect("a project");
  let project: LtxProject = open();
  let system: XrayLogicalPath = project.system_ltx_path().expect("a system path");
  let sections: usize = project.read_resolution(&system).expect("a resolved system").ltx.len();

  assert_eq!(sections, GROUPS * FILES * SECTIONS + 2, "every section resolved");
  assert!(
    project.verify_entries().expect("a verification").findings.is_empty(),
    "a clean tree"
  );

  let mut group = criterion.benchmark_group("project");

  group.throughput(Throughput::Elements(sections as u64));
  group.bench_function("open", |bencher| {
    bencher.iter(|| black_box(open()));
  });
  group.bench_function("resolve", |bencher| {
    bencher.iter(|| black_box(project.read_resolution(black_box(&system)).expect("a resolved system")));
  });
  group.bench_function("resolve_explained", |bencher| {
    bencher.iter(|| {
      black_box(
        project
          .resolve_explained(black_box(&system))
          .expect("a resolved system"),
      )
    });
  });
  group.bench_function("verify", |bencher| {
    bencher.iter(|| black_box(project.verify_entries().expect("a verification")));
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
  targets = bench_project
}
criterion_main!(benches);
