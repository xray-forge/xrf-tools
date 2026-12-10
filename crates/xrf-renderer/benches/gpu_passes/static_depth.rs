//! What the static scene's depth alone takes the GPU ahead of its shading (`shaders/static/gbuffer.wgsl`): every cluster
//! pulled from the arenas by the vertex shader, as the frame's other draws of it and every shadow map pull theirs.
//!
//! The level is made here, seen by a camera among it: 4,096 clusters of a sector's walls, 4 m a side and turned every
//! way out to 120 m, and as many of a tree's leaf cards, 1.5 m a side and cut out of their texture, each with vertices
//! and indices of its own. They are drawn in no order, as a cull lists them, into a depth of their own, where the frame
//! keeps its G-buffer's targets attached.

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::Criterion;
use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_core::{PipelineCache, RenderPipelineDescription, ShaderPermutation, ShaderSource};
use xrf_testing::TestSkip;

use crate::gpu::{GpuPassTimer, RasterTarget, ShaderRecord, ShippedBindings, ShippedShader};

/// Clusters of each kind drawn.
const CLUSTERS: u32 = 4096;
/// Quads a cluster's sheet is a side, two triangles each: the 128 a cluster holds.
const SHEET: u32 = 8;
const CLUSTER_VERTICES: u32 = SHEET * SHEET * 6;
/// Metres from the eye the clusters stand, the nearest and the farthest.
const DISTANCE: [f32; 2] = [6.0, 120.0];
/// The surface flags the shader reads (`shaders/static/records.wgsl`).
const HAS_BASE: u32 = 1;
const IS_CUT_OUT: u32 = 32;

/// The frame's own draws: no shadow's, and without the inspections' code.
struct Plain;

impl ShaderPermutation for Plain {
  fn list_constants(&self) -> Vec<(&'static str, f64)> {
    vec![("IS_SHADOW_DRAW", 0.0), ("IS_INSPECTED", 0.0)]
  }

  fn get_wgsl_overrides() -> String {
    String::new()
  }
}

/// Which of the level's surfaces a draw takes: the vertex entry its layout is read by, and its depth's fragment entry.
#[derive(Clone, Copy)]
struct Surfaces {
  vertex: &'static str,
  fragment: &'static str,
  /// Metres a cluster's sheet is a side.
  side: f32,
  /// What a short of its base coordinate is out of.
  coordinate: f32,
  flags: u32,
}

impl Surfaces {
  const WALLS: Self = Self {
    vertex: "vs_baked",
    fragment: "fs_depth_opaque",
    side: 4.0,
    coordinate: 1024.0,
    flags: HAS_BASE,
  };
  const LEAVES: Self = Self {
    vertex: "vs_tree",
    fragment: "fs_depth_cut_out",
    side: 1.5,
    coordinate: 2048.0,
    flags: HAS_BASE | IS_CUT_OUT,
  };
}

/// The clusters of one kind of surface, ready to draw.
struct StaticDepth {
  pipeline: wgpu::RenderPipeline,
  bindings: ShippedBindings,
}

impl StaticDepth {
  const MODULE: &'static str = "static/gbuffer";

  fn new(timer: &GpuPassTimer, surfaces: Surfaces) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped static draws compose");
    let leaf: wgpu::TextureView = ShippedBindings::create_picture(timer, 256, |x, y| {
      let blade: Vec2 = (Vec2::new(x as f32, y as f32) / 32.0).fract() - 0.5;

      [128, if blade.length() < 0.4 { 255 } else { 0 }]
    });
    let bindings: ShippedBindings = ShippedBindings::new(
      timer,
      &code,
      wgpu::ShaderStages::VERTEX_FRAGMENT,
      &Self::fill(timer, &code, surfaces),
      &BTreeMap::from([("textures", leaf)]),
    );
    let pipeline: wgpu::RenderPipeline = PipelineCache::new()
      .get_render_pipeline(
        &timer.device,
        &ShippedShader,
        &RenderPipelineDescription::new("static depth", Self::MODULE, surfaces.vertex)
          .with_fragment(surfaces.fragment)
          .with_permutation(&Plain)
          .with_bind_group_layouts(&bindings.list_layouts())
          .with_primitive(wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
          })
          .with_depth_stencil(wgpu::DepthStencilState {
            format: RasterTarget::DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
          }),
      )
      .expect("the shipped static draws compile");

    Self { pipeline, bindings }
  }

  /// The camera and the level's clusters, by the names the shader binds them under.
  fn fill(timer: &GpuPassTimer, code: &str, surfaces: Surfaces) -> BTreeMap<&'static str, wgpu::Buffer> {
    let view: Mat4 = glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
    let [width, height] = RasterTarget::SIZE;
    let projection: Mat4 = glam::camera::rh::proj::directx::perspective(1.0, width as f32 / height as f32, 500.0, 0.1);
    let camera: ShaderRecord = ShippedShader::declare_record(code, "Camera")
      .with("view_projection", &[projection * view])
      .with("view", &[view])
      .with("projection", &[projection])
      .with("viewport", &[Vec4::new(width as f32, height as f32, 0.0, 0.0)]);
    let place: ShaderRecord = ShippedShader::declare_record(code, "Place")
      .with("transform", &[Mat4::IDENTITY])
      .with("info", &[Vec4::X]);
    let surface: ShaderRecord = ShippedShader::declare_record(code, "Surface")
      .with("tiling", &[1.0_f32])
      .with("alpha_reference", &[0.5_f32])
      .with("flags", &[surfaces.flags]);
    let sheets: Sheets = Sheets::stand(code, surfaces);
    let lists: Vec<[u32; 2]> = (0..CLUSTERS).map(|cluster| [cluster, 0]).collect();

    BTreeMap::from(
      [
        ("camera", camera.get_bytes()),
        ("places", place.get_bytes()),
        ("surfaces", surface.get_bytes()),
        ("clusters", &sheets.clusters),
        ("words", bytemuck::cast_slice(&sheets.words)),
        ("indices", bytemuck::cast_slice(&sheets.indices)),
        ("lists", bytemuck::cast_slice(&lists)),
      ]
      .map(|(name, contents)| (name, ShippedBindings::create_buffer(timer, name, contents))),
    )
  }

  /// Draws the first `clusters` of them.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, clusters: u32) {
    for (index, group) in self.bindings.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }

    pass.set_pipeline(&self.pipeline);
    pass.draw(0..CLUSTER_VERTICES, 0..clusters);
  }
}

