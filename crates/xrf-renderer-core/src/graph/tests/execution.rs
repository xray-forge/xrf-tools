use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_testing::TestSkip;

use crate::graph::tests::fixtures::{COLOR, color_texture, load};
use crate::graph::timing::{GraphTimer, StampPlace};
use crate::graph::{
  FrameGraph, GraphBindings, GraphBufferAccess, GraphBufferDescriptor, GraphColorAttachment, GraphCompileOptions,
  GraphOwner, GraphRuntime, GraphTextureAccess, GraphTextureDescriptor,
};
use crate::tests::test_device::{create_device, create_own_device};

const SIZE: u32 = 64;
const BYTES: u64 = (SIZE * SIZE * 4) as u64;

fn declare<'a>(graph: &mut FrameGraph<'a>, drawn: &'a AtomicUsize) -> crate::graph::GraphBuffer {
  let scene = graph.create_texture(color_texture("scene"));
  let output = graph.import_buffer(GraphBufferDescriptor::new("output", BYTES));

  graph
    .add_raster_pass("clear")
    .color(GraphColorAttachment::new(scene, wgpu::LoadOp::Clear(wgpu::Color::RED)))
    .record(move |_| {
      drawn.fetch_add(1, Ordering::Relaxed);
    });
  graph.add_raster_pass("over").color(load(scene)).record(move |_| {
    drawn.fetch_add(1, Ordering::Relaxed);
  });
  graph
    .add_encoder_pass("copy")
    .texture(scene, GraphTextureAccess::CopySource)
    .buffer(output, GraphBufferAccess::CopyDestination)
    .record(move |context| {
      let texture: &wgpu::Texture = context.get_texture(scene).texture;
      let buffer: &wgpu::Buffer = context.get_buffer(output);

      context.get_encoder().copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
          buffer,
          layout: wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(SIZE * 4),
            rows_per_image: Some(SIZE),
          },
        },
        wgpu::Extent3d {
          width: SIZE,
          height: SIZE,
          depth_or_array_layers: 1,
        },
      );
    });

  output
}

#[test]
fn executes_a_graph_and_reads_back_what_it_drew() {
  let Some((device, queue)) = create_own_device() else {
    return;
  };
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("readback"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let drawn: AtomicUsize = AtomicUsize::new(0);

  for _ in 0..2 {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let output = declare(&mut graph, &drawn);
    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

    assert_eq!(compiled.get_render_pass_count(), 1);

    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings.bind_buffer(output, &readback);
    queue.submit(
      compiled
        .execute((&device, &queue), &mut runtime, &bindings)
        .unwrap()
        .commands,
    );
  }

  assert_eq!(drawn.load(Ordering::Relaxed), 4);
  assert_eq!(
    runtime.pool.get_texture_count(),
    1,
    "the second frame reuses the first frame's texture"
  );
  assert_eq!(
    device.get_internal_counters().hal.query_sets.read(),
    0,
    "an untimed frame takes no query set"
  );

  readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let texels: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  assert_eq!(&texels[..4], &[255, 0, 0, 255]);
  assert_eq!(&texels[texels.len() - 4..], &[255, 0, 0, 255]);
}

#[test]
fn refuses_an_unbound_import() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let drawn: AtomicUsize = AtomicUsize::new(0);

  declare(&mut graph, &drawn);

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let error: String = match compiled.execute(
    (&device, &queue),
    &mut GraphRuntime::new(&device, &queue),
    &GraphBindings::new(),
  ) {
    Ok(_) => panic!("expected the unbound import to be refused"),
    Err(error) => error.to_string(),
  };

  assert!(error.contains("'output' is not bound"), "{error}");
}

