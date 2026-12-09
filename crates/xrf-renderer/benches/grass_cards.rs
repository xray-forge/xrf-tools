//! What standing the grass's shadow cards takes the GPU each frame the grass casts shadows (`shaders/grass/cards.wgsl`),
//! by the GPU's own stamps at the pass's two ends, on each backend the machine has hardware for.
//!
//! The level is made here: a ring of 49 slots a side planted with 8 to 25 tufts a slot, four models of 12 to 28
//! triangles, standing as cards to 50 m, two tufts in three waving in the engine's wind and four benders among them. It
//! is dry, so no tuft is measured against a puddle. The pass is the renderer's: the shipped module with the pipeline
//! cache's own runtime checks, its three dispatches recorded together.
//!
//! A time holds for its machine, GPU, backend and power state alone. Every backend is timed the same way, a backend that
//! writes no timestamps skipped and told.

#![expect(
  clippy::print_stderr,
  reason = "what a time was taken on is told beside it, where Criterion writes its own notes"
)]

mod gpu;

use std::collections::BTreeMap;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::{ComputePipelineDescription, PipelineCache, ShaderSource};

use crate::gpu::{GpuPassTimer, ShaderRecord, ShippedBinding, ShippedShader};

/// Slots the ring reaches each way from the eye's, the default radius of 49 m, and the slots a side of it.
const REACH: i32 = 24;
const LINE: i32 = REACH * 2 + 1;
/// Metres a slot spans.
const SLOT_METERS: f32 = 2.0;
/// Tufts a slot holds at most, the default density's.
const PER_CELL: u32 = 25;
/// The slot the eye stands in, off the origin so the ring is turned round in its cells.
const CENTER: [i32; 2] = [131, -77];
/// Metres from the eye the cards stand to, the default shadow radius.
const CARD_REACH: f32 = 50.0;
/// Triangles the cards hold, and words one takes in their two buffers.
const CAPACITY: u32 = 1 << 20;
const VERTEX_WORDS: u32 = 9;
const TRIANGLE_WORDS: u32 = 4;
/// Triangles of each model, two crossed quads a blade.
const MODEL_TRIANGLES: [u32; 4] = [12, 16, 20, 28];
const WORKGROUP: u32 = 64;
/// A ground normal straight up, as a tuft packs it.
const GROUND_UP: f32 = 512.0 * 1024.0 + 512.0;

/// The grass cards' pass over a level made here, ready to record.
struct GrassCards {
  pipelines: Vec<wgpu::ComputePipeline>,
  groups: Vec<wgpu::BindGroup>,
  /// Workgroups of each pipeline's dispatch.
  sizes: [u32; 3],
  count: wgpu::Buffer,
}

