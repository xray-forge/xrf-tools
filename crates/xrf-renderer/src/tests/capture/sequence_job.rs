use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_frame::SequenceFrame;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::context::gpu_context::GpuContext;
use crate::contract::capture::render_sequence_capture::RenderSequenceCapture;
use crate::contract::viewport::render_viewport_event::RenderViewportEvent;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::host::render_event_sink::RenderEventSink;
use crate::tests::support::test_context::create_test_context;
use crate::viewport::render_viewport::RenderViewport;

const SEQUENCE: RenderSequenceCapture = RenderSequenceCapture {
  at: 600.0,
  step: 0.25,
  warm_up_frames: 2,
  frames: 3,
  temporal_samples: None,
};

fn start(sequence: RenderSequenceCapture) -> (SequenceJob, Receiver<SequenceEvent>) {
  let (events, receiver) = channel();

  (
    SequenceJob::new(sequence, events).expect("the sequence is valid"),
    receiver,
  )
}

#[test]
fn refuses_a_sequence_that_reads_nothing_back_or_steps_by_no_time() {
  for sequence in [
    RenderSequenceCapture { frames: 0, ..SEQUENCE },
    RenderSequenceCapture {
      frames: SequenceJob::MOST_FRAMES + 1,
      ..SEQUENCE
    },
    RenderSequenceCapture { step: 0.0, ..SEQUENCE },
    RenderSequenceCapture { at: -1.0, ..SEQUENCE },
    RenderSequenceCapture {
      temporal_samples: Some(0),
      ..SEQUENCE
    },
  ] {
    assert!(SequenceJob::new(sequence, channel().0).is_err(), "{sequence:?}");
  }
}

#[test]
fn refuses_a_sequence_drawn_past_the_latest_time() {
  for sequence in [
    RenderSequenceCapture { at: 1e20, ..SEQUENCE },
    RenderSequenceCapture { step: 1e17, ..SEQUENCE },
    RenderSequenceCapture {
      at: f64::MAX,
      step: f32::MAX,
      ..SEQUENCE
    },
  ] {
    assert!(SequenceJob::new(sequence, channel().0).is_err(), "{sequence:?}");
  }

  assert!(
    SequenceJob::new(
      RenderSequenceCapture {
        at: SequenceJob::LATEST_SECONDS - 10.0,
        step: 1.0,
        ..SEQUENCE
      },
      channel().0
    )
    .is_ok()
  );
}

// Its warm-up restarts the view and reads nothing back; each frame after is a step on, whatever it took to draw.
#[test]
fn draws_its_lead_in_then_its_frames_a_step_apart() {
  let (mut job, _events) = start(SEQUENCE);

  assert!(job.is_starting());
  assert_eq!(job.get_time(), Some(Duration::from_secs(600)));
  assert_eq!(job.get_kept_frame(), None);

  job.advance(None);

  assert!(!job.is_starting());
  assert_eq!(job.get_time(), Some(Duration::from_secs_f64(600.25)));

  job.advance(None);

  assert_eq!(
    job.get_kept_frame(),
    Some(SequenceFrame {
      index: 0,
      sample: None,
      time: 600.5
    })
  );
  assert_eq!(job.get_reference(), None);
}

#[test]
fn keeps_its_time_to_the_millisecond_hours_into_a_level() {
  let (job, _events) = start(RenderSequenceCapture {
    at: 40_000.001,
    warm_up_frames: 0,
    ..SEQUENCE
  });
  let Some(SequenceFrame { time, .. }) = job.get_kept_frame() else {
    panic!("its first frame is read back");
  };

  assert!((time - 40_000.001).abs() < 1e-6, "{time}");
}

// A frame read back but never copied out ends it: the frames after would no longer follow one another.
#[test]
fn stops_when_a_frame_read_back_was_not_copied() {
  let (mut job, events) = start(RenderSequenceCapture {
    warm_up_frames: 0,
    ..SEQUENCE
  });

  job.advance(None);

  assert!(job.is_ended());
  assert!(matches!(events.try_recv(), Ok(SequenceEvent::Stopped { .. })));
}

// A reference draws each frame at every sample, its time held over them; its warm-up at its first sample alone.
#[test]
fn a_reference_holds_its_time_over_a_frames_samples() {
  let (mut job, _events) = start(RenderSequenceCapture {
    warm_up_frames: 1,
    temporal_samples: Some(4),
    ..SEQUENCE
  });

  assert_eq!(job.get_reference(), Some((0, 4)));

  job.advance(None);

  assert_eq!(job.get_reference(), Some((0, 4)));
  assert_eq!(
    job.get_kept_frame(),
    Some(SequenceFrame {
      index: 0,
      sample: Some(0),
      time: 600.25
    })
  );
  assert!(job.is_drawing());
}

struct Silent;

impl RenderEventSink for Silent {
  fn send(&self, _: RenderViewportEvent) -> bool {
    true
  }
}

// Ends the frame `viewport`'s sequence draws this turn, its copies submitted and left on their way back.
fn draw_frame(viewport: &mut RenderViewport, context: &GpuContext, target: &wgpu::Texture) {
  let sequence: &mut SequenceJob = viewport.get_sequence_mut().expect("the sequence draws on");
  let frame: SequenceFrame = sequence.get_kept_frame().expect("every frame is read back");
  let size: (u32, u32) = (target.width(), target.height());
  let shot: SequenceShot =
    SequenceShot::new(&context.device, target.format(), size, 0, size, frame).expect("a capture reads the format");
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  shot.get_picture().encode(&mut encoder, target);
  shot.encode_gbuffer_flags(&mut encoder, target);
  context.queue.submit([encoder.finish()]);
  sequence.advance(Some(shot));
}

// What a viewport is asked to capture meanwhile waits too, rather than be refused or show no level.
#[test]
fn its_viewport_draws_no_picture_while_it_waits_for_frames_back() {
  let Some(context) = create_test_context("to read a sequence back") else {
    return;
  };
  let target: wgpu::Texture = context.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("sequence frame"),
    size: wgpu::Extent3d {
      width: 4,
      height: 4,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: wgpu::TextureFormat::Rgba8Unorm,
    usage: wgpu::TextureUsages::COPY_SRC,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });
  let (job, _events) = start(RenderSequenceCapture {
    warm_up_frames: 0,
    frames: SequenceJob::MOST_IN_FLIGHT as u32 + 1,
    ..SEQUENCE
  });
  let mut viewport: RenderViewport = RenderViewport::new(RenderViewportId(1), 1, Box::new(Silent), Instant::now());

  assert!(viewport.is_drawing_own_picture());

  viewport.start_sequence(job);

  for _ in 0..SequenceJob::MOST_IN_FLIGHT {
    assert!(viewport.is_drawing_own_picture());
    draw_frame(&mut viewport, &context, &target);
  }

  assert!(
    !viewport.is_drawing_own_picture(),
    "its frames on their way back are full"
  );

  context
    .device
    .poll(wgpu::PollType::wait_indefinitely())
    .expect("the GPU to finish");
  viewport.get_sequence_mut().expect("a frame is left to draw").poll();

  assert!(viewport.is_drawing_own_picture());
}
