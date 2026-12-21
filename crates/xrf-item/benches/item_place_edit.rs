//! What moving items on the inventory sheet costs, from the places given to the lines written in memory: one variant,
//! one family of a weapon and its variants, and every family of a large mod's sheet, as laying it out anew does.

use std::hint::black_box;
use std::ops::Range;

use xrf_bench::{BatchSize, BenchmarkId, Criterion, Throughput, bench_main};
use xrf_item::{ItemIconSheet, ItemList, ItemPlaceChange, ItemPlaceEdit};
use xrf_ltx::LtxResolution;
use xrf_ltx_project::{LtxProjectOptions, LtxTreeEditor};
use xrf_math::Rect;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayCachePolicy, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

/// Slots of the sheet.
const SLOTS: usize = 512;

/// Sections lying on each slot: an item and the variants inheriting its place.
const FAMILY: usize = 4;

/// Slots whose items one config declares.
const SLOTS_PER_FILE: usize = 32;

/// Slots in one row of the sheet.
const COLUMNS: usize = 16;

/// Writes the tree's configs: every family's item places it, and its variants inherit the place.
fn write_configs(tree: &GeneratedTree) {
  let mut system: String = String::new();

  for file in 0..SLOTS / SLOTS_PER_FILE {
    let text: String = (file * SLOTS_PER_FILE..(file + 1) * SLOTS_PER_FILE)
      .map(|slot| {
        let variants: String = (1..FAMILY)
          .map(|variant| format!("[wpn_{slot}_{variant}]:wpn_{slot}_0\ncost = {variant}\n\n"))
          .collect();

        format!(
          "[wpn_{slot}_0]\nclass = WP_AK74\ninv_grid_x = {}\ninv_grid_y = {}\ninv_grid_width = 5\n\
           inv_grid_height = 2\n\n{variants}",
          slot % COLUMNS * 5,
          slot / COLUMNS * 2
        )
      })
      .collect();

    system.push_str(&format!("#include \"weapons_{file}.ltx\"\n"));
    tree
      .write(&format!("configs\\weapons_{file}.ltx"), text)
      .expect("a written config");
  }

  tree.write("configs\\system.ltx", system).expect("a written system");
}

/// The first `variants` sections of each of the first `slots` families, moved a row down and a column right.
fn move_items(configs: &LtxResolution, slots: usize, variants: Range<usize>) -> Vec<ItemPlaceChange> {
  (0..slots)
    .flat_map(|slot| variants.clone().map(move |variant| format!("wpn_{slot}_{variant}")))
    .map(|section| {
      let read: Rect<u32> = configs
        .ltx
        .section(&section)
        .and_then(ItemIconSheet::read_cells)
        .expect("a placed section");

      ItemPlaceChange {
        section,
        read,
        place: Rect::new(read.x + 1, read.y + 1, read.width, read.height),
      }
    })
    .collect()
}

fn bench_item_place_edit(criterion: &mut Criterion) {
  let tree: GeneratedTree = GeneratedTree::create("xrf_item/bench_item_place_edit").expect("a tree");

  write_configs(&tree);

  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", tree.get_root()).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let configs: LtxResolution =
    ItemList::explain_configs(&search, tree.get_root(), LtxProjectOptions::default().dialect)
      .expect("the configs resolve");

  assert_eq!(configs.ltx.len(), SLOTS * FAMILY);

  let mut group = criterion.benchmark_group("item_place_edit");

  group.sample_size(20);

  for (name, changes) in [
    ("variant", move_items(&configs, 1, 1..2)),
    ("family", move_items(&configs, 1, 0..FAMILY)),
    ("item_alone", move_items(&configs, SLOTS, 0..1)),
    ("sheet", move_items(&configs, SLOTS, 0..FAMILY)),
  ] {
    let mut edited: LtxTreeEditor<'_> = LtxTreeEditor::new(&configs, &search).expect("the configs are explained");

    ItemPlaceEdit::apply(&mut edited, &changes).expect("the items move");
    assert!(edited.list_files().count() > 0, "{name} changes a config");

    group.throughput(Throughput::Elements(changes.len() as u64));
    group.bench_function(BenchmarkId::new("apply", name), |bencher| {
      bencher.iter_batched(
        || LtxTreeEditor::new(&configs, &search).expect("the configs are explained"),
        |mut editor| {
          ItemPlaceEdit::apply(&mut editor, black_box(&changes)).expect("the items move");
          editor
        },
        BatchSize::LargeInput,
      );
    });
  }

  group.finish();
}

bench_main!(bench_item_place_edit);