#[test]
fn refuses_an_import_bound_to_a_mismatched_texture() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let small: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
    label: Some("small"),
    size: wgpu::Extent3d {
      width: 8,
      height: 8,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: COLOR,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });
  let view: wgpu::TextureView = small.create_view(&wgpu::TextureViewDescriptor::default());
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let target = graph.import_texture(color_texture("target"));

  graph
    .add_raster_pass("clear")
    .color(GraphColorAttachment::new(target, wgpu::LoadOp::Clear(wgpu::Color::RED)))
    .record(|_| {});

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings.bind_texture(
    target,
    crate::graph::GraphResolvedTexture {
      texture: &small,
      view: &view,
    },
  );

  assert!(
    compiled
      .execute((&device, &queue), &mut GraphRuntime::new(&device, &queue), &bindings)
      .is_err()
  );
}

/// Without stamps between passes a copy goes untimed, having no ends of its own to stamp.
fn list_timed(device: &wgpu::Device) -> &'static [&'static str] {
  if StampPlace::of(device.features()) == Some(StampPlace::BetweenPasses) {
    &["clear + over", "copy"]
  } else {
    &["clear + over"]
  }
}

#[test]
fn times_each_pass_and_render_pass_on_the_gpu() {
  let Some((device, queue)) = create_own_device() else {
    return;
  };
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("readback"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let drawn: AtomicUsize = AtomicUsize::new(0);

  runtime.timer.set_enabled(true);

  if !runtime.timer.is_timing() {
    TestSkip::report("the device writes no timestamps");

    return;
  }

  for _ in 0..4 {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let output = declare(&mut graph, &drawn);
    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings.bind_buffer(output, &readback);

    let executed = compiled.execute((&device, &queue), &mut runtime, &bindings).unwrap();

    assert_eq!(executed.groups.len(), 1);
    queue.submit(executed.commands);
    runtime.timer.request(&device, &queue);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  }

  let names: Vec<String> = runtime
    .timer
    .take(GraphOwner::Frame)
    .into_iter()
    .map(|time| time.name)
    .collect();

  assert_eq!(names, list_timed(&device));
  assert_eq!(
    device.get_internal_counters().hal.query_sets.read(),
    GraphTimer::SLOTS.cast_signed()
  );
}

#[test]
fn sums_each_owners_passes_apart() {
  let Some((device, queue)) = create_own_device() else {
    return;
  };
  let readbacks: [wgpu::Buffer; 2] = std::array::from_fn(|_| {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("readback"),
      size: BYTES,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    })
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let drawn: AtomicUsize = AtomicUsize::new(0);

  runtime.timer.set_enabled(true);

  if !runtime.timer.is_timing() {
    TestSkip::report("the device writes no timestamps");

    return;
  }

  for _ in 0..4 {
    let mut graph: FrameGraph<'_> = FrameGraph::new();

    graph.begin_owner(GraphOwner::View(0));

    let first = declare(&mut graph, &drawn);

    graph.begin_owner(GraphOwner::View(1));

    let second = declare(&mut graph, &drawn);
    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings
      .bind_buffer(first, &readbacks[0])
      .bind_buffer(second, &readbacks[1]);

    let executed = compiled.execute((&device, &queue), &mut runtime, &bindings).unwrap();

    queue.submit(executed.commands);
    runtime.timer.request(&device, &queue);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  }

  let names = |owner: GraphOwner, runtime: &mut GraphRuntime| -> Vec<String> {
    runtime.timer.take(owner).into_iter().map(|time| time.name).collect()
  };

  assert_eq!(names(GraphOwner::View(0), &mut runtime), list_timed(&device));
  // Taking one owner's times leaves the other's.
  assert_eq!(names(GraphOwner::View(1), &mut runtime), list_timed(&device));
  assert!(names(GraphOwner::View(0), &mut runtime).is_empty());
  assert!(names(GraphOwner::Frame, &mut runtime).is_empty());
}

#[test]
fn records_encode_groups_apart_and_returns_them_in_order() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("readback"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let drawn: AtomicUsize = AtomicUsize::new(0);
  let mut graph: FrameGraph<'_> = FrameGraph::new();

  // The copy is in another group than the draws whose result it reads.
  graph.begin_group("draw");

  let output = declare_grouped(&mut graph, &drawn);
  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings.bind_buffer(output, &readback);

  let executed = compiled.execute((&device, &queue), &mut runtime, &bindings).unwrap();

  assert_eq!(
    executed.groups.iter().map(|group| group.name).collect::<Vec<_>>(),
    ["draw", "copy"]
  );
  assert_eq!(executed.commands.len(), 2);
  queue.submit(executed.commands);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let texels: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  assert_eq!(drawn.load(Ordering::Relaxed), 2);
  assert_eq!(&texels[..4], &[255, 0, 0, 255]);
}

fn declare_grouped<'a>(graph: &mut FrameGraph<'a>, drawn: &'a AtomicUsize) -> crate::graph::GraphBuffer {
  let scene = graph.create_texture(color_texture("scene"));
  let output = graph.import_buffer(GraphBufferDescriptor::new("output", BYTES));

  graph
    .add_raster_pass("clear")
    .color(GraphColorAttachment::new(scene, wgpu::LoadOp::Clear(wgpu::Color::RED)))
    .record(move |_| {
      drawn.fetch_add(1, Ordering::Relaxed);
    });
  graph.add_raster_pass("over").color(load(scene)).record(move |_| {
    drawn.fetch_add(1, Ordering::Relaxed);
  });
  graph.begin_group("copy");
  graph
    .add_encoder_pass("copy")
    .texture(scene, GraphTextureAccess::CopySource)
    .buffer(output, GraphBufferAccess::CopyDestination)
    .record(move |context| {
      let texture: &wgpu::Texture = context.get_texture(scene).texture;
      let buffer: &wgpu::Buffer = context.get_buffer(output);

      context.get_encoder().copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
          buffer,
          layout: wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(SIZE * 4),
            rows_per_image: Some(SIZE),
          },
        },
        wgpu::Extent3d {
          width: SIZE,
          height: SIZE,
          depth_or_array_layers: 1,
        },
      );
    });

  output
}

