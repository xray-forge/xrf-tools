//! GPU time of the renderer's heavy passes over generated inputs, from the GPU's own timestamps on each backend the
//! machine has hardware for. The benches use the shipped shader modules with the pipeline cache's runtime checks.
//!
//! A time is valid only for its machine, GPU, backend and power state. A backend without timestamps is skipped with a
//! message. Name a group to time one pass: `cargo bench -p xrf-renderer-features --bench gpu_passes -- rain`.

#![expect(
  clippy::print_stderr,
  reason = "what a time was taken on is told beside it, where Criterion writes its own notes"
)]

mod cluster_sheets;
mod froxels;
mod fsr;
mod gpu;
mod grass_cards;
mod rain;
mod static_clusters;
mod static_depth;
mod sun;
mod sun_cascades;
mod water;
mod wet;

use xrf_bench::{Criterion, bench_main};

use crate::gpu::GpuPassTimer;

fn bench(criterion: &mut Criterion) {
  let timers: Vec<GpuPassTimer> = GpuPassTimer::list();

  grass_cards::bench(criterion, &timers);
  static_depth::bench(criterion, &timers);
  rain::bench(criterion, &timers);
  sun_cascades::bench(criterion, &timers);
  sun::bench(criterion, &timers);
  wet::bench(criterion, &timers);
  water::bench(criterion, &timers);
  froxels::bench(criterion, &timers);
  fsr::bench(criterion, &timers);
}

bench_main!(bench);
