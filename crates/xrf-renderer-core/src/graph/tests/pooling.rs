use crate::graph::tests::fixtures::{clear, color_texture, draw, load, present};
use crate::graph::{
  FrameGraph, GraphBufferAccess, GraphBufferDescriptor, GraphCompileOptions, GraphTexture, GraphTextureAccess,
  GraphTextureDescriptor, TransientPool, TransientTextureKey,
};
use crate::tests::test_device::create_device;

/// Three transients of one key live over passes 0-1, 1-2 and 2-3, so the first and the third never overlap.
fn chain(graph: &mut FrameGraph<'_>) -> [GraphTexture; 3] {
  let first = graph.create_texture(color_texture("first"));
  let second = graph.create_texture(color_texture("second"));
  let third = graph.create_texture(color_texture("third"));
  let target = graph.import_texture(color_texture("target"));

  draw(graph, "first", first, &[]);
  draw(graph, "second", second, &[first]);
  draw(graph, "third", third, &[second]);
  draw(graph, "target", target, &[third]);

  [first, second, third]
}

#[test]
fn shares_a_slot_between_transients_that_never_overlap() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let textures: [GraphTexture; 3] = chain(&mut graph);
  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

  assert_eq!(
    textures.map(|texture| compiled.get_texture_slot(texture).unwrap().ordinal),
    [0, 1, 0]
  );
  assert_eq!(compiled.describe().pooled_count, 2);
}

// Otherwise two draws of one render pass would read and write a shared slot as storage at once.
#[test]
fn frees_a_slot_only_once_the_render_pass_of_its_last_use_ends() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let scene = graph.create_texture(color_texture("scene"));
  let [lights, marks] = ["lights", "marks"].map(|label| graph.create_buffer(GraphBufferDescriptor::new(label, 16)));

  graph
    .add_compute_pass("bin")
    .buffer(lights, GraphBufferAccess::StorageWrite)
    .record(|_| {});
  graph
    .add_raster_pass("lit")
    .color(clear(scene))
    .buffer(lights, GraphBufferAccess::StorageRead)
    .record(|_| {});
  graph
    .add_raster_pass("marked")
    .color(load(scene))
    .buffer(marks, GraphBufferAccess::StorageWrite)
    .record(|_| {});
  graph
    .add_raster_pass("outlined")
    .color(load(scene))
    .buffer(marks, GraphBufferAccess::StorageRead)
    .record(|_| {});
  present(&mut graph, scene);

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let report = compiled.describe();

  assert_eq!(report.passes[1].render_pass, report.passes[2].render_pass);
  assert_eq!(
    compiled.get_buffer_slot(lights).unwrap().key,
    compiled.get_buffer_slot(marks).unwrap().key
  );
  assert_ne!(
    compiled.get_buffer_slot(lights).unwrap().ordinal,
    compiled.get_buffer_slot(marks).unwrap().ordinal
  );
}

#[test]
fn keeps_transients_of_different_keys_apart() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let first = graph.create_texture(color_texture("first"));
  let small = graph.create_texture(GraphTextureDescriptor::new_2d(
    "small",
    32,
    32,
    wgpu::TextureFormat::Rgba8Unorm,
  ));

  draw(&mut graph, "first", first, &[]);
  draw(&mut graph, "small", small, &[first]);
  present(&mut graph, small);

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

  assert_ne!(
    compiled.get_texture_slot(first).unwrap().key,
    compiled.get_texture_slot(small).unwrap().key
  );
  assert_eq!(compiled.get_texture_slot(small).unwrap().ordinal, 0);
}

#[test]
fn gathers_a_transients_usage_from_its_accesses() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let scene = graph.create_texture(color_texture("scene"));

  draw(&mut graph, "scene", scene, &[]);
  present(&mut graph, scene);

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

  assert_eq!(
    compiled.get_texture_slot(scene).unwrap().key.usage,
    wgpu::TextureUsages::RENDER_ATTACHMENT
      | wgpu::TextureUsages::TEXTURE_BINDING
      | wgpu::TextureUsages::COPY_SRC
      | wgpu::TextureUsages::COPY_DST,
    "sampled and copied into by none this frame, but fit to be"
  );
}

// Otherwise a frame with a reader and one without would each ask the pool for its own texture.
#[test]
fn keys_a_colour_attachment_alike_whether_or_not_it_is_sampled() {
  let color: GraphTextureDescriptor = color_texture("drawn");
  let depth: GraphTextureDescriptor =
    GraphTextureDescriptor::new_2d("depth", 64, 64, wgpu::TextureFormat::Depth32Float);
  let key = |descriptor: &GraphTextureDescriptor, is_sampled: bool| {
    let mut usage: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;

    usage.set(wgpu::TextureUsages::TEXTURE_BINDING, is_sampled);

    TransientTextureKey::new(descriptor, usage)
  };

  assert_eq!(key(&color, false), key(&color, true));
  assert_ne!(
    key(&depth, false),
    key(&depth, true),
    "a depth none samples stays compressible"
  );
}

