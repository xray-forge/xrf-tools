//! What the static scene's depth alone takes the GPU ahead of its shading (`shaders/static/gbuffer.wgsl`): every cluster
//! pulled from the arenas by the vertex shader, as the frame's other draws of it and every shadow map pull theirs.
//!
//! The level is the benches' own (`static_clusters`), seen by a camera among it and drawn into a depth of its own, where
//! the frame keeps its G-buffer's targets attached.

use std::time::Duration;

use criterion::Criterion;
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
