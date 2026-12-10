//! What reading a config's icon slots and checking them for overlaps cost, apart from reading the config or an image.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_ltx::{Ltx, LtxSectionWrite};
use xrf_sprite::{EquipmentGridVerifier, EquipmentSprite};

/// Slots laid out on the sheet, as many as a large mod's.
const SLOTS: u32 = 512;

/// Sections sharing each slot: an item and the variants inheriting its place.
const VARIANTS: u32 = 4;

/// Slots in one row of the sheet.
const COLUMNS: u32 = 8;

/// Sections declaring no icon, which are most of a resolved `system.ltx`.
const OTHERS: u32 = 4096;

/// A config of `SLOTS` slots of five cells by two, every eighth reaching one cell into the next.
fn create_config() -> Ltx {
  let mut ltx: Ltx = Ltx::new();

  for index in 0..OTHERS {
    ltx
      .with_section(format!("other_{index}"))
      .set("class", "II_BOLT")
      .set("cost", index);
  }

  for slot in 0..SLOTS {
    for variant in 0..VARIANTS {
      ltx
        .with_section(format!("wpn_{slot}_{variant}"))
        .set("$inventory_icon", "true")
        .set("inv_grid_x", slot % COLUMNS * 5)
        .set("inv_grid_y", slot / COLUMNS * 2)
        .set("inv_grid_width", if slot % COLUMNS == 0 { 6 } else { 5 })
        .set("inv_grid_height", "2");
    }
  }

  ltx
}

fn bench_equipment(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("equipment");
  let ltx: Ltx = create_config();

  assert_eq!(
    EquipmentGridVerifier::find_overlaps(&ltx).len() as u32,
    SLOTS / COLUMNS * VARIANTS * VARIANTS
  );

  group.throughput(Throughput::Elements(u64::from(SLOTS * VARIANTS)));
  group.bench_function("list_sprites", |bencher| {
    bencher.iter(|| EquipmentSprite::new_list_from_ltx(black_box(&ltx)));
  });
  group.bench_function("find_overlaps", |bencher| {
    bencher.iter(|| EquipmentGridVerifier::find_overlaps(black_box(&ltx)));
  });
  group.finish();
}

criterion_group!(benches, bench_equipment);
criterion_main!(benches);
