//! What listing a tree's items costs once its configs are resolved: a large mod's, made here, and under
//! `XRF_BENCH_CORPUS` a real game's.

use std::hint::black_box;
use std::path::Path;
use std::sync::Arc;

use xrf_bench::{BenchCorpus, BenchmarkId, Criterion, Throughput, bench_main};
use xrf_item::ItemList;
use xrf_ltx::{Ltx, LtxResolution, LtxSectionWrite};
use xrf_ltx_project::LtxProjectOptions;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

/// Sections that are no item, which are most of a resolved `system.ltx`.
const OTHERS: usize = 6_000;

/// Items on the sheet, a quarter of them weapons.
const ITEMS: usize = 2_000;

/// The configs of a large mod, its weapons taking a silencer and a list of two scopes.
fn create_config() -> Ltx {
  let mut ltx: Ltx = Ltx::new();

  for index in 0..OTHERS {
    ltx
      .with_section(format!("other_{index}"))
      .set("class", "SCRPTOBJ")
      .set("cost", index)
      .set("visual", "dynamics\\box\\box_1a");
  }

  for index in 0..ITEMS {
    let mut section = ltx.with_section(format!("item_{index}"));

    section
      .set("visual", format!("dynamics\\items\\item_{index}"))
      .set("inv_grid_x", index % 40)
      .set("inv_grid_y", index / 40)
      .set("inv_grid_width", 2)
      .set("inv_grid_height", 1);

    if index % 4 == 0 {
      section
        .set("class", "WP_AK74")
        .set("scope_status", 2)
        .set("scopes_sect", "scope_near, scope_far")
        .set("silencer_status", 2)
        .set("silencer_name", "wpn_addon_silencer")
        .set("silencer_x", 227)
        .set("silencer_y", 12)
        .set("grenade_launcher_status", 0);
    } else {
      section.set("kind", "i_food").set("class", "II_FOOD");
    }
  }

  for (name, column) in [("scope_near", 47), ("scope_far", 40)] {
    ltx
      .with_section(name)
      .set("scope_name", format!("wpn_addon_{name}"))
      .set("scope_x", column)
      .set("scope_y", 0);
  }

  ltx
}

/// A search of the tree at `root`.
fn search_tree(root: &Path) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", root).expect("the tree mounts");

  XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]))
}

fn bench_configs(criterion: &mut Criterion, name: &str, ltx: &Ltx, search: &XraySearch) {
  let list: ItemList = ItemList::of_configs(ltx, search).expect("the items read");

  assert!(!list.items.is_empty(), "{name} declares items");

  let mut group = criterion.benchmark_group("items");

  group.throughput(Throughput::Elements(ltx.len() as u64));
  group.bench_function(BenchmarkId::new("of_configs", name), |bencher| {
    bencher.iter(|| black_box(ItemList::of_configs(black_box(ltx), search).expect("the items read")));
  });
  group.finish();
}

fn bench_items(criterion: &mut Criterion) {
  // One picture rendered from a model, so the tree is searched as one that holds some is.
  let tree: GeneratedTree = GeneratedTree::create("xrf_item/bench_item").expect("a tree");

  tree
    .write("textures\\ui\\item_icons\\item_1.dds", [])
    .expect("a written picture");
  bench_configs(criterion, "synthetic", &create_config(), &search_tree(tree.get_root()));

  for system in BenchCorpus::read_files(|path| path.ends_with("configs/system.ltx")) {
    let root: &Path = system.path.ancestors().nth(2).expect("a root above the configs");
    let search: XraySearch = search_tree(root);
    let configs: Arc<LtxResolution> =
      ItemList::read_configs(&search, root, LtxProjectOptions::default().dialect).expect("the configs resolve");

    bench_configs(criterion, "corpus", &configs.ltx, &search);
  }
}

bench_main!(bench_items);
