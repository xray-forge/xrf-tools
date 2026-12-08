//! What a straight walk's box test costs, once for each AI map cell a walk steps into, in the cover pass and the game
//! spawn build.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_geometry::Box2Pick;

fn bench_box2_pick(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("ray/box2_pick");

  assert!(Box2Pick::is_crossing((0.0, 0.0), (0.7, 0.7), (-3.0, 0.2), (1.0, 0.1)));
  assert!(!Box2Pick::is_crossing((0.0, 0.0), (0.7, 0.7), (-3.0, 5.0), (1.0, 0.0)));

  group.bench_function("crossing", |bencher| {
    bencher.iter(|| {
      Box2Pick::is_crossing(
        black_box((0.0, 0.0)),
        black_box((0.7, 0.7)),
        black_box((-3.0, 0.2)),
        black_box((1.0, 0.1)),
      )
    });
  });
  group.bench_function("missing", |bencher| {
    bencher.iter(|| {
      Box2Pick::is_crossing(
        black_box((0.0, 0.0)),
        black_box((0.7, 0.7)),
        black_box((-3.0, 5.0)),
        black_box((1.0, 0.0)),
      )
    });
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_box2_pick
}
criterion_main!(benches);
