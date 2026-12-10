//! What reading the extensions of a name table costs, which runs once for each entry of an opened installation.

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_extension::{XrayExtension, XrayExtensionOf};

/// Names per iteration.
const ITEMS: usize = 4096;

/// Names as a game tree holds them, textures and their descriptors the most, with one spelling nothing models and one
/// name without an extension.
const NAMES: [&str; 12] = [
  "textures\\wpn\\wpn_ak74\\wpn_ak74.dds",
  "textures\\wpn\\wpn_ak74\\wpn_ak74.thm",
  "textures\\act\\act_stalker_neutral_1_bump#.dds",
  "textures\\act\\act_stalker_neutral_1_bump.dds",
  "sounds\\characters_voice\\human\\bandit\\attack\\attack_1.ogg",
  "meshes\\actors\\stalker_neutral\\stalker_neutral_1.ogf",
  "meshes\\actors\\stalker_animation.omf",
  "configs\\weapons\\W_AK74.LTX",
  "shaders\\r3\\accum_sun_near.ps",
  "levels\\zaton\\level.snd_static",
  "levels\\zaton\\level",
  "textures\\ui\\ui_icon_equipment.psd",
];

fn bench_extension(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("extension");
  let names: Vec<&str> = NAMES.iter().copied().cycle().take(ITEMS).collect();
  let paths: Vec<PathBuf> = names
    .iter()
    .map(|name| PathBuf::from(name.replace('\\', "/")))
    .collect();

  assert_eq!(
    XrayExtensionOf::of(names[7]),
    XrayExtensionOf::Known(XrayExtension::Ltx)
  );
  assert_eq!(XrayExtensionOf::of(names[11]), XrayExtensionOf::Unknown("psd"));

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("of", |bencher| {
    bencher.iter(|| {
      names
        .iter()
        .filter(|name| XrayExtensionOf::of(black_box(name)).known().is_some())
        .count()
    });
  });
  group.bench_function("of_path", |bencher| {
    bencher.iter(|| {
      paths
        .iter()
        .filter(|path| XrayExtensionOf::of_path(black_box(path)).known().is_some())
        .count()
    });
  });
  group.bench_function("matches", |bencher| {
    bencher.iter(|| {
      names
        .iter()
        .filter(|name| XrayExtension::Dds.matches(black_box(name)))
        .count()
    });
  });
  group.finish();
}

criterion_group!(benches, bench_extension);
criterion_main!(benches);
