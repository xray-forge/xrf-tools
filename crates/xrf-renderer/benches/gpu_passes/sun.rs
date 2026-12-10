//! What the sun takes the GPU to light the G-buffer by (`shaders/frame/sun.wgsl`): at every pixel its plane read from
//! the depth about it, the cascades' maps filtered and compared, and the one BRDF its light is split by.
//!
//! The frame is the benches' own level (`static_clusters`), its walls seen by the eye and shadowing one another in the
//! four default cascades, every wall lit as one facing the eye; the contact shadows are handed in lit.

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::Criterion;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderPermutation, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};
use crate::static_clusters::{CLUSTERS, ClusterUse, ClusterView, StaticClusters, Surfaces};
use crate::sun_cascades::{RESOLUTION, SUN, WIDTHS, draw_cascades};

/// The texels the cascades' filter reaches each way, which the pipeline fixes.
#[derive(Clone, Copy)]
struct FilterReach(u8);

impl ShaderPermutation for FilterReach {
  fn list_constants(&self) -> Vec<(&'static str, f64)> {
    vec![("SUN_FILTER_REACH", f64::from(self.0))]
  }

  fn get_wgsl_overrides() -> String {
    String::new()
  }
}

/// The sun's pass over the level's frame, ready to record.
struct SunLight {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl SunLight {
  const MODULE: &'static str = "frame/sun";
  /// The light, how much of the sun is seen and the specular split from the light.
  const TARGETS: [wgpu::TextureFormat; 3] = [RasterTarget::COLOR, wgpu::TextureFormat::R8Unorm, RasterTarget::COLOR];

  fn new(timer: &GpuPassTimer, depth: &RasterTarget, reach: FilterReach) -> Self {
    let code: String = ShippedShader.compose(Self::MODULE).expect("the shipped sun composes");
    let (maps, matrices) = draw_cascades(timer);
    let picture = |shade: fn(u32, u32) -> [u8; 2]| ShippedBindings::create_picture(timer, RasterTarget::FRAME, shade);
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::FRAGMENT,
      &Self::fill(timer, &code, matrices),
      &BTreeMap::from([
        ("depth_target", depth.get_depth().create_view(&Default::default())),
        ("sun_maps_cascades", maps),
        ("albedo_target", picture(|x, y| [(x ^ y) as u8, 64])),
        // Bumps of some degrees about the eye's own direction, and surfaces no flag marks.
        ("normal_target", picture(|x, y| [((x * 7 + y * 3) % 24) as u8, 0])),
        ("material_target", picture(|_, _| [128, 0])),
        ("contact_shadows", picture(|_, _| [255, 255])),
      ]),
    );
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("sun", Self::MODULE, "vs_fullscreen")
          .with_fragment("fs_sun_split")
          .with_permutation(&reach)
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_targets(Self::TARGETS.map(|format| Some(format.into())).to_vec()),
      )
      .expect("the shipped sun compiles");

    Self { pipeline, bindings }
  }

  /// The camera, the sun and the cascades as their maps were drawn, by the names the shader binds them under.
  fn fill(timer: &GpuPassTimer, code: &str, matrices: [Mat4; 4]) -> BTreeMap<&'static str, wgpu::Buffer> {
    let ClusterView {
      view,
      projection,
      size: [width, height],
    } = ClusterView::look_ahead();
    let camera: ShaderRecord = ShippedShader::declare_record(code, "Camera")
      .with("view_projection", &[projection * view])
      .with("inverse_view_projection", &[(projection * view).inverse()])
      .with("view", &[view])
      .with("projection", &[projection])
      .with("inverse_projection", &[projection.inverse()])
      .with("position", &[Vec4::W])
      .with("viewport", &[Vec4::new(width as f32, height as f32, 0.0, 0.0)]);
    let lighting: ShaderRecord = ShippedShader::declare_record(code, "Lighting")
      .with("to_sun", &[view.transform_vector3(-SUN.normalize()).extend(0.0)])
      .with("sun", &[Vec4::ONE])
      .with("pre_exposure", &[Vec4::ONE]);
    let shadows: ShaderRecord = ShippedShader::declare_record(code, "Shadows")
      .with("matrices", &matrices)
      .with("texels", &WIDTHS.map(|width| width / RESOLUTION as f32))
      .with("forward", &[Vec3::NEG_Z.extend(0.0)])
      .with("count", &[WIDTHS.len() as u32])
      .with("resolution", &[RESOLUTION as f32])
      .with("bias", &[1.5_f32])
      .with("blends", &[Vec4::splat(0.25)]);

    BTreeMap::from(
      [
        ("camera", camera.get_bytes()),
        ("lighting", lighting.get_bytes()),
        ("shadows", shadows.get_bytes()),
      ]
      .map(|(name, contents)| (name, ShippedBindings::create_buffer(timer, name, contents))),
    )
  }

  /// Lights the first `1 / share` of the frame's rows.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, share: u32) {
    let [width, height] = RasterTarget::FRAME;

    self.bindings.bind(pass);
    pass.set_pipeline(&self.pipeline);
    pass.set_scissor_rect(0, 0, width, height / share);
    pass.draw(0..3, 0..1);
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let view: ClusterView = ClusterView::look_ahead();
  let mut group = criterion.benchmark_group("sun");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let depth: RasterTarget = RasterTarget::new_depth(timer, view.size);
    let walls: StaticClusters = StaticClusters::new(timer, Surfaces::WALLS, ClusterUse::Frame, view);
    let drawn: f32 = depth.measure_cover(timer, &|pass| walls.record(pass, CLUSTERS));
    let light: RasterTarget = RasterTarget::new_colors(timer, &SunLight::TARGETS);

    // The default filter, and the widest the settings allow.
    for (name, reach) in [("default", FilterReach(2)), ("widest", FilterReach(3))] {
      let sun: SunLight = SunLight::new(timer, &depth, reach);
      let time = |share: u32, count: u64| timer.time_draws(count, &light, &|pass| sun.record(pass, share));
      let lit: f32 = light.measure_cover(timer, &|pass| sun.record(pass, 1));
      let (whole, less): (Duration, Duration) = (time(1, 64), time(4, 64));

      assert!(
        lit > 0.0 && lit < drawn,
        "the sun reaches some of what is drawn: {lit} of {drawn}"
      );
      assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
      eprintln!(
        "the sun reaches {:.0}% of the view, {:.0}% of it drawn; a pass took {:?}, {:?} for a quarter of it",
        lit * 100.0,
        drawn * 100.0,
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
