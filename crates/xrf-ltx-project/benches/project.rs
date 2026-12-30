//! Cost of opening, resolving and verifying a generated config project.
//!
//! The tree is shaped like a modded `configs`: `system.ltx` includes a base file and 40 group files, each including 8
//! configs of 25 sections that inherit from the bases and their schemas, 8,000 sections in 363 files. Its search keeps
//! parsed configs, so only the first open reads the disk.

use std::hint::black_box;

use xrf_bench::{Criterion, SyntheticConfigTree, Throughput, bench_main};
use xrf_ltx_project::{LtxProject, LtxProjectOptions, LtxProjectVerifyResult};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayCachePolicy, XrayLogicalPath, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

fn bench_project(criterion: &mut Criterion) {
  let tree: GeneratedTree = SyntheticConfigTree::write("xrf_ltx_project/bench_project").expect("a written tree");
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", tree.get_root()).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let open =
    || LtxProject::open_at_search_opt(tree.get_root(), &search, None, LtxProjectOptions::new()).expect("a project");
  let project: LtxProject = open();
  let system: XrayLogicalPath = project.system_ltx_path().expect("a system path");
  let sections: usize = project.read_resolution(&system).expect("a resolved system").ltx.len();

  assert_eq!(
    sections,
    SyntheticConfigTree::RESOLVED_SECTIONS,
    "every section resolved"
  );

  let verified: LtxProjectVerifyResult = project.verify_entries().expect("a verification");

  assert_eq!(
    verified.checked_sections,
    SyntheticConfigTree::RESOLVED_SECTIONS,
    "every section checked"
  );
  assert!(verified.findings.is_empty(), "a clean tree");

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

bench_main!(bench_project);
