use wgpu::util::StagingBelt;

use crate::alloc::{
  FrameEncoder, Span, SpanBuffer, SpanGrowth, SpanGrowthPlan, SpanLane, UploadContext, UploadRing, UploadSlice,
};
use crate::tests::test_device::create_device;

pub(super) fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, buffer: &wgpu::Buffer) -> Vec<u8> {
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("readback"),
    size: buffer.size(),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(buffer, 0, &readback, 0, buffer.size());
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  readback.slice(..).get_mapped_range().unwrap().to_vec()
}

pub(super) fn create_encoder(device: &wgpu::Device) -> FrameEncoder {
  FrameEncoder::new(device, FrameEncoder::create_belt(device))
}

/// Submits a frame's encoder and returns the next frame's.
fn submit(device: &wgpu::Device, queue: &wgpu::Queue, encoder: FrameEncoder) -> FrameEncoder {
  let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

  queue.submit([commands]);

  FrameEncoder::new(device, belt)
}

#[test]
fn grows_a_span_buffer_keeping_what_it_held() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::new(&device, "test", 4, wgpu::BufferUsages::STORAGE, 4);
  let held: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();

  buffer.write(&held, 0, bytemuck::cast_slice(&[1u32, 2, 3, 4]));
  buffer.flush(&mut encoder);
  encoder = submit(&device, &queue, encoder);

  let added: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();

  assert_eq!(buffer.get_generation(), 1);
  assert_eq!(buffer.get_capacity(), 12);

  buffer.write(&added, 0, bytemuck::cast_slice(&[5u32, 6, 7, 8]));
  buffer.write(&held, 3, bytemuck::cast_slice(&[40u32]));
  buffer.flush(&mut encoder);
  submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_buffer())).to_vec();

  assert_eq!(words[..8], [1, 2, 3, 40, 5, 6, 7, 8]);
}

#[test]
fn keeps_what_a_frame_wrote_before_a_span_buffer_grew_in_it() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::new(&device, "test", 4, wgpu::BufferUsages::STORAGE, 4);
  let held: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();

  buffer.write(&held, 0, bytemuck::cast_slice(&[1u32, 2, 3, 4]));
  buffer.flush(&mut encoder);

  let added: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();

  buffer.write(&added, 0, bytemuck::cast_slice(&[5u32, 6, 7, 8]));
  buffer.flush(&mut encoder);
  submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_buffer())).to_vec();

  assert_eq!(buffer.get_generation(), 1);
  assert_eq!(words[..8], [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn copies_a_staging_buffer_into_a_span_after_its_writes() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::new(&device, "test", 4, wgpu::BufferUsages::STORAGE, 4);
  let held: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();
  let staging: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("staging"),
    size: 16,
    usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: true,
  });

  staging
    .slice(..)
    .get_mapped_range_mut()
    .unwrap()
    .copy_from_slice(bytemuck::cast_slice(&[9u32, 10, 11, 12]));
  staging.unmap();
  buffer.write(&held, 0, bytemuck::cast_slice(&[1u32, 2, 3, 4]));
  buffer.copy_lane(&held, 0, 1, &staging, 4, 2);

  let added: Span = buffer.allocate(&device, &mut encoder, 4).unwrap();

  buffer.copy_lane(&added, 0, 0, &staging, 0, 4);
  buffer.flush(&mut encoder);
  submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_buffer())).to_vec();

  assert_eq!(words[..8], [1, 10, 11, 4, 9, 10, 11, 12]);
}

#[test]
fn reserves_a_span_buffer_once_for_what_is_coming() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::new(&device, "test", 4, wgpu::BufferUsages::STORAGE, 4);
  let held: Span = buffer.allocate(&device, &mut encoder, 3).unwrap();

  buffer.write(&held, 0, bytemuck::cast_slice(&[1u32, 2, 3]));
  buffer.flush(&mut encoder);
  encoder = submit(&device, &queue, encoder);

  let plan: SpanGrowthPlan = buffer.plan_reserve(&device.limits(), 20).unwrap().unwrap();

  buffer.adopt(&mut encoder, plan.make(&UploadContext::new(&device)));

  assert_eq!(
    buffer.get_capacity(),
    26,
    "a region of the 20 coming, and what a bin rounds up, beside the first"
  );
  assert_eq!(buffer.get_generation(), 1);

  for _ in 0..4 {
    buffer.allocate(&device, &mut encoder, 5).unwrap();
  }

  assert_eq!(buffer.get_generation(), 1, "nothing grew it again");

  assert!(
    buffer.plan_reserve(&device.limits(), 1).unwrap().is_none(),
    "room enough is left alone"
  );

  submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_buffer())).to_vec();

  assert_eq!(words[..3], [1, 2, 3]);
}

