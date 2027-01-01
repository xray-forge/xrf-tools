//! GPU time of the puddled rain's wetting of the G-buffer (`shaders/frame/wet_patch.wgsl`): the rain's reach, the water
//! held, the puddles nearby and their ripples at each pixel.
//!
//! The ground is flat terrain under an open sky, soaked in the middle of a storm, with a full, rippled puddle in two
//! cells of three. The maps have no smaller levels, and no relief is marched.

use std::time::Duration;

use xrf_bench::Criterion;
use xrf_collections::BTreeMap;
use xrf_math::glam::Vec4;
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::{ClusterView, StaticClusters};

/// Height of the ground relative to the eye, in metres.
const GROUND: f32 = -1.8;
/// Map of the level surface: its width in metres, its texels a side, the height it is seen from and the metres it
/// reaches down.
const SURFACE: f32 = 1024.0;
const SURFACE_TEXELS: u32 = 2048;
const SURFACE_HEIGHT: f32 = 200.0;
const SURFACE_DEPTH: f32 = 400.0;
/// Side of a cell of puddle sites in metres, the cells a side of the map, and a puddle's radius in metres.
const CELL: f32 = 6.0;
const CELLS: u32 = (SURFACE / CELL) as u32;
const RADIUS: f32 = 3.0;

/// Puddled patch over the ground's G-buffer, ready to record.
struct WetPatch {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl WetPatch {
  const MODULE: &'static str = "frame/wet_patch";
  /// Patched normals and gloss, the wet surface, and the gloss the reflections' reach adds.
  const TARGETS: [wgpu::TextureFormat; 3] = [
    RasterTarget::COLOR,
    RasterTarget::COLOR,
    wgpu::TextureFormat::Rgba8Unorm,
  ];
  /// Index of the wet surface, which only a puddle writes.
  const SURFACE: usize = 1;

