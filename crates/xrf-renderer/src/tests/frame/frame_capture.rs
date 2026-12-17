use std::thread;

use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy, RenderRect};

use crate::context::gpu_context::GpuContext;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::tests::support::test_context::create_test_context;

/// Its width, whose rows a copy pads.
const WIDTH: u32 = 3;
const HEIGHT: u32 = 2;

fn create_target(context: &GpuContext, format: wgpu::TextureFormat) -> wgpu::Texture {
  context.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("captured frame"),
    size: wgpu::Extent3d {
      width: WIDTH,
      height: HEIGHT,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format,
    usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::RENDER_ATTACHMENT,
    view_formats: &[],
    texture_binding_view_dimension: None,
  })
}

/// A red frame's capture with its depth's coverage, nothing drawn in it, submitted and asked back.
fn capture_red(context: &GpuContext) -> FrameCapture {
  let picture: wgpu::Texture = create_target(context, wgpu::TextureFormat::Bgra8Unorm);
  let depth: wgpu::Texture = create_target(context, wgpu::TextureFormat::Depth32Float);
  let rect: RenderRect = RenderRect {
    x: 0,
    y: 0,
    width: WIDTH,
    height: HEIGHT,
  };
  let capture: FrameCapture = FrameCapture::new(&context.device, picture.format(), rect, 7)
    .expect("a capture reads the format")
    .with_coverage(&context.device);
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
      view: &picture.create_view(&Default::default()),
      depth_slice: None,
      resolve_target: None,
      ops: wgpu::Operations {
        load: wgpu::LoadOp::Clear(wgpu::Color::RED),
        store: wgpu::StoreOp::Store,
      },
    })],
    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
      view: &depth.create_view(&Default::default()),
      depth_ops: Some(wgpu::Operations {
        load: wgpu::LoadOp::Clear(0.0),
        store: wgpu::StoreOp::Store,
      }),
      stencil_ops: None,
    }),
    ..Default::default()
  });
  capture.encode(&mut encoder, &picture);
  capture.encode_coverage(&mut encoder, &depth);
  context.queue.submit([encoder.finish()]);
  capture.request();

  capture
}

#[test]
fn hands_its_copy_over_unread_for_another_thread_to_convert() {
  let Some(context) = create_test_context("to read a capture back") else {
    return;
  };
  let capture: FrameCapture = capture_red(&context);

  context
    .device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the GPU to finish");

  let copy: RenderCaptureCopy = capture.take().expect("it is back");

  assert!(
    capture.take().is_some(),
    "what was handed over still holds the GPU's copy, nothing having converted and freed it"
  );

  // The renderer lets its own hold go and draws on while the other thread reads.
  drop(capture);

  let read: RenderCapture = thread::spawn(move || copy.read())
    .join()
    .expect("the reader to end")
    .expect("the copy is read");

  assert_eq!((read.width, read.height, read.frame), (WIDTH, HEIGHT, 7));
  assert_eq!(
    read.pixels,
    [255, 0, 0, 0].repeat((WIDTH * HEIGHT) as usize),
    "RGBA without the rows' padding, clear where nothing was drawn"
  );
}

#[test]
fn a_copy_dropped_unread_leaves_the_device_drawing() {
  let Some(context) = create_test_context("to read a capture back") else {
    return;
  };

  for _ in 0..2 {
    let capture: FrameCapture = capture_red(&context);

    context
      .device
      .poll(wgpu::PollType::wait_indefinitely())
      .expect("the GPU to finish");
    drop(capture.take().expect("it is back"));
  }
}
