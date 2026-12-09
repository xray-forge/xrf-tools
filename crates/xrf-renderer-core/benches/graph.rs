//! What one frame's graph costs the render thread before anything is recorded, over a frame declared here the size of a
//! large level's: 115 passes in nine encode groups, drawing from 48 imported textures and 72 imported buffers into 60
//! transients. Nothing needs a GPU: the passes record nothing.
//!
//! - **Declare.** The frame's resources and passes named, each pass with its accesses, its attachments and a recording.
//! - **Compile.** The graph declared turned into one ready to execute, the declaring left out of the time.
//! - **Describe.** What the compile made of it, told for a report, as a viewport reporting its graph asks four times a
//!   second.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use xrf_renderer_core::{
  CompiledGraph, FrameGraph, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor, GraphColorAttachment,
  GraphCompileOptions, GraphDepthAttachment, GraphOwner, GraphTexture, GraphTextureAccess, GraphTextureDescriptor,
};

/// The encode groups, each drawing one block of the frame.
const GROUPS: [&str; 8] = [
  "occlusion",
  "scene",
  "shadows",
  "lighting",
  "reflections",
  "effects",
  "resolve",
  "post",
];

/// Blocks a group draws, each of [`PASSES_PER_BLOCK`] passes.
const BLOCKS_PER_GROUP: usize = 2;
const PASSES_PER_BLOCK: usize = 7;

/// Resources the scene keeps between frames.
const IMPORTED_TEXTURES: usize = 48;
const IMPORTED_BUFFERS: usize = 72;

const WIDTH: u32 = 3840;
const HEIGHT: u32 = 2160;

/// What the scene keeps, as a frame imports it.
struct Scene {
  textures: Vec<GraphTexture>,
  buffers: Vec<GraphBuffer>,
}

impl Scene {
  fn import(graph: &mut FrameGraph<'_>) -> Self {
    Self {
      textures: (0..IMPORTED_TEXTURES)
        .map(|_| {
          graph.import_texture(GraphTextureDescriptor::new_2d(
            "kept",
            2048,
            2048,
            wgpu::TextureFormat::Rgba8Unorm,
          ))
        })
        .collect(),
      buffers: (0..IMPORTED_BUFFERS)
        .map(|_| graph.import_buffer(GraphBufferDescriptor::new("records", 1 << 20)))
        .collect(),
    }
  }

  fn texture(&self, index: usize) -> GraphTexture {
    self.textures[index % self.textures.len()]
  }

  fn buffer(&self, index: usize) -> GraphBuffer {
    self.buffers[index % self.buffers.len()]
  }
}

/// Declares one block: a dispatch listing what to draw, three draws of it into the block's own targets, two dispatches
/// filtering them, and a draw of the result over the picture.
fn declare_block(graph: &mut FrameGraph<'_>, scene: &Scene, picture: GraphTexture, depth: GraphTexture, block: usize) {
  // Half the blocks run at half size, so two sizes of transient are pooled.
  let shift: u32 = (block % 2) as u32;
  let mut transient = |label: &'static str, format: wgpu::TextureFormat| {
    graph.create_texture(GraphTextureDescriptor::new_2d(
      label,
      WIDTH >> shift,
      HEIGHT >> shift,
      format,
    ))
  };
  let color: GraphTexture = transient("block color", wgpu::TextureFormat::Rgba16Float);
  let own_depth: GraphTexture = transient("block depth", wgpu::TextureFormat::Depth32Float);
  let filtered: GraphTexture = transient("block filtered", wgpu::TextureFormat::Rgba16Float);
  let args: GraphBuffer = graph.create_buffer(GraphBufferDescriptor::new("block arguments", 4096));

  graph
    .add_compute_pass("block cull")
    .texture(depth, GraphTextureAccess::Sampled)
    .buffer(scene.buffer(block), GraphBufferAccess::StorageRead)
    .buffer(scene.buffer(block + 1), GraphBufferAccess::StorageRead)
    .buffer(scene.buffer(block + 2), GraphBufferAccess::Uniform)
    .buffer(args, GraphBufferAccess::StorageWrite)
    .record(|_| {});

  for draw in 0..3 {
    let is_first: bool = draw == 0;

    graph
      .add_raster_pass("block draw")
      .color(GraphColorAttachment::new(
        color,
        if is_first {
          wgpu::LoadOp::Clear(wgpu::Color::BLACK)
        } else {
          wgpu::LoadOp::Load
        },
      ))
      .depth(GraphDepthAttachment::new(
        own_depth,
        if is_first {
          wgpu::LoadOp::Clear(0.0)
        } else {
          wgpu::LoadOp::Load
        },
      ))
      .texture(scene.texture(block * 3 + draw), GraphTextureAccess::Sampled)
      .texture(scene.texture(block * 3 + draw + 1), GraphTextureAccess::Sampled)
      .buffer(args, GraphBufferAccess::Indirect)
      .buffer(scene.buffer(block * 4 + draw), GraphBufferAccess::Vertex)
      .buffer(scene.buffer(block * 4 + draw + 1), GraphBufferAccess::Index)
      .buffer(scene.buffer(block * 4 + draw + 2), GraphBufferAccess::StorageRead)
      .record(|_| {});
  }

  graph
    .add_compute_pass("block filter")
    .texture(color, GraphTextureAccess::Sampled)
    .texture(own_depth, GraphTextureAccess::Sampled)
    .texture(depth, GraphTextureAccess::Sampled)
    .texture(filtered, GraphTextureAccess::StorageWrite)
    .buffer(scene.buffer(block + 3), GraphBufferAccess::Uniform)
    .record(|_| {});
  graph
    .add_compute_pass("block sharpen")
    .texture(color, GraphTextureAccess::Sampled)
    .texture(filtered, GraphTextureAccess::StorageReadWrite)
    .buffer(scene.buffer(block + 4), GraphBufferAccess::Uniform)
    .record(|_| {});
  graph
    .add_raster_pass("block compose")
    .color(GraphColorAttachment::new(picture, wgpu::LoadOp::Load))
    .texture(filtered, GraphTextureAccess::Sampled)
    .texture(depth, GraphTextureAccess::Sampled)
    .tag("jittered")
    .record(|_| {});
}

