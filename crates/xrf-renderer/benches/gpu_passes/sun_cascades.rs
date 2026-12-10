//! What a cascade of the sun's shadow takes the GPU to draw (`shaders/static/gbuffer.wgsl`, as `IS_SHADOW_DRAW` builds
//! it): the level's casters seen from the sun into a map of their depths, what stands still and the trees apart, and the
//! static layer the trees are drawn over put back (`shaders/frame/shadow_tile_restore.wgsl`).
//!
//! The level is the benches' own (`static_clusters`), the cascade the default third one, 160 m across at 2,048 texels.

use std::collections::BTreeMap;
use std::time::Duration;

use xrf_bench::Criterion;
use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::{CLUSTERS, ClusterUse, ClusterView, StaticClusters, Surfaces};

/// Texels a side of a cascade's map, and the metres across each of the default cascades is.
const RESOLUTION: u32 = 2048;
const WIDTHS: [f32; 4] = [20.0, 40.0, 160.0, 480.0];
/// Where the sun's light travels.
pub(crate) const SUN: Vec3 = Vec3::new(-0.4, -0.8, -0.5);
/// Metres towards the sun from a cascade's middle its map reaches, and as many away from it.
const REACH: f32 = 400.0;

/// The level as a cascade `width` metres across sees it, from the sun and ahead of the eye.
fn look_from_sun(width: f32) -> ClusterView {
  let middle: Vec3 = Vec3::NEG_Z * width * 0.4;
  let half: f32 = width / 2.0;

  ClusterView {
    view: glam::camera::rh::view::look_at_mat4(middle - SUN.normalize() * REACH, middle, Vec3::X),
    projection: glam::camera::rh::proj::directx::orthographic(-half, half, -half, half, 2.0 * REACH, 0.0),
    size: [RESOLUTION; 2],
  }
}

/// A static layer put back under the trees, over the whole of a map or a band of its rows.
struct Restore {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl Restore {
  const MODULE: &'static str = "frame/shadow_tile_restore";

  fn new(timer: &GpuPassTimer, layer: &wgpu::Texture) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped restore composes");
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::FRAGMENT,
      &BTreeMap::new(),
      &BTreeMap::from([("static_atlas", layer.create_view(&Default::default()))]),
    );
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("shadow tile restore", Self::MODULE, "vs_fullscreen")
          .with_fragment("fs_restore")
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_depth_stencil(wgpu::DepthStencilState {
            format: RasterTarget::DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
          }),
      )
      .expect("the shipped restore compiles");

    Self { pipeline, bindings }
  }

  /// Puts back the first `1 / share` of the rows.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, share: u32) {
    self.bindings.bind(pass);
    pass.set_pipeline(&self.pipeline);
    pass.set_scissor_rect(0, 0, RESOLUTION, RESOLUTION / share);
    pass.draw(0..3, 0..1);
  }
}

/// What of a cascade a timed pass draws.
#[derive(Clone, Copy)]
enum CascadePart {
  Walls,
  Leaves,
  Restored,
}

impl CascadePart {
  const ALL: [(&'static str, Self); 3] = [
    ("walls", Self::Walls),
    ("leaves", Self::Leaves),
    ("restored", Self::Restored),
  ];
}

/// A cascade's draws, ready to record.
struct Cascade {
  walls: StaticClusters,
  leaves: StaticClusters,
  restore: Restore,
}

impl Cascade {
  /// The cascade `view` sees, its static layer drawn.
  fn new(timer: &GpuPassTimer, view: ClusterView) -> Self {
    let layer: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let [walls, leaves]: [StaticClusters; 2] =
      [Surfaces::WALLS, Surfaces::LEAVES].map(|it| StaticClusters::new(timer, it, ClusterUse::Shadow, view));

    layer.draw(timer, &|pass| walls.record(pass, CLUSTERS));

    Self {
      restore: Restore::new(timer, layer.get_depth()),
      walls,
      leaves,
    }
  }

  /// Draws the first `1 / share` of a part.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, part: CascadePart, share: u32) {
    match part {
      CascadePart::Walls => self.walls.record(pass, CLUSTERS / share),
      CascadePart::Leaves => self.leaves.record(pass, CLUSTERS / share),
      CascadePart::Restored => self.restore.record(pass, share),
    }
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let mut group = criterion.benchmark_group("sun_cascades");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let view: ClusterView = look_from_sun(WIDTHS[2]);
    let map: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let cascade: Cascade = Cascade::new(timer, view);

    for (name, part) in CascadePart::ALL {
      let time = |share: u32, count: u64| timer.time_draws(count, &map, &|pass| cascade.record(pass, part, share));
      let cover: f32 = map.measure_cover(timer, &|pass| cascade.record(pass, part, 1));
      let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));

      assert!(cover > 0.05, "the {name} cover the map: {cover}");
      assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
      eprintln!(
        "{name} over {:.0}% of the map; a pass took {:?}, {:?} for a quarter of it",
        cover * 100.0,
        whole / 64,
        less / 64
      );

      group.bench_function(format!("{name}/{:?}", timer.backend), |bencher| {
        bencher.iter_custom(|count| time(1, count));
      });
    }
  }

  group.finish();
}

/// The four default cascades' maps of the level's walls, in one array as the passes lit by the sun read them, and the
/// matrix each was drawn by.
pub(crate) fn draw_cascades(timer: &GpuPassTimer) -> (wgpu::TextureView, [Mat4; 4]) {
  let maps: wgpu::Texture = timer.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("sun shadow maps"),
    size: wgpu::Extent3d {
      width: RESOLUTION,
      height: RESOLUTION,
      depth_or_array_layers: WIDTHS.len() as u32,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: RasterTarget::DEPTH,
    usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
    texture_binding_view_dimension: None,
    view_formats: &[],
  });
  let mut matrices: [Mat4; 4] = [Mat4::IDENTITY; 4];

  for (layer, width) in WIDTHS.into_iter().enumerate() {
    let view: ClusterView = look_from_sun(width);
    let drawn: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let walls: StaticClusters = StaticClusters::new(timer, Surfaces::WALLS, ClusterUse::Shadow, view);
    let mut encoder: wgpu::CommandEncoder = timer.device.create_command_encoder(&Default::default());

    drawn.draw(timer, &|pass| walls.record(pass, CLUSTERS));
    encoder.copy_texture_to_texture(
      drawn.get_depth().as_image_copy(),
      wgpu::TexelCopyTextureInfo {
        origin: wgpu::Origin3d {
          z: layer as u32,
          ..Default::default()
        },
        ..maps.as_image_copy()
      },
      drawn.get_depth().size(),
    );
    timer.queue.submit([encoder.finish()]);
    matrices[layer] = view.projection * view.view;
  }

  (
    maps.create_view(&wgpu::TextureViewDescriptor {
      dimension: Some(wgpu::TextureViewDimension::D2Array),
      ..Default::default()
    }),
    matrices,
  )
}

/// The cascades as the passes lit by the sun read them, drawn by `matrices`.
pub(crate) fn declare_cascades(code: &str, matrices: [Mat4; 4]) -> ShaderRecord {
  ShippedShader::declare_record(code, "Shadows")
    .with("matrices", &matrices)
    .with("texels", &WIDTHS.map(|width| width / RESOLUTION as f32))
    .with("forward", &[Vec3::NEG_Z.extend(0.0)])
    .with("count", &[WIDTHS.len() as u32])
    .with("resolution", &[RESOLUTION as f32])
    .with("bias", &[1.5_f32])
    .with("blends", &[Vec4::splat(0.25)])
}