impl GrassCards {
  const MODULE: &'static str = "grass/cards";
  const ENTRIES: [&'static str; 3] = ["cs_clear_cards", "cs_grass_cards", "cs_card_draw"];

  /// The pass standing the cards within `reach` metres of the eye.
  fn new(timer: &GpuPassTimer, reach: f32) -> Self {
    let code: String = ShippedShader
      .compose(Self::MODULE)
      .expect("the shipped grass cards compose");
    let buffers: BTreeMap<&'static str, wgpu::Buffer> = Self::fill(timer, &code, reach);
    let slots: u32 = (reach / SLOT_METERS) as u32 + 2;
    let window: u32 = (slots * 2 + 1).pow(2);
    let sizes: [u32; 3] = [CAPACITY.div_ceil(WORKGROUP), (window * PER_CELL).div_ceil(WORKGROUP), 1];

    assert!(
      sizes
        .iter()
        .all(|size| *size <= timer.device.limits().max_compute_workgroups_per_dimension),
      "each dispatch is one row of workgroups"
    );

    let cache: PipelineCache = PipelineCache::new();
    let (layouts, groups): (Vec<wgpu::BindGroupLayout>, Vec<wgpu::BindGroup>) = ShippedShader::declare_groups(&code)
      .iter()
      .map(|group| Self::bind(timer, group, &buffers))
      .unzip();
    let layouts: Vec<Option<&wgpu::BindGroupLayout>> = layouts.iter().map(Some).collect();

    Self {
      pipelines: Self::ENTRIES
        .iter()
        .map(|entry| {
          cache
            .get_compute_pipeline(
              &timer.device,
              &ShippedShader,
              &ComputePipelineDescription::new(entry, Self::MODULE, entry).with_bind_group_layouts(&layouts),
            )
            .expect("the shipped grass cards compile")
        })
        .collect(),
      groups,
      sizes,
      count: buffers["card_count"].clone(),
    }
  }

  /// The layout of one of the shader's groups, and the buffers of its names bound in it; a name the level gives
  /// nothing is bound to room the cards leave alone.
  fn bind(
    timer: &GpuPassTimer,
    group: &BTreeMap<u32, ShippedBinding>,
    buffers: &BTreeMap<&'static str, wgpu::Buffer>,
  ) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let device: &wgpu::Device = &timer.device;
    let spare: Vec<wgpu::Buffer> = group
      .iter()
      .map(|_| Self::create(timer, "unread", &[0; 1024]))
      .collect();
    let puddles: wgpu::TextureView = device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("no puddles"),
        size: wgpu::Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        texture_binding_view_dimension: None,
        view_formats: &[],
      })
      .create_view(&wgpu::TextureViewDescriptor::default());
    let layout: wgpu::BindGroupLayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("grass cards"),
      entries: &group
        .iter()
        .map(|(binding, declared)| wgpu::BindGroupLayoutEntry {
          binding: *binding,
          visibility: wgpu::ShaderStages::COMPUTE,
          ty: declared.ty,
          count: None,
        })
        .collect::<Vec<wgpu::BindGroupLayoutEntry>>(),
    });
    let bound: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("grass cards"),
      layout: &layout,
      entries: &group
        .iter()
        .zip(&spare)
        .map(|((binding, declared), spare)| wgpu::BindGroupEntry {
          binding: *binding,
          resource: match declared.ty {
            wgpu::BindingType::Texture { .. } => wgpu::BindingResource::TextureView(&puddles),
            _ => buffers.get(declared.name.as_str()).unwrap_or(spare).as_entire_binding(),
          },
        })
        .collect::<Vec<wgpu::BindGroupEntry<'_>>>(),
    });

    (layout, bound)
  }

  fn create(timer: &GpuPassTimer, label: &str, contents: &[u8]) -> wgpu::Buffer {
    timer.device.create_buffer_init(&BufferInitDescriptor {
      label: Some(label),
      contents,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_SRC,
    })
  }

  /// The level, the planting and the cards' own room, by the names the shader binds them under.
  fn fill(timer: &GpuPassTimer, code: &str, reach: f32) -> BTreeMap<&'static str, wgpu::Buffer> {
    let eye: Vec4 = Vec4::new(
      CENTER[0] as f32 * SLOT_METERS + 0.7,
      1.8,
      CENTER[1] as f32 * SLOT_METERS + 1.1,
      1.0,
    );
    let params: ShaderRecord = ShippedShader::declare_record(code, "GrassParams")
      .with("eye", &[eye])
      .with("center", &CENTER)
      .with("reach", &[REACH])
      .with("fade", &[2.0 * REACH as f32 - 0.5])
      .with("height", &[1.0_f32])
      // The engine's least screen area, 3.5 pixels a side, of a 2560 by 1440 frame.
      .with("discard_below", &[3.5_f32 * 3.5 / (2560.0 * 1440.0)])
      .with("generation", &[1_u32])
      .with("per_cell", &[PER_CELL])
      .with("model_count", &[MODEL_TRIANGLES.len() as u32])
      .with("card_reach", &[reach])
      .with("card_fade", &[reach * 0.2])
      .with("card_slots", &[(reach / SLOT_METERS) as i32 + 2])
      .with("card_thin_from", &[40.0_f32]);
    let benders: Vec<Vec4> = (0..4)
      .flat_map(|bender| {
        let aside: f32 = bender as f32 * 3.0;

        [
          Vec4::new(eye.x + aside, 0.2, -eye.z - aside, 0.0),
          Vec4::new(0.0, -2.0, 0.0, 1.0),
        ]
      })
      .collect();
    let wind: ShaderRecord = ShippedShader::declare_record(code, "GrassWind")
      .with("wind_1", &[Vec4::new(0.06, 0.0, 0.03, 0.0)])
      .with("wind_2", &[Vec4::new(0.04, 0.0, 0.05, 0.0)])
      .with("wave_1", &[Vec4::new(0.2, 0.0, 0.6, 1.3)])
      .with("wave_2", &[Vec4::new(0.5, 0.0, 0.3, 2.1)])
      .with("benders", &benders)
      .with("bending", &[Vec4::new(1.0, 1.0, 1.0, 4.0)]);
    let puddles: ShaderRecord = ShippedShader::declare_record(code, "GrassPuddles");
    let models: Models = Models::new(code);
    let ring: Ring = Ring::plant();
    let room = |label: &str, words: u32| Self::create(timer, label, &vec![0; words as usize * 4]);

    BTreeMap::from([
      ("params", Self::create(timer, "params", params.get_bytes())),
      ("wind", Self::create(timer, "wind", wind.get_bytes())),
      (
        "puddle_window",
        Self::create(timer, "puddle window", puddles.get_bytes()),
      ),
      ("models", Self::create(timer, "models", &models.records)),
      (
        "positions",
        Self::create(timer, "positions", bytemuck::cast_slice(&models.positions)),
      ),
      ("uvs", Self::create(timer, "uvs", bytemuck::cast_slice(&models.uvs))),
      (
        "indices",
        Self::create(timer, "indices", bytemuck::cast_slice(&models.indices)),
      ),
      ("keys", Self::create(timer, "keys", bytemuck::cast_slice(&ring.keys))),
      (
        "shapes",
        Self::create(timer, "shapes", bytemuck::cast_slice(&ring.shapes)),
      ),
      (
        "cached",
        Self::create(timer, "cached", bytemuck::cast_slice(&ring.cached)),
      ),
      ("card_vertices", room("card vertices", CAPACITY * VERTEX_WORDS)),
      ("card_triangles", room("card triangles", CAPACITY * TRIANGLE_WORDS)),
      ("card_count", room("card count", 4)),
      ("card_draw", room("card draw", 4)),
    ])
  }

  fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
    for (index, group) in self.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }

    for (pipeline, size) in self.pipelines.iter().zip(self.sizes) {
      pass.set_pipeline(pipeline);
      pass.dispatch_workgroups(size, 1, 1);
    }
  }
}