// Otherwise the first frame that copies the scene makes a texture while others of its kind are idle.
#[test]
fn shares_a_slot_between_a_drawn_texture_and_a_copied_one() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let drawn: GraphTexture = graph.create_texture(color_texture("drawn"));
  let scene: GraphTexture = graph.create_texture(color_texture("scene"));
  let copied: GraphTexture = graph.create_texture(color_texture("copied"));

  draw(&mut graph, "drawn", drawn, &[]);
  draw(&mut graph, "scene", scene, &[drawn]);
  graph
    .add_encoder_pass("copy")
    .texture(scene, GraphTextureAccess::CopySource)
    .texture(copied, GraphTextureAccess::CopyDestination)
    .record(|_| {});
  present(&mut graph, copied);

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let [drawn, copied] = [drawn, copied].map(|texture| compiled.get_texture_slot(texture).unwrap());

  assert_eq!((drawn.key, drawn.ordinal), (copied.key, copied.ordinal));
}

// A storage texture that is also a copy destination is stored uncompressed, which slows every pass using it.
#[test]
fn leaves_a_storage_texture_the_usage_gathered() {
  let gathered: wgpu::TextureUsages = wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING;

  assert_eq!(
    TransientTextureKey::new(&color_texture("written"), gathered).usage,
    gathered
  );
}

#[test]
fn keeps_idle_textures_within_their_bytes() {
  const PATIENCE: u64 = 2;
  let Some((device, _)) = create_device() else {
    return;
  };
  let key = |size: u32| {
    TransientTextureKey::new(
      &GraphTextureDescriptor::new_2d("idle", size, size, wgpu::TextureFormat::Rgba8Unorm),
      wgpu::TextureUsages::TEXTURE_BINDING,
    )
  };
  let bytes = |size: u64| size * size * 4;
  let mut pool: TransientPool = TransientPool::new()
    .with_max_idle_frames(PATIENCE)
    .with_max_idle_bytes(bytes(64) + bytes(32));

  // Each is unused from the next frame on.
  for size in [16, 64, 32] {
    pool.begin_frame();
    pool.reserve_textures(&device, key(size), 1);
  }

  let first: wgpu::Texture = pool.get_texture(&key(64), 0).texture.clone();

  for _ in 0..PATIENCE {
    pool.begin_frame();
  }

  assert_eq!(pool.get_texture_count(), 3, "all three fit until the last is idle too");

  for _ in 0..100 {
    pool.begin_frame();
  }

  assert_eq!(pool.get_texture_count(), 2, "the longest unused no longer fits");

  pool.reserve_textures(&device, key(64), 1);

  assert!(pool.get_texture(&key(64), 0).texture == first, "found again, not made");
}

// Between two levels no view is drawn, and the next one needs the same textures and buffers.
#[test]
fn ages_nothing_while_its_idle_entries_are_held() {
  const PATIENCE: u64 = 2;
  let Some((device, _)) = create_device() else {
    return;
  };
  let key: TransientTextureKey = TransientTextureKey::new(
    &GraphTextureDescriptor::new_2d("idle", 16, 16, wgpu::TextureFormat::Rgba8Unorm),
    wgpu::TextureUsages::TEXTURE_BINDING,
  );
  let mut pool: TransientPool = TransientPool::new()
    .with_max_idle_frames(PATIENCE)
    .with_max_idle_bytes(0);

  pool.begin_frame();
  pool.reserve_textures(&device, key, 1);
  pool.hold_idle(true);

  for _ in 0..100 {
    pool.begin_frame();
  }

  assert_eq!(pool.get_texture_count(), 1);

  pool.hold_idle(false);

  for _ in 0..=PATIENCE {
    pool.begin_frame();
  }

  assert_eq!(pool.get_texture_count(), 0, "aged again from where it was");

  pool.reserve_textures(&device, key, 1);
  pool.hold_idle(true);
  pool.trim_idle(0);

  assert_eq!(pool.get_texture_count(), 0, "a GPU short of memory gets them back");
}

// Textures that go idle together are still freed one at a time.
#[test]
fn trims_idle_textures_only_as_far_as_asked() {
  const PATIENCE: u64 = 2;
  let Some((device, _)) = create_device() else {
    return;
  };
  let key = |size: u32| {
    TransientTextureKey::new(
      &GraphTextureDescriptor::new_2d("idle", size, size, wgpu::TextureFormat::Rgba8Unorm),
      wgpu::TextureUsages::TEXTURE_BINDING,
    )
  };
  let mut pool: TransientPool = TransientPool::new()
    .with_max_idle_frames(PATIENCE)
    .with_max_idle_bytes(2 * 32 * 32 * 4);

  pool.begin_frame();
  pool.reserve_textures(&device, key(32), 3);

  for _ in 0..=PATIENCE {
    pool.begin_frame();
    pool.reserve_textures(&device, key(16), 1);
  }

  assert_eq!(
    pool.get_texture_count(),
    3,
    "one of the three idle ones freed, and the drawn one kept"
  );

  pool.trim_idle(0);
  assert_eq!(pool.get_texture_count(), 1, "only what is still drawn");
}

#[test]
fn gives_every_transient_its_own_slot_with_pooling_off() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let textures: [GraphTexture; 3] = chain(&mut graph);
  let compiled = graph
    .compile(&GraphCompileOptions {
      is_pooling: false,
      ..GraphCompileOptions::default()
    })
    .unwrap();

  assert_eq!(
    textures.map(|texture| compiled.get_texture_slot(texture).unwrap().ordinal),
    [0, 1, 2]
  );
}