#[test]
fn drops_a_frame_any_group_of_which_wgpu_refuses() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let make = |label: &str| -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: 16,
      usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    })
  };
  let (source_buffer, destination_buffer): (wgpu::Buffer, wgpu::Buffer) = (make("source"), make("destination"));
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let source = graph.import_buffer(GraphBufferDescriptor::new("source", 16));
  let destination = graph.import_buffer(GraphBufferDescriptor::new("destination", 16));

  graph.begin_group("fine");
  graph.add_encoder_pass("nothing").keep().record(|_| {});
  graph.begin_group("refused");
  graph
    .add_encoder_pass("overrun")
    .buffer(source, GraphBufferAccess::CopySource)
    .buffer(destination, GraphBufferAccess::CopyDestination)
    .record(move |context| {
      let (source, destination) = (context.get_buffer(source), context.get_buffer(destination));

      // Past the end of both buffers, which wgpu refuses.
      context
        .get_encoder()
        .copy_buffer_to_buffer(source, 0, destination, 0, 64);
    });

  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings
    .bind_buffer(source, &source_buffer)
    .bind_buffer(destination, &destination_buffer);

  let error: String = graph
    .compile(&GraphCompileOptions::default())
    .unwrap()
    .execute((&device, &queue), &mut runtime, &bindings)
    .err()
    .expect("the frame is dropped")
    .to_string();

  assert!(error.contains("group 'refused'"), "{error}");
  assert!(!error.contains("group 'fine'"), "{error}");
}

