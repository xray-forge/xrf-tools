//! GPU time of the static scene's depth ahead of its shading (`shaders/static/gbuffer.wgsl`), with every vertex pulled
//! from the arenas by the vertex shader, as in the frame's other static draws and the shadow maps.
//!
//! The level is the benches' own (`static_clusters`), seen from among its clusters. Only a depth is attached, while the
//! frame also attaches its G-buffer.

use std::time::Duration;

use xrf_bench::Criterion;
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget};
use crate::static_clusters::{CLUSTERS, ClusterUse, ClusterView, StaticClusters, Surfaces};

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let mut group = criterion.benchmark_group("static_depth");

  let view: ClusterView = ClusterView::look_ahead();

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let target: RasterTarget = RasterTarget::new_depth(timer, view.size);

    for (name, surfaces) in [("walls", Surfaces::WALLS), ("leaves", Surfaces::LEAVES)] {
      let depth: StaticClusters = StaticClusters::new(timer, surfaces, ClusterUse::Frame, view);
      let time = |clusters: u32, count: u64| {
        timer.time_draws(count, &target, &|pass: &mut wgpu::RenderPass<'_>| {
          depth.record(pass, clusters);
        })
      };
      let cover: f32 = target.measure_cover(timer, &|pass| depth.record(pass, CLUSTERS));
      let (whole, less): (Duration, Duration) = (time(CLUSTERS, 64), time(CLUSTERS / 4, 64));

      assert!(cover > 0.2, "the {name} cover the view: {cover}");
      assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
      eprintln!(
        "{name} over {:.0}% of the view; a pass took {:?}, {:?} for a quarter of them",
        cover * 100.0,
        whole / 64,
        less / 64
      );

      group.bench_function(format!("{name}/{:?}", timer.backend), |bencher| {
        bencher.iter_custom(|count| time(CLUSTERS, count));
      });
    }
  }

  group.finish();
}
