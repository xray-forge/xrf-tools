//! What reading a weapon's addons costs, over a modded game's weapons with a list of scopes each, and telling the
//! sections of a config that declare none.

use std::hint::black_box;

use xrf_bench::{BenchCalls, Criterion, Throughput, bench_main};
use xrf_ltx::{Ltx, LtxSectionWrite};
use xrf_weapon::{WeaponAddonKind, WeaponAddons};

/// Weapons of a large mod, variants among them.
const WEAPONS: usize = 512;

/// Scopes each lists.
const SCOPES: usize = 6;

/// Weapons taking `SCOPES` scopes, a silencer and a built-in launcher, a section for each scope, and as many sections
/// declaring no addons as there are weapons.
fn create_config() -> Ltx {
  let mut ltx: Ltx = Ltx::new();

  for weapon in 0..WEAPONS {
    let scopes: Vec<String> = (0..SCOPES).map(|scope| format!("scope_{weapon}_{scope}")).collect();

    ltx
      .with_section(format!("wpn_{weapon}"))
      .set("class", "WP_AK74")
      .set("cost", weapon)
      .set("scope_status", 2)
      .set("scopes_sect", scopes.join(", "))
      .set("silencer_status", 2)
      .set("silencer_name", "wpn_addon_silencer")
      .set("silencer_x", 227)
      .set("silencer_y", 12)
      .set("grenade_launcher_status", 1);

    for (index, scope) in scopes.iter().enumerate() {
      ltx
        .with_section(scope)
        .set("scope_name", format!("wpn_addon_scope_{index}"))
        .set("scope_x", 40 + index)
        .set("scope_y", "-2");
    }

    ltx
      .with_section(format!("bread_{weapon}"))
      .set("class", "II_FOOD")
      .set("cost", weapon);
  }

  ltx
}

fn bench_addons(criterion: &mut Criterion) {
  let ltx: Ltx = create_config();
  let weapons: Vec<String> = (0..WEAPONS).map(|weapon| format!("wpn_{weapon}")).collect();
  let foods: Vec<String> = (0..WEAPONS).map(|food| format!("bread_{food}")).collect();
  let read = |weapon: &String| WeaponAddons::read(&ltx, weapon, &mut |key, problem| panic!("{weapon} {key} {problem}"));
  let addons: Vec<WeaponAddons> = weapons.iter().map(read).collect();

  assert!(addons.iter().all(|addons| addons.slots[0].addons.len() == SCOPES));
  assert!(
    foods
      .iter()
      .all(|food| WeaponAddons::read_declared(&ltx, food).is_none())
  );

  let mut group = criterion.benchmark_group("addons");

  group.throughput(Throughput::Elements(WEAPONS as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&weapons, read));
  });
  group.bench_function("read_declared/none", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&foods, |food| WeaponAddons::read_declared(black_box(&ltx), food)));
  });
  group.bench_function("list_bones", |bencher| {
    bencher.iter(|| {
      BenchCalls::run_each(&addons, |addons| {
        addons.list_bones(|kind| kind == WeaponAddonKind::Silencer)
      });
    });
  });
  group.finish();
}

bench_main!(bench_addons);