#[test]
fn times_each_encode_group_in_a_range_of_its_own() {
  let Some((device, queue)) = create_own_device() else {
    return;
  };
  let readbacks: [wgpu::Buffer; 2] = std::array::from_fn(|_| {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("readback"),
      size: BYTES,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    })
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let drawn: AtomicUsize = AtomicUsize::new(0);

  runtime.timer.set_enabled(true);

  if !runtime.timer.is_timing() {
    TestSkip::report("the device writes no timestamps");

    return;
  }

  for _ in 0..4 {
    let mut graph: FrameGraph<'_> = FrameGraph::new();

    graph.begin_owner(GraphOwner::View(1));
    graph.begin_group("first");

    let first = declare(&mut graph, &drawn);

    graph.begin_owner(GraphOwner::View(2));
    graph.begin_group("second");

    let second = declare(&mut graph, &drawn);
    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings
      .bind_buffer(first, &readbacks[0])
      .bind_buffer(second, &readbacks[1]);

    let executed = compiled.execute((&device, &queue), &mut runtime, &bindings).unwrap();

    assert_eq!(executed.groups.len(), 2);
    queue.submit(executed.commands);
    runtime.timer.request(&device, &queue);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
  }

  for owner in [GraphOwner::View(1), GraphOwner::View(2)] {
    let names: Vec<String> = runtime.timer.take(owner).into_iter().map(|time| time.name).collect();

    assert_eq!(names, list_timed(&device), "owner {owner:?}");
  }
}

#[test]
fn submits_handed_over_commands_between_the_passes_around_them() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let create = |label: &'static str, usage: wgpu::BufferUsages| -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: 4,
      usage,
      mapped_at_creation: false,
    })
  };
  let copied: wgpu::BufferUsages = wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
  let read: wgpu::BufferUsages = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
  let ones: wgpu::Buffer = create("ones", copied);
  let twos: wgpu::Buffer = create("twos", copied);
  let target: wgpu::Buffer = create("target", copied);
  let snapshot: wgpu::Buffer = create("snapshot", read);
  let last: wgpu::Buffer = create("last", read);

  queue.write_buffer(&ones, 0, &[1; 4]);
  queue.write_buffer(&twos, 0, &[2; 4]);

  // Recorded before the graph, and copies the target between the pass filling it and the pass overwriting it.
  let mut external: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  external.copy_buffer_to_buffer(&target, 0, &snapshot, 0, Some(4));

  let external: wgpu::CommandBuffer = external.finish();
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let first = graph.import_buffer(GraphBufferDescriptor::new("ones", 4));
  let second = graph.import_buffer(GraphBufferDescriptor::new("twos", 4));
  let written = graph.import_buffer(GraphBufferDescriptor::new("target", 4));
  let snapped = graph.import_buffer(GraphBufferDescriptor::new("snapshot", 4));
  let copy = |source, destination| {
    move |context: &mut crate::graph::EncoderContext<'_>| {
      let (source, destination) = (context.get_buffer(source), context.get_buffer(destination));

      context
        .get_encoder()
        .copy_buffer_to_buffer(source, 0, destination, 0, Some(4));
    }
  };

  graph
    .add_encoder_pass("fill")
    .buffer(first, GraphBufferAccess::CopySource)
    .buffer(written, GraphBufferAccess::CopyDestination)
    .record(copy(first, written));
  graph
    .add_encoder_pass("hand over")
    .buffer(written, GraphBufferAccess::CopySource)
    .buffer(snapped, GraphBufferAccess::CopyDestination)
    .record(move |context| context.hand_over(external));
  graph
    .add_encoder_pass("overwrite")
    .buffer(second, GraphBufferAccess::CopySource)
    .buffer(written, GraphBufferAccess::CopyDestination)
    .record(copy(second, written));

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings
    .bind_buffer(first, &ones)
    .bind_buffer(second, &twos)
    .bind_buffer(written, &target)
    .bind_buffer(snapped, &snapshot);

  let executed = compiled.execute((&device, &queue), &mut runtime, &bindings).unwrap();

  assert_eq!(executed.commands.len(), 3);
  queue.submit(executed.commands);

  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

  encoder.copy_buffer_to_buffer(&target, 0, &last, 0, Some(4));
  queue.submit([encoder.finish()]);

  for buffer in [&snapshot, &last] {
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
  }

  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  assert_eq!(snapshot.slice(..).get_mapped_range().unwrap().to_vec(), [1; 4]);
  assert_eq!(last.slice(..).get_mapped_range().unwrap().to_vec(), [2; 4]);
}