#[test]
fn keeps_what_a_span_buffer_took_while_its_growth_was_made() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let uploads: UploadContext = UploadContext::new(&device);
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::new(&device, "test", 4, wgpu::BufferUsages::STORAGE, 4);
  let [growth, late]: [SpanGrowth; 2] = [20, 5].map(|count| {
    buffer
      .plan_reserve(&device.limits(), count)
      .unwrap()
      .unwrap()
      .make(&uploads)
  });
  let flushed: Span = buffer.allocate(&device, &mut encoder, 2).unwrap();
  let queued: Span = buffer.allocate(&device, &mut encoder, 2).unwrap();

  buffer.write(&flushed, 0, bytemuck::cast_slice(&[1u32, 2]));
  buffer.flush(&mut encoder);
  buffer.write(&queued, 0, bytemuck::cast_slice(&[3u32, 4]));
  buffer.adopt(&mut encoder, growth);
  buffer.adopt(&mut encoder, late);

  assert_eq!(
    buffer.get_capacity(),
    26,
    "a growth to less than the buffer has is dropped"
  );
  assert_eq!(buffer.get_generation(), 1);

  buffer.flush(&mut encoder);
  submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_buffer())).to_vec();

  assert_eq!(words[..4], [1, 2, 3, 4]);
}

#[test]
fn keeps_a_span_buffers_lanes_parallel_through_growth_and_clears() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut encoder: FrameEncoder = create_encoder(&device);
  let mut buffer: SpanBuffer = SpanBuffer::with_lanes(
    &device,
    &[SpanLane::new("words", 4), SpanLane::new("pairs", 8)],
    wgpu::BufferUsages::STORAGE,
    2,
  );
  let first: Span = buffer.allocate(&device, &mut encoder, 2).unwrap();

  buffer.write_lane(&first, 0, 0, bytemuck::cast_slice(&[1u32, 2]));
  buffer.write_lane(&first, 1, 0, bytemuck::cast_slice(&[10u32, 11, 20, 21]));

  let second: Span = buffer.allocate(&device, &mut encoder, 2).unwrap();

  buffer.write_lane(&second, 1, 1, bytemuck::cast_slice(&[40u32, 41]));
  buffer.flush(&mut encoder);
  encoder = submit(&device, &queue, encoder);

  let words: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_lane(0))).to_vec();
  let pairs: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_lane(1))).to_vec();
  let (one, two): (usize, usize) = (first.get_offset() as usize, second.get_offset() as usize);

  assert!(buffer.get_generation() > 0, "both lanes grew together");
  assert_eq!(words[one..one + 2], [1, 2]);
  assert_eq!(pairs[one * 2..one * 2 + 4], [10, 11, 20, 21]);
  assert_eq!(pairs[(two + 1) * 2..(two + 2) * 2], [40, 41]);

  buffer.clear(&first);
  buffer.free(first);
  buffer.flush(&mut encoder);
  submit(&device, &queue, encoder);

  let pairs: Vec<u32> = bytemuck::cast_slice(&read_back(&device, &queue, buffer.get_lane(1))).to_vec();

  assert_eq!(pairs[one * 2..one * 2 + 4], [0; 4], "a cleared span reads as nothing");
}

#[test]
fn uploads_a_frame_of_values_at_aligned_offsets() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut ring: UploadRing = UploadRing::new(
    &device,
    "test",
    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_SRC,
    256,
  );
  let first: UploadSlice = ring.push(&[1.0f32, 2.0, 3.0, 4.0]);
  let second: UploadSlice = ring.push(&7u32);
  let alignment: u32 = ring.get_alignment();

  assert_eq!(first, UploadSlice { offset: 0, size: 16 });
  assert_eq!(
    second,
    UploadSlice {
      offset: alignment,
      size: 4
    }
  );

  ring.flush(&device, &queue);

  let bytes: Vec<u8> = read_back(&device, &queue, ring.get_buffer());

  assert_eq!(
    bytemuck::pod_read_unaligned::<[f32; 4]>(&bytes[..16]),
    [1.0, 2.0, 3.0, 4.0]
  );
  assert_eq!(
    bytemuck::pod_read_unaligned::<u32>(&bytes[alignment as usize..alignment as usize + 4]),
    7
  );
  assert_eq!(ring.get_pushed(), 0, "a flush starts the next frame's pushing");
}

#[test]
fn grows_an_upload_ring_that_a_frame_outgrows() {
  let Some((device, queue)) = create_device() else {
    return;
  };
  let mut ring: UploadRing = UploadRing::new(&device, "test", wgpu::BufferUsages::UNIFORM, 256);

  for value in 0..8u32 {
    ring.push(&value);
  }

  ring.flush(&device, &queue);

  assert_eq!(ring.get_generation(), 1);
  assert!(ring.get_buffer().size() >= u64::from(ring.get_alignment()) * 7 + 4);
}

#[test]
fn drops_what_a_frame_that_never_executed_pushed() {
  let Some((device, _queue)) = create_device() else {
    return;
  };
  let mut ring: UploadRing = UploadRing::new(&device, "test", wgpu::BufferUsages::UNIFORM, 256);

  ring.push(&[1.0f32; 4]);
  ring.discard();

  assert_eq!(ring.get_pushed(), 0);
  assert_eq!(ring.push(&7u32), UploadSlice { offset: 0, size: 4 });
}
