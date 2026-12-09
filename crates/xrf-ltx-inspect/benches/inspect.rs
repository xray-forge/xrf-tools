//! What the configs explorer's reads cost, over a tree made here.
//!
//! The tree is the one `xrf-ltx-project`'s bench builds: `system.ltx` including a base file and 40 group files of 8
//! configs, 8,000 sections in 321 files, served through a search that keeps parsed configs. Each bench is one request
//! the explorer makes: the inventory, the resolved root's index, 100 sections' values, and where a section is written.

use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_ltx_inspect::{LtxDeclarationQuery, LtxDeclarationReader, LtxInventory, LtxInventoryReader, LtxRootReader};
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
visual = dynamics\\items\\default

[base_weapon]:base_item
class = WP_AK74
ammo_mag_size = 30
";

fn tree() -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir("xrf_ltx_inspect/bench_inspect").expect("a tree root");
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

fn bench_inspect(criterion: &mut Criterion) {
  let root: PathBuf = tree();
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", &root).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let project: LtxProject =
    LtxProject::open_at_search_opt(&root, &search, None, LtxProjectOptions::new()).expect("a project");
  let source = project.document_source();
  let system: XrayLogicalPath = project.system_ltx_path().expect("a system path");
  let resolution = project.resolve_explained(&system).expect("a resolved system");
  let reader: LtxRootReader<'_> =
    LtxRootReader::new(system.as_str(), project.get_dialect().get_name(), &resolution, &source);
  let inventory: LtxInventory = LtxInventoryReader::new(&project, &source).read().expect("an inventory");
  let names: Vec<String> = (0..100)
    .map(|index| format!("item_{}_{}_{}", index % GROUPS, index % FILES, index % SECTIONS))
    .collect();
  let requested: Vec<&str> = names.iter().map(String::as_str).collect();
  let query: LtxDeclarationQuery = LtxDeclarationQuery {
    section: Some(String::from("base_weapon")),
    field: None,
    value: None,
    is_section_case_folded: false,
  };

  assert_eq!(
    inventory.files.len(),
    1 + 1 + GROUPS * (FILES + 1),
    "every config listed"
  );
  assert_eq!(
    reader.read_sections(&requested).expect("sections").len(),
    requested.len(),
    "every section read"
  );

  let mut group = criterion.benchmark_group("inspect");

  group.bench_function("inventory", |bencher| {
    bencher.iter(|| black_box(LtxInventoryReader::new(&project, &source).read().expect("an inventory")));
  });
  group.bench_function("index", |bencher| {
    bencher.iter(|| black_box(reader.read_index().expect("an index")));
  });
  group.bench_function("sections", |bencher| {
    bencher.iter(|| black_box(reader.read_sections(black_box(&requested)).expect("sections")));
  });
  group.bench_function("declaration", |bencher| {
    bencher.iter(|| {
      black_box(
        LtxDeclarationReader::new(&inventory, &source)
          .search(black_box(&query))
          .expect("a search"),
      )
    });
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
  targets = bench_inspect
}
criterion_main!(benches);
