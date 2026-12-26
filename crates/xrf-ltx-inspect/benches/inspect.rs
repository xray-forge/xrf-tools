//! Benches of the configs explorer's reads: the inventory, the resolved index, 100 sections and a declaration search.
//!
//! They run over the generated tree of `xrf-ltx-project`'s bench: 8,000 sections in 321 configs.

use std::hint::black_box;

use xrf_bench::{Criterion, SyntheticConfigTree, bench_main};
use xrf_ltx_inspect::{LtxDeclarationQuery, LtxDeclarationReader, LtxInventory, LtxInventoryReader, LtxRootReader};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayCachePolicy, XrayLogicalPath, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

fn bench_inspect(criterion: &mut Criterion) {
  let tree: GeneratedTree = SyntheticConfigTree::write("xrf_ltx_inspect/bench_inspect").expect("a written tree");
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", tree.get_root()).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let project: LtxProject =
    LtxProject::open_at_search_opt(tree.get_root(), &search, None, LtxProjectOptions::new()).expect("a project");
  let source = project.document_source();
  let system: XrayLogicalPath = project.system_ltx_path().expect("a system path");
  let resolution = project.resolve_explained(&system).expect("a resolved system");
  let reader: LtxRootReader<'_> =
    LtxRootReader::new(system.as_str(), project.get_dialect().get_name(), &resolution, &source);
  let inventory: LtxInventory = LtxInventoryReader::new(&project, &source).read().expect("an inventory");
  let names: Vec<String> = (0..100)
    .map(|index| {
      SyntheticConfigTree::section_name(
        index % SyntheticConfigTree::GROUPS,
        index % SyntheticConfigTree::FILES,
        index % SyntheticConfigTree::SECTIONS,
      )
    })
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
    SyntheticConfigTree::CONFIGS,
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

bench_main!(bench_inspect);
