//! What FSR's reconstruction of the frame before takes the GPU (`shaders/frame/fsr/reconstruct.wgsl`): at every drawn
//! texel the nearest depth about it found, and pushed by an atomic maximum to the four texels its surface stood over
//! the frame before.
//!
//! The depth is the benches' own level's (`static_clusters`), under a camera panning some ten texels a frame. The
//! buffer is cleared before the first pass alone: a texel it holds already is written as one it does not.

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::Criterion;
use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::{ComputePipelineDescription, PipelineCache, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::{CLUSTERS, ClusterUse, ClusterView, StaticClusters, Surfaces};

/// The reconstruction over the level's depth, ready to record.
struct Reconstruction {
  pipeline: wgpu::ComputePipeline,
  bindings: ShippedBindings,
  /// The frame before's depth it pushes into, a word a texel.
  reconstructed: wgpu::Buffer,
}

impl Reconstruction {
  const MODULE: &'static str = "frame/fsr/reconstruct";
  const ENTRY: &'static str = "cs_reconstruct";
  /// Invocations of a workgroup each way.
  const WORKGROUP: u32 = 8;
  /// Where every texel moved in a frame, in half floats: a 256th of the screen across and a 512th down.
  const PAN: [u16; 2] = [0x1C00, 0x1800];

  fn new(timer: &GpuPassTimer, depth: &RasterTarget, view: ClusterView) -> Self {
    let [width, height] = view.size;
    let texels: usize = (width * height) as usize;
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped reconstruction composes");
    let reconstructed: wgpu::Buffer =
      ShippedBindings::create_buffer(timer, "reconstructed depth", &vec![0; texels * size_of::<u32>()]);
    // A device depth back to metres, as `FsrUniform` writes it: the projection's own two terms along the view.
    let fsr: ShaderRecord = ShippedShader::declare_record(&code, "Fsr")
      .with("render_size", &[Vec2::new(width as f32, height as f32)])
      .with(
        "device_to_view",
        &[Vec4::new(
          -view.projection.z_axis.z,
          view.projection.w_axis.z,
          1.0 / view.projection.x_axis.x,
          1.0 / view.projection.y_axis.y,
        )],
      );
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::COMPUTE,
      &BTreeMap::from([
        ("fsr", ShippedBindings::create_buffer(timer, "fsr", fsr.get_bytes())),
        ("reconstructed", reconstructed.clone()),
      ]),
      &BTreeMap::from([
        ("depth_target", depth.get_depth().create_view(&Default::default())),
        (
          "motion_target",
          ShippedBindings::create_texels(
            timer,
            view.size,
            wgpu::TextureFormat::Rg16Float,
            &vec![Self::PAN; texels],
          ),
        ),
      ]),
    );
    let pipeline: wgpu::ComputePipeline = PipelineCache::new()
      .get_compute_pipeline(
        &timer.device,
        &ShippedShader,
        &ComputePipelineDescription::new(Self::ENTRY, Self::MODULE, Self::ENTRY)
          .with_bind_group_layouts(&bindings.list_layouts()),
      )
      .expect("the shipped reconstruction compiles");

    Self {
      pipeline,
      bindings,
      reconstructed,
    }
  }

  /// Reconstructs from the first `1 / share` of the frame's rows.
  fn record(&self, pass: &mut wgpu::ComputePass<'_>, share: u32) {
    let [width, height] = RasterTarget::FRAME;

    pass.set_pipeline(&self.pipeline);

    for (index, group) in self.bindings.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }

    pass.dispatch_workgroups(
      width.div_ceil(Self::WORKGROUP),
      (height / share).div_ceil(Self::WORKGROUP),
      1,
    );
  }

  /// The share of the frame before's texels the passes pushed any surface to.
  fn measure_reached(&self, timer: &GpuPassTimer) -> f32 {
    let depths: Vec<u32> = timer.read_words(&self.reconstructed);

    depths.iter().filter(|depth| **depth != 0).count() as f32 / depths.len() as f32
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let view: ClusterView = ClusterView::look_ahead();
  let mut group = criterion.benchmark_group("fsr");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let depth: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let walls: StaticClusters = StaticClusters::new(timer, Surfaces::WALLS, ClusterUse::Frame, view);
    let drawn: f32 = depth.measure_cover(timer, &|pass| walls.record(pass, CLUSTERS));
    let reconstruction: Reconstruction = Reconstruction::new(timer, &depth, view);
    let time = |share: u32, count: u64| timer.time(count, &|pass| reconstruction.record(pass, share));
    let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));
    let reached: f32 = reconstruction.measure_reached(timer);

    assert!(
      (reached - drawn).abs() < 0.1 && reached > 0.0,
      "what is drawn now stood on the screen the frame before: {reached} for {drawn}"
    );
    assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
    eprintln!(
      "{:.0}% of the view is drawn, {:.0}% of the frame before reached; a pass took {:?}, {:?} for a quarter of it",
      drawn * 100.0,
      reached * 100.0,
      whole / 64,
      less / 64
    );

    group.bench_function(format!("reconstruct/{:?}", timer.backend), |bencher| {
      bencher.iter_custom(|count| time(1, count));
    });
  }

  group.finish();
}