  fn new(timer: &GpuPassTimer, view: ClusterView, depth: &RasterTarget) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped wet patch composes");
    let frame = |shade: fn(u32, u32) -> [u8; 2]| ShippedBindings::create_picture(timer, RasterTarget::FRAME, shade);
    let map = |shade: fn(u32, u32) -> [u8; 2]| ShippedBindings::create_picture(timer, [256; 2], shade);
    let [width, height] = RasterTarget::FRAME;
    // Facing up in view space, with a few degrees of bumps.
    let normals: Vec<[u8; 2]> = (0..width * height)
      .map(|texel| [(texel * 7 % 13) as u8, 255 - (texel * 3 % 11) as u8])
      .collect();
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::FRAGMENT,
      &Self::fill(timer, &code, view),
      &BTreeMap::from([
        ("depth_target", depth.get_depth().create_view(&Default::default())),
        ("albedo_target", frame(|x, y| [(x ^ y) as u8 | 64, 64])),
        (
          "normal_target",
          ShippedBindings::create_texels(timer, RasterTarget::FRAME, wgpu::TextureFormat::Rg8Unorm, &normals),
        ),
        // Terrain, as the G-buffer's flags mark it (`shaders/common/gbuffer_flags.wgsl`).
        ("material_target", frame(|_, _| [128, 16])),
        ("surface_lowest", Self::lay_surface(timer)),
        ("puddles", Self::lay_puddles(timer)),
        (
          "ripples",
          map(|x, y| [((x * 5) ^ (y * 3)) as u8, (x * 11 + y * 7) as u8]),
        ),
        ("puddle_noise", map(|x, y| [(x / 2 + y / 2) as u8, 255])),
        ("puddle_normal", map(|x, y| [112 + (x * 3 + y) as u8 % 32, 255])),
        ("rain_rings", map(|x, y| [(x ^ y) as u8 / 8, 4])),
      ]),
    );
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("wet patch", Self::MODULE, "vs_fullscreen")
          .with_fragment("fs_wet_patch_puddled")
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_targets(Self::TARGETS.map(|format| Some(format.into())).to_vec()),
      )
      .expect("the shipped wet patch compiles");

    Self { pipeline, bindings }
  }

  /// Creates the map of the level surface, at the ground's height everywhere.
  fn lay_surface(timer: &GpuPassTimer) -> wgpu::TextureView {
    ShippedBindings::create_texels(
      timer,
      [SURFACE_TEXELS; 2],
      wgpu::TextureFormat::R32Float,
      &vec![GROUND; (SURFACE_TEXELS * SURFACE_TEXELS) as usize],
    )
  }

  /// Creates the map of puddles, one in the middle of two cells in three: its place, height and radius.
  fn lay_puddles(timer: &GpuPassTimer) -> wgpu::TextureView {
    let first: f32 = (-SURFACE / 2.0 / CELL + 0.5).floor();
    let puddles: Vec<Vec4> = (0..CELLS * CELLS)
      .map(|cell| {
        let at = |index: u32| (first + index as f32 + 0.5) * CELL;

        Vec4::new(
          at(cell % CELLS),
          at(cell / CELLS),
          GROUND,
          if cell % 3 == 0 { 0.0 } else { RADIUS },
        )
      })
      .collect();

    ShippedBindings::create_texels(timer, [CELLS; 2], wgpu::TextureFormat::Rgba32Float, &puddles)
  }

  /// Returns the buffers of the camera and the storm (`WetUniform`), by their shader names.
  fn fill(timer: &GpuPassTimer, code: &str, view: ClusterView) -> BTreeMap<&'static str, wgpu::Buffer> {
    let window: Vec4 = Vec4::new(0.0, 0.0, SURFACE / 2.0, SURFACE_HEIGHT);
    let wet: ShaderRecord = ShippedShader::declare_record(code, "Wet")
      .with("density", &[1.0_f32])
      .with("time", &[10.0_f32])
      .with("gloss_gain", &[0.8_f32])
      .with("is_puddled", &[1.0_f32])
      // Cover map of one texel, far under the ground.
      .with("cover", &[Vec4::new(0.0, 0.0, 64.0, 20.0)])
      .with("cover_state", &[Vec4::new(1.0, 40.0, 1.5, 0.0)])
      .with("surface", &[window])
      .with(
        "surface_shape",
        &[Vec4::new(SURFACE_TEXELS as f32, SURFACE_DEPTH, CELL, 0.0)],
      )
      .with("water", &[window])
      .with("puddles", &[Vec4::new(1.0, 0.5, 0.4, 1.0)])
      .with("puddle_state", &[Vec4::new(60.0, 1.0, 1.0, 1.0)])
      .with("reach", &[Vec4::new(1.0, 60.0, 20.0, 0.0)])
      .with("patterns", &[Vec4::new(3.0, 0.5, 0.3, 0.0)])
      .with("drying", &[Vec4::new(1.0, 1.0, 0.0, 0.0)])
      .with("rings", &[Vec4::new(30.0, 60.0, 1.0, 0.0)]);

    BTreeMap::from(
      [
        ("camera", view.declare_camera(code).get_bytes()),
        ("wet", wet.get_bytes()),
      ]
      .map(|(name, contents)| (name, ShippedBindings::create_buffer(timer, name, contents))),
    )
  }

  /// Wets the first `1 / share` of the rows below the horizon.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, share: u32) {
    let [width, height] = RasterTarget::FRAME;

    self.bindings.bind(pass);
    pass.set_pipeline(&self.pipeline);
    pass.set_scissor_rect(0, height / 2, width, height / 2 / share);
    pass.draw(0..3, 0..1);
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let view: ClusterView = ClusterView::look_ahead();
  let mut group = criterion.benchmark_group("wet");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    let needed: wgpu::Features = GpuPassTimer::TEXTURE_ARRAYS | GpuPassTimer::WHOLE_FLOATS;

    if !timer.device.features().contains(needed) {
      TestSkip::report(format_args!("{:?} has not {needed:?} here", timer.backend));

      continue;
    }

    let depth: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let ground: StaticClusters = StaticClusters::new_ground(timer, view, GROUND);

    depth.draw(timer, &|pass| ground.record(pass, 1));

    let patch: WetPatch = WetPatch::new(timer, view, &depth);
    let target: RasterTarget = RasterTarget::new_colors(timer, &WetPatch::TARGETS);
    let time = |share: u32, count: u64| timer.time_draws(count, &target, &|pass| patch.record(pass, share));
    let wetted: f32 = target.measure_cover(timer, &|pass| patch.record(pass, 1));
    let puddled: f32 = target.measure_color_cover(timer, WetPatch::SURFACE, &|pass| patch.record(pass, 1));
    let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));

    assert!(
      puddled > 0.05 && puddled < wetted,
      "puddles stand on some of the ground: {puddled} of {wetted}"
    );
    assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
    eprintln!(
      "the rain wets {:.0}% of the view, {:.0}% of it puddles; a pass took {:?}, {:?} for a quarter of it",
      wetted * 100.0,
      puddled * 100.0,
      whole / 64,
      less / 64
    );

    group.bench_function(format!("puddled/{:?}", timer.backend), |bencher| {
      bencher.iter_custom(|count| time(1, count));
    });
  }

  group.finish();
}