/// The models' records and the arenas their triangles lie in: blades of crossed quads.
struct Models {
  records: Vec<u8>,
  positions: Vec<[f32; 3]>,
  uvs: Vec<Vec2>,
  indices: Vec<u32>,
}

impl Models {
  const RADIUS: f32 = 0.45;
  const HEIGHT: f32 = 0.6;

  fn new(code: &str) -> Self {
    let mut models: Self = Self {
      records: Vec::new(),
      positions: Vec::new(),
      uvs: Vec::new(),
      indices: Vec::new(),
    };

    for triangles in MODEL_TRIANGLES {
      let first_index: u32 = models.indices.len() as u32;

      for quad in 0..triangles / 2 {
        models.push_quad(quad as f32 * 2.4);
      }

      models.records.extend_from_slice(
        ShippedShader::declare_record(code, "GrassModel")
          .with("shape", &[Vec4::new(0.8, 1.2, Self::RADIUS, Self::HEIGHT)])
          .with("is_waving", &[1.0_f32])
          .with("index_count", &[triangles * 3])
          .with("first_index", &[first_index])
          .get_bytes(),
      );
    }

    models
  }

  /// A quad standing on the ground, turned by `yaw` about its foot.
  fn push_quad(&mut self, yaw: f32) {
    let first: u32 = self.positions.len() as u32;
    let way: Vec2 = Vec2::from_angle(yaw) * Self::RADIUS;

    for (side, up) in [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
      self.positions.push([way.x * side, up * Self::HEIGHT, way.y * side]);
      self.uvs.push(Vec2::new(side * 0.5 + 0.5, 1.0 - up));
    }

    self.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
  }
}

