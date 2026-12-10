//! What the refractive rain takes the GPU to draw at its heaviest (`shaders/frame/rain.wgsl`): the streaks over the image
//! shown, and the splashes in the scene, most of whose work is each vertex working out its drop's fall.
//!
//! The rain is made here: 6,000 drops over the 15 m about the eye and 18,000 more out to the default area's edge, over
//! flat ground, falling at the pace of a strong wind; a splash is the engine's model's 36 indices. The light the drops
//! scatter is left dark, which costs what light costs.

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::Criterion;
use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderSource};

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};

/// The drops in the near square, all of which may splash, and those out to the area's edge, which only fall.
const NEAR: u32 = 6000;
const DROPS: u32 = NEAR * 4;
/// Indices of the splash's model.
const SPLASH_INDICES: u32 = 36;
/// The eye's height over the ground, in metres.
const EYE: f32 = 1.8;

/// One of the rain's draws, ready to record.
struct RainDraw {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
  vertices: u32,
}

impl RainDraw {
  const MODULE: &'static str = "frame/rain";

  /// The streaks, over the image shown with no depth of its size.
  fn streaks(timer: &GpuPassTimer) -> Self {
    Self::new(
      timer,
      ["vs_streak_over", "fs_streak_refractive"],
      wgpu::CompareFunction::Always,
      DROPS * 6,
    )
  }

  /// The splashes, in the scene and tested against its depth.
  fn splashes(timer: &GpuPassTimer) -> Self {
    Self::new(
      timer,
      ["vs_splash", "fs_splash_refractive"],
      wgpu::CompareFunction::Greater,
      NEAR * SPLASH_INDICES,
    )
  }

  fn new(
    timer: &GpuPassTimer,
    [vertex, fragment]: [&'static str; 2],
    compare: wgpu::CompareFunction,
    vertices: u32,
  ) -> Self {
    let code: String = ShippedShader.compose(Self::MODULE).expect("the shipped rain composes");
    let drop: wgpu::TextureView = ShippedBindings::create_picture(timer, 64, |_, _| [128, 255]);
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::VERTEX_FRAGMENT,
      &Self::fill(timer, &code),
      &BTreeMap::from([("drop_map", drop.clone()), ("splash_map", drop)]),
    );
    let over: wgpu::BlendComponent = wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
      operation: wgpu::BlendOperation::Add,
    };
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("rain", Self::MODULE, vertex)
          .with_fragment(fragment)
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_depth_stencil(wgpu::DepthStencilState {
            format: RasterTarget::DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
          })
          .with_target(wgpu::ColorTargetState {
            format: RasterTarget::COLOR,
            blend: Some(wgpu::BlendState {
              color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                ..over
              },
              alpha: over,
            }),
            write_mask: wgpu::ColorWrites::ALL,
          }),
      )
      .expect("the shipped rain compiles");

    Self {
      pipeline,
      bindings,
      vertices,
    }
  }

  /// The camera, the rain and the splash's model, by the names the shader binds them under.
  fn fill(timer: &GpuPassTimer, code: &str) -> BTreeMap<&'static str, wgpu::Buffer> {
    let eye: Vec3 = Vec3::new(0.0, EYE, 0.0);
    let view: Mat4 = glam::camera::rh::view::look_at_mat4(eye, eye + Vec3::new(0.0, -0.3, -1.0), Vec3::Y);
    let [width, height] = RasterTarget::SIZE.map(|side| side as f32);
    let projection: Mat4 = glam::camera::rh::proj::directx::perspective(1.0, width / height, 500.0, 0.1);
    let camera: ShaderRecord = ShippedShader::declare_record(code, "Camera")
      .with("view_projection", &[projection * view])
      .with("motion_current", &[projection * view])
      .with("view", &[view])
      .with("projection", &[projection])
      .with("position", &[eye.extend(1.0)])
      .with("viewport", &[Vec4::new(width, height, 0.0, 0.0)]);
    // As `RainUniform` writes the refractive drops, the ground standing at nought under a cover of one texel.
    let rain: ShaderRecord = ShippedShader::declare_record(code, "Rain")
      .with("color", &[Vec4::ONE])
      .with("axis", &[Vec3::new(0.2, -1.0, 0.1).normalize().extend(0.13)])
      .with("window", &[Vec4::new(0.0, 0.0, 64.0, 20.0)])
      .with("cover_shape", &[Vec4::new(1.0, 20.0, 0.0, 0.0)])
      .with("fall", &[Vec4::new(20.0, 30.0, 30.0, 1.0)])
      .with("streak", &[Vec4::new(0.55, 0.1, 24.0, 48.0)])
      .with("look", &[Vec4::new(0.35, 0.2, 1.2, 0.5)])
      .with("splash_look", &[Vec4::new(0.08, 0.5, 0.0, 0.21)])
      .with("aim", &[Vec4::new(0.0, -5.0, width, height)])
      .with("count", &[DROPS])
      .with("time", &[100.0_f32])
      .with("splash_indices", &[SPLASH_INDICES])
      .with("is_refractive", &[1_u32])
      .with("pace", &[1.0_f32])
      .with("near", &[15.0_f32])
      .with("near_count", &[NEAR]);
    // Three crossed quads, each with both its sides.
    let vertices: Vec<[Vec4; 2]> = (0..12)
      .map(|vertex| {
        let turn: f32 = (vertex / 4) as f32 * std::f32::consts::FRAC_PI_3;
        let across: f32 = if vertex % 2 == 0 { -1.0 } else { 1.0 };
        let up: f32 = (vertex % 4 / 2) as f32;

        [
          Vec4::new(turn.cos() * across * 0.05, up * 0.1, turn.sin() * across * 0.05, 1.0),
          Vec4::new(across * 0.5 + 0.5, 1.0 - up, 0.0, 0.0),
        ]
      })
      .collect();
    let indices: Vec<u32> = (0..3)
      .flat_map(|quad| [0, 1, 2, 2, 1, 3, 0, 2, 1, 1, 2, 3].map(|corner| quad * 4 + corner))
      .collect();

    assert_eq!(indices.len() as u32, SPLASH_INDICES);

    BTreeMap::from(
      [
        ("camera", camera.get_bytes()),
        ("rain", rain.get_bytes()),
        ("splash_vertices", bytemuck::cast_slice(&vertices)),
        ("splash_indices", bytemuck::cast_slice(&indices)),
      ]
      .map(|(name, contents)| (name, ShippedBindings::create_buffer(timer, name, contents))),
    )
  }

  /// Draws the first `1 / share` of its drops.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, share: u32) {
    for (index, group) in self.bindings.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }

    pass.set_pipeline(&self.pipeline);
    pass.draw(0..self.vertices / share, 0..1);
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let mut group = criterion.benchmark_group("rain");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    let target: RasterTarget = RasterTarget::new(timer, true);

    for (name, draw) in [
      ("streaks", RainDraw::streaks(timer)),
      ("splashes", RainDraw::splashes(timer)),
    ] {
      let time = |share: u32, count: u64| {
        timer.time_draws(count, &target, &|pass: &mut wgpu::RenderPass<'_>| {
          draw.record(pass, share);
        })
      };
      let cover: f32 = target.measure_cover(timer, &|pass| draw.record(pass, 1));
      let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));

      assert!(cover > 0.0, "the {name} show");
      assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
      eprintln!(
        "{name} over {:.2}% of the view; a pass took {:?}, {:?} for a quarter of them",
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
