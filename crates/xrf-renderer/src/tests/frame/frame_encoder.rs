use wgpu::util::StagingBelt;

use crate::frame::frame_encoder::FrameEncoder;
use crate::tests::support::test_context::create_test_context;

/// A GPU lost partway through a frame drops the frame's writes, whether the belt has a chunk or needs one, and the frame
/// still ends, so the render thread lives to start the GPU again.
#[test]
fn drops_the_writes_of_a_frame_whose_gpu_is_lost() {
  let Some(context) = create_test_context("to lose") else {
    return;
  };
  let target: wgpu::Buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("target"),
    size: 2 * FrameEncoder::CHUNK,
    usage: wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut encoder: FrameEncoder = FrameEncoder::new(&context.device, FrameEncoder::create_belt(&context.device));

  encoder.write_buffer(&target, 0, &[1; 16]);
  context.device.destroy();
  encoder.write_buffer(&target, 16, &[2; 16]);
  encoder.write_buffer(&target, 0, &vec![3; 2 * FrameEncoder::CHUNK as usize]);

  let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

  context.queue.submit([commands]);

  // The next frame may begin before the loss is seen.
  let mut encoder: FrameEncoder = FrameEncoder::new(&context.device, belt);

  encoder.write_buffer(&target, 0, &[4; 16]);
  context.queue.submit([encoder.finish().0]);
  // The loss is told once the work submitted before it is done.
  let _ = context.device.poll(wgpu::PollType::wait_indefinitely());

  assert!(context.is_lost());
}