/// The ring's cells and the tufts they hold, planted as the planting leaves them.
struct Ring {
  keys: Vec<[u32; 4]>,
  shapes: Vec<Vec4>,
  cached: Vec<[Vec4; 2]>,
}

impl Ring {
  fn plant() -> Self {
    let cells: usize = (LINE * LINE) as usize;
    let mut ring: Self = Self {
      keys: vec![[0; 4]; cells],
      shapes: vec![Vec4::new(0.0, 0.0, 0.7, 0.9); cells],
      cached: vec![[Vec4::ZERO; 2]; cells * PER_CELL as usize],
    };
    let mut random: u32 = 0x2545_f491;
    let mut next = || -> f32 {
      random ^= random << 13;
      random ^= random >> 17;
      random ^= random << 5;

      (random >> 8) as f32 / 16_777_216.0
    };

    for z in CENTER[1] - REACH..=CENTER[1] + REACH {
      for x in CENTER[0] - REACH..=CENTER[0] + REACH {
        let cell: usize = (z.rem_euclid(LINE) * LINE + x.rem_euclid(LINE)) as usize;
        let held: u32 = 8 + (next() * 18.0) as u32;

        ring.keys[cell] = [x.cast_unsigned(), z.cast_unsigned(), 1, held];

        for tuft in 0..held as usize {
          let model: f32 = (next() * MODEL_TRIANGLES.len() as f32).floor();
          let wave: f32 = (next() * 3.0).floor();

          ring.cached[cell * PER_CELL as usize + tuft] = [
            Vec4::new(
              (x as f32 + next()) * SLOT_METERS,
              0.0,
              -(z as f32 + next()) * SLOT_METERS,
              next() * std::f32::consts::TAU,
            ),
            Vec4::new(0.8 + next() * 0.4, model, wave, GROUND_UP),
          ];
        }
      }
    }

    ring
  }
}

fn bench(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("grass_cards");

  group.sample_size(50).measurement_time(Duration::from_secs(4));

  for timer in GpuPassTimer::list() {
    let cards: GrassCards = GrassCards::new(&timer, CARD_REACH);
    let near: GrassCards = GrassCards::new(&timer, CARD_REACH / 4.0);
    let time = |cards: &GrassCards, count: u64| timer.time(count, &|pass| cards.record(pass));

    // A quarter of the reach stands a small share of the tufts, so a time that does not fall with it is no measure.
    let (whole, less): (Duration, Duration) = (time(&cards, 64), time(&near, 64));
    let stood: u32 = timer.read_words(&cards.count)[0];

    assert!(less < whole, "the pass's time follows its work: {less:?} for {whole:?}");
    assert!(
      (CAPACITY / 4..CAPACITY).contains(&stood),
      "the cards stand and fit: {stood} triangles"
    );
    eprintln!(
      "{stood} triangles stood; a pass took {:?}, {:?} at a quarter of the reach",
      whole / 64,
      less / 64
    );

    group.bench_function(format!("{:?}", timer.backend), |bencher| {
      bencher.iter_custom(|count| time(&cards, count));
    });
  }

  group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