/// The clusters' records and the arenas their vertices and indices lie in, each cluster a sheet of its own.
#[derive(Default)]
struct Sheets {
  clusters: Vec<u8>,
  words: Vec<[u32; 8]>,
  indices: Vec<u32>,
}

impl Sheets {
  fn stand(code: &str, surfaces: Surfaces) -> Self {
    let mut sheets: Self = Self::default();
    let mut random: u32 = 0x2545_f491;
    let mut next = || -> f32 {
      random ^= random << 13;
      random ^= random >> 17;
      random ^= random << 5;

      (random >> 8) as f32 / 16_777_216.0
    };

    for _ in 0..CLUSTERS {
      let way: f32 = (next() - 0.5) * 1.6;
      let distance: f32 = DISTANCE[0] + (DISTANCE[1] - DISTANCE[0]) * next();
      let middle: Vec3 = Vec3::new(way.sin(), (next() - 0.5) * 0.8, -way.cos()) * distance;

      sheets.push(code, surfaces, middle, next() * std::f32::consts::TAU);
    }

    sheets
  }

  /// A cluster standing about `middle`, turned by `yaw`.
  fn push(&mut self, code: &str, surfaces: Surfaces, middle: Vec3, yaw: f32) {
    let first: u32 = self.words.len() as u32;
    let along: Vec3 = Vec3::new(yaw.cos(), 0.0, yaw.sin()) * surfaces.side;

    self.clusters.extend_from_slice(
      ShippedShader::declare_record(code, "Cluster")
        .with("first_index", &[self.indices.len() as u32])
        .with("triangles", &[SHEET * SHEET * 2])
        .with("vertex_start", &[first])
        .get_bytes(),
    );

    for down in 0..=SHEET {
      for across in 0..=SHEET {
        let at: Vec2 = Vec2::new(across as f32, down as f32) / SHEET as f32;
        let place: Vec3 = middle + along * (at.x - 0.5) + Vec3::Y * surfaces.side * (0.5 - at.y);
        let [u, v] = (at * surfaces.coordinate)
          .to_array()
          .map(|share| u32::from((share as i16).cast_unsigned()));

        // Directions straight along an axis, whose fourth bytes carry no fraction of the coordinate.
        self.words.push([
          place.x.to_bits(),
          place.y.to_bits(),
          place.z.to_bits(),
          0x0080_ff80,
          0x00ff_8080,
          0x0080_80ff,
          u | (v << 16),
          0,
        ]);
      }
    }

    for down in 0..SHEET {
      for across in 0..SHEET {
        let corner: u32 = down * (SHEET + 1) + across;

        self
          .indices
          .extend([0, SHEET + 1, 1, 1, SHEET + 1, SHEET + 2].map(|step| corner + step));
      }
    }
  }
}

pub(crate) fn bench(criterion: &mut Criterion, timers: &[GpuPassTimer]) {
  let mut group = criterion.benchmark_group("static_depth");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in timers {
    if !timer.device.features().contains(GpuPassTimer::TEXTURE_ARRAYS) {
      TestSkip::report(format_args!("{:?} has no arrays of textures here", timer.backend));

      continue;
    }

    let target: RasterTarget = RasterTarget::new(timer, false);

    for (name, surfaces) in [("walls", Surfaces::WALLS), ("leaves", Surfaces::LEAVES)] {
      let depth: StaticDepth = StaticDepth::new(timer, surfaces);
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
