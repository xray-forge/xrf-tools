//! What filling the volumetric lighting's froxels takes the GPU (`shaders/frame/froxel_inject.wgsl`): for every froxel
//! of the grid the sun's cascades read at its point, what the air there scatters, and its history read where the point
//! stood the frame before.
//!
//! The sun shines through the benches' own level (`static_clusters`) in its four default cascades. No lamp stands in
//! it: what a lamp costs is its clusters' count, which no single level stands for.

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::Criterion;
use xrf_math::glam::Vec4;
use xrf_renderer_core::{ComputePipelineDescription, PipelineCache, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::ClusterView;
use crate::sun_cascades::{SUN, declare_cascades, draw_cascades};

/// Froxels across the screen, down it and along the view.
const GRID: [u32; 3] = [160, 90, 64];
/// Metres along the view the grid reaches.
const REACH: f32 = 100.0;
/// Invocations of a workgroup across and down the grid.
const WORKGROUP: u32 = 8;

/// The froxels' fill, ready to record.
struct FroxelFill {
  pipeline: wgpu::ComputePipeline,
  bindings: ShippedBindings,
  /// The grid it fills.
  filled: wgpu::Texture,
}

impl FroxelFill {
  const MODULE: &'static str = "frame/froxel_inject";
  const ENTRY: &'static str = "cs_froxel_inject";
  /// Bytes a froxel takes.
  const BYTES: u32 = 8;

  fn new(timer: &GpuPassTimer) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped froxels compose");
    let [filled, history] = ["froxels", "froxel history"].map(|label| Self::create_grid(timer, label));
    let (maps, matrices) = draw_cascades(timer);
    let view: ClusterView = ClusterView::look_ahead();
    let lighting: ShaderRecord = ShippedShader::declare_record(&code, "Lighting")
      .with("to_sun", &[view.view.transform_vector3(-SUN.normalize()).extend(0.0)])
      .with("sun", &[Vec4::ONE])
      .with("pre_exposure", &[Vec4::ONE])
      .with("shafts", &[Vec4::ONE]);
    let froxels: ShaderRecord = ShippedShader::declare_record(&code, "Froxels")
      .with(
        "size",
        &[Vec4::new(GRID[0] as f32, GRID[1] as f32, GRID[2] as f32, REACH)],
      )
      // The strength, the phase's lean, the points' place along their slices, and a history held.
      .with("params", &[Vec4::new(1.0, 0.5, 0.5, 1.0)]);
    let buffers: BTreeMap<&'static str, wgpu::Buffer> = BTreeMap::from(
      [
        ("camera", view.declare_camera(&code)),
        ("lighting", lighting),
        ("shadows", declare_cascades(&code, matrices)),
        ("froxels", froxels),
      ]
      .map(|(name, record)| (name, ShippedBindings::create_buffer(timer, name, record.get_bytes()))),
    );
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::COMPUTE,
      &buffers,
      &BTreeMap::from([
        ("sun_maps_cascades", maps),
        ("froxel_history", history.create_view(&Default::default())),
        ("froxel_current", filled.create_view(&Default::default())),
      ]),
    );
    let pipeline: wgpu::ComputePipeline = PipelineCache::new()
      .get_compute_pipeline(
        &timer.device,
        &ShippedShader,
        &ComputePipelineDescription::new(Self::ENTRY, Self::MODULE, Self::ENTRY)
          .with_bind_group_layouts(&bindings.list_layouts()),
      )
      .expect("the shipped froxels compile");

    Self {
      pipeline,
      bindings,
      filled,
    }
  }

  fn create_grid(timer: &GpuPassTimer, label: &str) -> wgpu::Texture {
    let [width, height, depth] = GRID;

    timer.device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: depth,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D3,
      format: wgpu::TextureFormat::Rgba16Float,
      usage: wgpu::TextureUsages::STORAGE_BINDING
        | wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_SRC,
      texture_binding_view_dimension: None,
      view_formats: &[],
    })
  }

  /// Fills the first `1 / share` of the slices along the view.
  fn record(&self, pass: &mut wgpu::ComputePass<'_>, share: u32) {
    let [width, height, depth] = GRID;

    pass.set_pipeline(&self.pipeline);

    for (index, group) in self.bindings.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }

    pass.dispatch_workgroups(width.div_ceil(WORKGROUP), height.div_ceil(WORKGROUP), depth / share);
  }

  /// The share of the froxels the last fill left any of the sun's light in.
  fn measure_lit(&self, timer: &GpuPassTimer) -> f32 {
    let [width, height, depth] = GRID;
    let froxels: u32 = width * height * depth;
    let read: wgpu::Buffer = timer.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("filled froxels"),
      size: u64::from(froxels * Self::BYTES),
      usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let mut encoder: wgpu::CommandEncoder = timer.device.create_command_encoder(&Default::default());

    encoder.copy_texture_to_buffer(
      self.filled.as_image_copy(),
      wgpu::TexelCopyBufferInfo {
        buffer: &read,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(width * Self::BYTES),
          rows_per_image: Some(height),
        },
      },
      self.filled.size(),
    );
    timer.queue.submit([encoder.finish()]);

    // A froxel's first word is its red and green.
    let lit: usize = timer
      .read_words(&read)
      .as_chunks::<2>()
      .0
      .iter()
      .filter(|[red_green, _]| *red_green != 0)
      .count();

    lit as f32 / froxels as f32
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let mut group = criterion.benchmark_group("froxels");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let fill: FroxelFill = FroxelFill::new(timer);
    let time = |share: u32, count: u64| timer.time(count, &|pass| fill.record(pass, share));
    let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));
    let lit: f32 = fill.measure_lit(timer);

    assert!(lit > 0.0 && lit < 1.0, "the sun reaches some of the froxels: {lit}");
    assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
    eprintln!(
      "the sun reaches {:.0}% of the froxels; a pass took {:?}, {:?} for a quarter of them",
      lit * 100.0,
      whole / 64,
      less / 64
    );

    group.bench_function(format!("sun/{:?}", timer.backend), |bencher| {
      bencher.iter_custom(|count| time(1, count));
    });
  }

  group.finish();
}
