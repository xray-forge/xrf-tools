//! Cost of map inserts and lookups with the workspace's hasher and the standard library's, over the kinds of key the
//! workspace uses: names, indices, and positions as float bits.

use std::hash::Hash;
use std::hint::black_box;

use xrf_bench::{BenchmarkGroup, Criterion, Throughput, WallTime, bench_main};
use xrf_collections::{HashMap, OrderedMap};

/// Standard library map with SipHash, the baseline.
#[expect(
  clippy::disallowed_types,
  reason = "the baseline the workspace's hasher is measured against"
)]
type SipHashMap<K, V> = std::collections::HashMap<K, V>;

/// Keys per group, each one inserted and then looked up.
const COUNT: usize = 4_096;

/// Returns names shaped like sections, shaders and bones.
fn names() -> Vec<String> {
  (0..COUNT)
    .map(|index| format!("wpn_{}_{index}", ["ak74", "pm", "val_m1", "groza_upgraded"][index % 4]))
    .collect()
}

/// Returns vertex and face indices.
fn indices() -> Vec<u32> {
  (0..COUNT as u32)
    .map(|index| index.wrapping_mul(2_654_435_761))
    .collect()
}

/// Returns positions as their float bits, as a welder keys them.
fn positions() -> Vec<[u32; 3]> {
  (0..COUNT)
    .map(|index| {
      let value: f32 = index as f32;

      [(value * 0.37).sin(), value * 0.01, (value * 0.23).cos() * 50.0].map(f32::to_bits)
    })
    .collect()
}

/// Builds a map of every key with `insert`, then finds every key in it.
fn bench_kind<K: Clone + Eq + Hash>(group: &mut BenchmarkGroup<'_, WallTime>, keys: &[K]) {
  group.bench_function("fx/build", |bencher| {
    bencher.iter(|| {
      let mut map: HashMap<K, usize> = HashMap::with_capacity(keys.len());

      for (index, key) in black_box(keys).iter().enumerate() {
        map.insert(key.clone(), index);
      }

      map
    });
  });
  group.bench_function("sip/build", |bencher| {
    bencher.iter(|| {
      let mut map: SipHashMap<K, usize> = SipHashMap::with_capacity(keys.len());

      for (index, key) in black_box(keys).iter().enumerate() {
        map.insert(key.clone(), index);
      }

      map
    });
  });

  let fx: HashMap<K, usize> = keys.iter().cloned().zip(0..).collect();
  let sip: SipHashMap<K, usize> = keys.iter().cloned().zip(0..).collect();

  group.bench_function("fx/get", |bencher| {
    bencher.iter(|| {
      for key in black_box(keys) {
        black_box(fx.get(key));
      }
    });
  });
  group.bench_function("sip/get", |bencher| {
    bencher.iter(|| {
      for key in black_box(keys) {
        black_box(sip.get(key));
      }
    });
  });
}

fn bench_names(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("maps/names");
  let names: Vec<String> = names();
  let ordered: OrderedMap<String, usize> = names.iter().cloned().zip(0..).collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  bench_kind(&mut group, &names);
  // Parsed files keep their sections and fields in this map.
  group.bench_function("ordered/get", |bencher| {
    bencher.iter(|| {
      for name in black_box(&names) {
        black_box(ordered.get(name));
      }
    });
  });
  group.finish();
}

fn bench_indices(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("maps/indices");

  group.throughput(Throughput::Elements(COUNT as u64));
  bench_kind(&mut group, &indices());
  group.finish();
}

fn bench_positions(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("maps/positions");

  group.throughput(Throughput::Elements(COUNT as u64));
  bench_kind(&mut group, &positions());
  group.finish();
}

bench_main!(bench_names, bench_indices, bench_positions);
