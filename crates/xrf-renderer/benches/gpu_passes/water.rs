//! What the refractive water takes the GPU to draw (`shaders/static/water_refractive.wgsl`): at every pixel its
//! parallax marched, its waves' four layers and the wind's read, the scene refracted and clouded, its caustics, and its
//! reflection read blurred and clear.
//!
//! The water is one flat sheet out past what the eye sees, a metre and a half over a flat bottom, calm and under the
//! heaviest rain, whose drops' rings ripple it. The scene before it and its reflection are handed in as pictures, and
//! the reflection's own march is not timed: it walks a pyramid this bench does not make.

use std::collections::BTreeMap;
use std::time::Duration;

use xrf_bench::Criterion;
use xrf_math::glam::Vec4;
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderSource};
use xrf_testing::TestSkip;

use crate::cluster_sheets::ClusterSheets;
use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::{ClusterView, StaticClusters};
use crate::sun_cascades::SUN;

/// The heights of the water and of its bottom under the eye, in metres.
const WATER: f32 = -1.8;
const BOTTOM: f32 = -3.3;

/// The water's surface over the bottom, ready to record.
struct WaterSurface {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl WaterSurface {
  const MODULE: &'static str = "static/water_refractive";
  /// The scene, the distortion and the motion.
  const TARGETS: [wgpu::TextureFormat; 3] = [
    RasterTarget::COLOR,
    wgpu::TextureFormat::Rgba8Unorm,
    wgpu::TextureFormat::Rg16Float,
  ];

  /// The water under a rain of `rain`, from none to one.
  fn new(timer: &GpuPassTimer, view: ClusterView, bottom: &RasterTarget, rain: f32) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped refractive water composes");
    let [width, height] = RasterTarget::FRAME;
    let picture = |size: [u32; 2], shade: fn(u32, u32) -> [u8; 2]| ShippedBindings::create_picture(timer, size, shade);
    let map = |shade: fn(u32, u32) -> [u8; 2]| picture([256; 2], shade);
    let mut buffers: BTreeMap<&'static str, wgpu::Buffer> = ClusterSheets::lay(WATER).fill(timer, &code, 0);

    buffers.extend(Self::fill(timer, &code, view, rain));

    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::VERTEX_FRAGMENT,
      &buffers,
      &BTreeMap::from([
        ("depth_target", bottom.get_depth().create_view(&Default::default())),
        ("textures", map(|x, y| [(x ^ y) as u8, 128])),
        ("water_scene", picture(RasterTarget::FRAME, |x, y| [(x ^ y) as u8, 255])),
        (
          "reflection_clear",
          picture(RasterTarget::FRAME, |x, y| [(x / 8 + y / 4) as u8, 255]),
        ),
        (
          "reflection_blurred",
          picture([width / 2, height / 2], |x, y| [(x / 4 + y / 2) as u8, 255]),
        ),
        ("sun_seen", picture(RasterTarget::FRAME, |_, _| [255, 255])),
        ("perlin_map", map(|x, y| [(x / 2 + y / 2) as u8, 255])),
        ("wave_map", map(|x, y| [112 + (x * 3 + y) as u8 % 32, 255])),
        ("wind_map", map(|x, y| [120 + (x + y * 2) as u8 % 16, 255])),
        ("caustics_map", map(|x, y| [((x * 5) ^ (y * 3)) as u8, 255])),
        ("height_map", map(|x, y| [((x * 2) ^ y) as u8, 255])),
        ("rain_rings", map(|x, y| [(x ^ y) as u8 / 8, 4])),
      ]),
    );
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("refractive water", Self::MODULE, "vs_water")
          .with_fragment("fs_water_refractive")
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_primitive(wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
          })
          .with_targets(Self::TARGETS.map(|format| Some(format.into())).to_vec()),
      )
      .expect("the shipped refractive water compiles");

    Self { pipeline, bindings }
  }

  /// The camera, a clear noon and the water at its default settings, as `RefractiveWaterUniform` writes them, by the
  /// names the shader binds them under.
  fn fill(timer: &GpuPassTimer, code: &str, view: ClusterView, rain: f32) -> [(&'static str, wgpu::Buffer); 4] {
    let lighting: ShaderRecord = ShippedShader::declare_record(code, "Lighting")
      .with("to_sun", &[view.view.transform_vector3(-SUN.normalize()).extend(0.0)])
      .with("sun", &[Vec4::ONE])
      .with("sky", &[Vec4::new(1.0, 1.0, 1.0, 0.0)])
      .with("pre_exposure", &[Vec4::ONE])
      // Lit, with no fog.
      .with("params", &[Vec4::Y])
      .with("forward_hemi", &[Vec4::splat(0.5)]);
    let water: ShaderRecord = ShippedShader::declare_record(code, "Water")
      .with("time", &[10.0_f32])
      .with("reflection", &[1.0_f32])
      .with("intensity", &[1.0_f32]);
    let refractive: ShaderRecord = ShippedShader::declare_record(code, "RefractiveWater")
      .with("refraction", &[0.6_f32])
      .with("turbidity", &[3.0_f32])
      .with("soft_border", &[0.05_f32])
      .with("reflectivity", &[0.8_f32])
      .with("reflection_blur", &[0.8_f32])
      .with("blur_noise", &[1.0_f32])
      .with("reflected", &[1.0_f32])
      .with("wind_strength", &[0.5_f32])
      .with("specular", &[6.0_f32])
      .with("caustics", &[0.05_f32])
      .with("parallax_height", &[0.05_f32])
      .with("ripples", &[0.5_f32])
      .with("rain", &[rain])
      .with("variation", &[0.75_f32])
      .with("vibrance", &[1.0_f32])
      .with("rings_tile", &[30.0_f32])
      .with("rings_reach", &[60.0_f32])
      .with("rings_strength", &[1.0_f32]);

    [
      ("camera", view.declare_camera(code)),
      ("lighting", lighting),
      ("water", water),
      ("refractive", refractive),
    ]
    .map(|(name, record)| (name, ShippedBindings::create_buffer(timer, name, record.get_bytes())))
  }

  /// Draws the first `1 / share` of the rows below the horizon.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, share: u32) {
    let [width, height] = RasterTarget::FRAME;

    self.bindings.bind(pass);
    pass.set_pipeline(&self.pipeline);
    pass.set_scissor_rect(0, height / 2, width, height / 2 / share);
    pass.draw(0..ClusterSheets::VERTICES, 0..1);
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let view: ClusterView = ClusterView::look_ahead();
  let mut group = criterion.benchmark_group("water");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let bottom: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let ground: StaticClusters = StaticClusters::new_ground(timer, view, BOTTOM);
    let target: RasterTarget = RasterTarget::new_colors(timer, &WaterSurface::TARGETS);

    bottom.draw(timer, &|pass| ground.record(pass, 1));

    for (name, rain) in [("calm", 0.0), ("rain", 1.0)] {
      let water: WaterSurface = WaterSurface::new(timer, view, &bottom, rain);
      let time = |share: u32, count: u64| timer.time_draws(count, &target, &|pass| water.record(pass, share));
      let cover: f32 = target.measure_cover(timer, &|pass| water.record(pass, 1));
      let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));

      assert!(cover > 0.4, "the water lies over what is below the horizon: {cover}");
      assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
      eprintln!(
        "{name} water over {:.0}% of the view; a pass took {:?}, {:?} for a quarter of it",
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
