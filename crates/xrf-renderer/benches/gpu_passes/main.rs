//! What the renderer's heavy passes take the GPU, each over inputs made in code, by the GPU's own stamps on each backend
//! the machine has hardware for: the shipped modules with the pipeline cache's own runtime checks.
//!
//! A time holds for its machine, GPU, backend and power state alone. Every backend is timed the same way, a backend that
//! writes no timestamps skipped and told. One pass is timed by naming its group, as
//! `cargo bench -p xrf-renderer --bench gpu_passes -- rain`.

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

use criterion::{Criterion, criterion_group, criterion_main};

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

criterion_group!(benches, bench);
criterion_main!(benches);