/// Declares the whole frame: its depth and picture started, every group's blocks, and the picture presented.
fn declare(graph: &mut FrameGraph<'static>) {
  let scene: Scene = Scene::import(graph);
  let window: GraphTexture = graph.import_texture(GraphTextureDescriptor::new_2d(
    "window",
    WIDTH,
    HEIGHT,
    wgpu::TextureFormat::Bgra8Unorm,
  ));
  let picture: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
    "picture",
    WIDTH,
    HEIGHT,
    wgpu::TextureFormat::Rgba16Float,
  ));
  let depth: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
    "depth",
    WIDTH,
    HEIGHT,
    wgpu::TextureFormat::Depth32Float,
  ));

  graph.begin_owner(GraphOwner::View(1));
  graph
    .add_raster_pass("prepass")
    .color(GraphColorAttachment::new(
      picture,
      wgpu::LoadOp::Clear(wgpu::Color::BLACK),
    ))
    .depth(GraphDepthAttachment::new(depth, wgpu::LoadOp::Clear(0.0)))
    .buffer(scene.buffer(0), GraphBufferAccess::Vertex)
    .record(|_| {});

  for (index, group) in GROUPS.into_iter().enumerate() {
    graph.begin_group(group);

    for block in 0..BLOCKS_PER_GROUP {
      declare_block(graph, &scene, picture, depth, index * BLOCKS_PER_GROUP + block);
    }
  }

  graph.begin_group("window");
  graph.begin_owner(GraphOwner::Frame);
  graph
    .add_raster_pass("present")
    .color(GraphColorAttachment::new(
      window,
      wgpu::LoadOp::Clear(wgpu::Color::BLACK),
    ))
    .texture(picture, GraphTextureAccess::Sampled)
    .record(|_| {});
}

fn declared() -> FrameGraph<'static> {
  let mut graph: FrameGraph<'static> = FrameGraph::new();

  declare(&mut graph);

  graph
}

fn compiled() -> CompiledGraph<'static> {
  declared()
    .compile(&GraphCompileOptions::default())
    .expect("the frame compiles")
}

fn bench_graph(criterion: &mut Criterion) {
  let passes: usize = GROUPS.len() * BLOCKS_PER_GROUP * PASSES_PER_BLOCK + 2;
  let frame: CompiledGraph<'static> = compiled();

  assert_eq!(frame.list_pass_names().len(), passes, "nothing of the frame is culled");
  assert_eq!(frame.get_groups().len(), GROUPS.len() + 2, "each group records apart");
  assert!(
    frame.get_render_pass_count() < passes / 2,
    "each block's draws share one render pass"
  );
  assert!(
    frame.describe().pooled_count < frame.describe().transients.len(),
    "blocks share their transients"
  );

  let mut group = criterion.benchmark_group("graph");

  group.bench_function("declare", |bencher| {
    bencher.iter_with_large_drop(declared);
  });
  group.bench_function("compile", |bencher| {
    bencher.iter_batched(
      declared,
      |graph| graph.compile(black_box(&GraphCompileOptions::default())),
      BatchSize::SmallInput,
    );
  });
  group.bench_function("describe", |bencher| {
    bencher.iter(|| black_box(frame.describe()));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_graph
}
criterion_main!(benches);