#[test]
fn draws_into_a_mip_through_a_view_made_once() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let output: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("output"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);

  for _ in 0..2 {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let chain = graph.create_texture(color_texture("chain").with_mip_level_count(2));
    let imported = graph.import_buffer(GraphBufferDescriptor::new("output", BYTES));

    graph
      .add_raster_pass("clear mip")
      .color(GraphColorAttachment::new(chain, wgpu::LoadOp::Clear(wgpu::Color::RED)).with_mip_level(1))
      .record(|_| {});
    graph
      .add_encoder_pass("keep")
      .texture(chain, GraphTextureAccess::CopySource)
      .buffer(imported, GraphBufferAccess::CopyDestination)
      .record(|_| {});

    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings.bind_buffer(imported, &output);
    queue.submit(
      compiled
        .execute((&device, &queue), &mut runtime, &bindings)
        .unwrap()
        .commands,
    );
  }

  assert_eq!(
    runtime.attachment_views.get_view_count(),
    1,
    "the second frame draws through the first frame's view of the mip"
  );
}

#[test]
fn forgets_what_its_frames_kept_once_none_is_drawn() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let output: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("output"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let chain = graph.create_texture(color_texture("chain").with_mip_level_count(2));
  let imported = graph.import_buffer(GraphBufferDescriptor::new("output", BYTES));

  graph
    .add_raster_pass("clear mip")
    .color(GraphColorAttachment::new(chain, wgpu::LoadOp::Clear(wgpu::Color::RED)).with_mip_level(1))
    .record(|_| {});
  graph
    .add_encoder_pass("keep")
    .texture(chain, GraphTextureAccess::CopySource)
    .buffer(imported, GraphBufferAccess::CopyDestination)
    .record(|_| {});

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings.bind_buffer(imported, &output);
  queue.submit(
    compiled
      .execute((&device, &queue), &mut runtime, &bindings)
      .unwrap()
      .commands,
  );

  assert_eq!(runtime.pool.get_texture_count(), 1);
  assert_eq!(runtime.attachment_views.get_view_count(), 1);

  runtime.forget_frames();

  assert_eq!(runtime.pool.get_texture_count(), 0);
  assert_eq!(runtime.attachment_views.get_view_count(), 0);
  assert_eq!(runtime.bind_groups.get_bind_group_count(), 0);
}

#[test]
fn forgets_what_frames_at_new_sizes_left_unused() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let output: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("output"),
    size: BYTES,
    usage: wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);

  for size in [64, 60, 56, 52, 48, 44] {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let chain =
      graph.create_texture(GraphTextureDescriptor::new_2d("chain", size, size, COLOR).with_mip_level_count(2));
    let imported = graph.import_buffer(GraphBufferDescriptor::new("output", BYTES));

    graph
      .add_raster_pass("clear mip")
      .color(GraphColorAttachment::new(chain, wgpu::LoadOp::Clear(wgpu::Color::RED)).with_mip_level(1))
      .record(|_| {});
    graph
      .add_encoder_pass("keep")
      .texture(chain, GraphTextureAccess::CopySource)
      .buffer(imported, GraphBufferAccess::CopyDestination)
      .record(|_| {});

    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings.bind_buffer(imported, &output);
    queue.submit(
      compiled
        .execute((&device, &queue), &mut runtime, &bindings)
        .unwrap()
        .commands,
    );
    runtime.forget_unused();
  }

  assert_eq!(runtime.pool.get_texture_count(), 1, "the last size's transient alone");
  assert_eq!(
    runtime.attachment_views.get_view_count(),
    1,
    "the view of its mip alone"
  );
}
