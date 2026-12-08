//! What a map costs a key, with the workspace's hasher and with the standard library's.
//!
//! The README chose Fx over SipHash for being several times faster on the keys game files are keyed by; this measures
//! the claim rather than restating it, on the three kinds of key the workspace hashes: names, indices and positions
//! welded by their bits.

use std::hash::Hash;
use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, Throughput, criterion_group, criterion_main};
use xrf_collections::{HashMap, OrderedMap};

/// The standard library's map, hashed with SipHash: what the workspace's map is measured against.
#[expect(
  clippy::disallowed_types,
  reason = "the baseline the workspace's hasher is measured against"
)]
type SipHashMap<K, V> = std::collections::HashMap<K, V>;

/// Keys per group, each one inserted and then looked up.
const COUNT: usize = 4_096;

/// Section-shaped names, as LTX sections, shader names and bone names are keyed.
fn names() -> Vec<String> {
  (0..COUNT)
    .map(|index| format!("wpn_{}_{index}", ["ak74", "pm", "val_m1", "groza_upgraded"][index % 4]))
    .collect()
}

/// Vertex and face indices.
fn indices() -> Vec<u32> {
  (0..COUNT as u32)
    .map(|index| index.wrapping_mul(2_654_435_761))
    .collect()
}

/// Positions keyed by their float bits, as a welder keys a point.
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
  // The map a parsed file keeps its sections and fields in.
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

criterion_group!(benches, bench_names, bench_indices, bench_positions);
criterion_main!(benches);
