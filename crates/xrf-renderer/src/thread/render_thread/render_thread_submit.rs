use std::time::{Duration, Instant};

use wgpu::util::StagingBelt;
use xrf_error::XrfError;
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_core::{ExecutedGraph, ExecutedGroup};

use super::RenderThread;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::context::gpu_context::GpuContext;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::copies::frame_copies::FrameCopies;
use crate::thread::copies::record_copy::RecordCopy;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::gpu::submitted_frame::SubmittedFrame;
use crate::thread::views::readied_view::ReadiedView;
use crate::thread::views::scene_recorder::SceneRecorder;
use crate::viewport::render_viewport::RenderViewport;
use crate::window::window_frame::WindowFrame;

impl RenderThread {
  /// Failure-log keys for an undrawable frame and its unsubmitted uploads: failed in `abandon_frame`, recovered in
  /// `draw_frame`.
  pub(super) const UNDRAWN_FRAME: &'static str = "The frame cannot be drawn";
  pub(super) const UNSUBMITTED_UPLOADS: &'static str = "The frame's uploads cannot be submitted";

  /// Gives up a frame its graph could not draw.
  ///
  /// The encoder's uploads and acceleration structure builds, which the scenes count as done, are still submitted.
  /// Graph uniforms and readback copies are dropped, picks wait for the next frame, captures and sequences are refused
  /// (a sequence's frames would no longer be consecutive), and a recording frame is dropped.
  pub(super) fn abandon_frame(
    &mut self,
    running: &mut RunningGpu,
    encoder: FrameEncoder,
    frames: Vec<ReadiedView>,
    recorders: &[SceneRecorder],
    FrameCopies { captures, records, .. }: FrameCopies,
    error: &XrfError,
  ) {
    self.frame_failures.fail(Self::UNDRAWN_FRAME, error);

    let RunningGpu {
      gpu,
      runtime,
      belt: kept,
      ..
    } = running;

    runtime.uploads.discard();

    let scope: wgpu::ErrorScopeGuard = gpu.context.device.push_error_scope(wgpu::ErrorFilter::Validation);
    let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

    gpu.context.queue.submit([commands]);
    *kept = Some(belt);

    if let Some(error) = pollster::block_on(scope.pop()) {
      self.frame_failures.fail(Self::UNSUBMITTED_UPLOADS, &error);
    }

    let message: String = error.to_string();

    for frame in frames {
      let Some(viewport) = self.viewports.get_mut(&frame.id.get_viewport()) else {
        continue;
      };

      if let Some(level) = viewport.get_view_mut(frame.id) {
        level.abandon_frame();
      }

      if let Some(drawn) = frame.pick {
        viewport.return_pick(drawn.pick);
      }

      viewport.stop_sequence(&message);
    }

    for recorder in recorders {
      if let Some(scene) = self.scenes.get_mut(&recorder.scene) {
        scene.abandon_shadows();
      }
    }

    for copy in captures {
      let _ = copy.reply.send(Err(XrfError::invalid(message.clone())));
    }

    for RecordCopy { viewport, shot } in records {
      if let Some(record) = self
        .viewports
        .get_mut(&viewport)
        .and_then(RenderViewport::get_record_mut)
      {
        record.abandon(&shot);
      }
    }
  }

  /// Presents the images an abandoned frame's `windows` took, each cleared to its page's colour, rather than dropping
  /// them: Vulkan takes an image back only through a present, so one dropped unpresented stays the application's, its
  /// acquire semaphore still signalled, and after a frame or two the swapchain gives the window none at all.
  pub(super) fn present_abandoned(context: &GpuContext, windows: Vec<WindowFrame>) {
    let images: Vec<WindowFrame> = windows.into_iter().filter(|window| window.image.is_some()).collect();

    if images.is_empty() {
      return;
    }

    let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("abandoned frame window clears"),
    });

    // Each pass ends as it drops, the clear its only work.
    for window in &images {
      window.begin_clear(&mut encoder);
    }

    context.queue.submit([encoder.finish()]);

    for image in images.into_iter().filter_map(|window| window.image) {
      context.queue.present(image);
    }
  }

  /// Submits the frame's own encoder, the graph's command buffers and the frame's span, timing the phases from
  /// `recording` on, the windows' acquire waits (`waited`) apart; asks for the timers back. Answers the graph's encode
  /// groups as executed, with the submission.
  pub(super) fn submit_frame(
    &mut self,
    running: &mut RunningGpu,
    executed: ExecutedGraph,
    encoder: FrameEncoder,
    recording: Instant,
    waited: Duration,
    phases: &mut FramePhases,
  ) -> SubmittedFrame {
    let RunningGpu {
      gpu,
      runtime,
      frame_span,
      belt: kept,
      ..
    } = running;
    let device: &wgpu::Device = &gpu.context.device;
    let finishing: Instant = Instant::now();
    let mut commands: Vec<wgpu::CommandBuffer> = {
      xrf_profiler::scope!("finish", "frame");

      let (commands, belt): (wgpu::CommandBuffer, StagingBelt) = encoder.finish();

      *kept = Some(belt);

      vec![commands]
    };
    let encoded: Duration = finishing.elapsed() + executed.encode;

    phases.record += recording.elapsed().saturating_sub(encoded + waited);
    phases.encode += encoded;
    commands.extend(executed.commands);
    commands.extend(frame_span.end(device));

    let submitting: Instant = Instant::now();

    let index: Option<wgpu::SubmissionIndex> = {
      xrf_profiler::scope!("submit");

      gpu.context.queue.submit(commands)
    };

    phases.submit = submitting.elapsed();
    runtime.timer.request(device, &gpu.context.queue);
    frame_span.request();

    SubmittedFrame {
      groups: executed.groups,
      index,
    }
  }

  /// Ends each submitted view frame: keeps its history, requests its stats, pick and captures back, and advances its
  /// sequence and recording.
  pub(super) fn end_view_frames(
    &mut self,
    frames: Vec<ReadiedView>,
    FrameCopies {
      captures,
      mut shots,
      mut sequences,
      records,
      ..
    }: FrameCopies,
  ) {
    for RecordCopy { viewport, shot } in records {
      if let Some(record) = self
        .viewports
        .get_mut(&viewport)
        .and_then(RenderViewport::get_record_mut)
      {
        record.advance(shot);
      }
    }

    for ReadiedView { id: view, frame, pick } in frames {
      let id: RenderViewportId = view.get_viewport();
      let Some(viewport) = self.viewports.get_mut(&id) else {
        continue;
      };

      // A capture's frame moves it on, with the shot copied out of it, if any.
      if view.is_capture() {
        let kept: Option<FrameCapture> = shots
          .iter()
          .position(|copy| copy.viewport == id)
          .map(|index| shots.swap_remove(index).capture);

        if let Some(capture) = viewport.get_capture_mut() {
          capture.advance(kept);
        }

        continue;
      }

      if let Some(sequence) = viewport.get_sequence_mut().filter(|sequence| sequence.is_drawing()) {
        let kept: Option<SequenceShot> = sequences
          .iter()
          .position(|copy| copy.viewport == id)
          .map(|index| sequences.swap_remove(index).shot);

        sequence.advance(kept);
      }

      let Some(level) = viewport.get_shown_view_mut() else {
        continue;
      };

      level.end_frame();

      if let (Some(slot), Some(pick)) = (frame.pick_slot, pick) {
        level.request_pick(slot);
        viewport.await_pick(slot, pick);
      }
    }

    for CaptureCopy {
      viewport: id,
      capture,
      reply,
    } in captures
    {
      capture.request();

      if let Some(viewport) = self.viewports.get_mut(&id) {
        viewport.await_capture(capture, reply);
      }
    }
  }

  /// Presents each window, one composed unseen only counted, and notes the frame in its viewports with its own acquire,
  /// present and interval: `cpu` the frame's time on the render thread, the acquire waits apart, `span` the GPU's
  /// latest read back. A limited rate presents at the frame's due however long its work took, so frames are shown
  /// evenly; how long this one took from its start sets how far ahead of its due the next starts.
  pub(super) fn present_windows(
    &mut self,
    queue: &wgpu::Queue,
    windows: Vec<WindowFrame>,
    phases: FramePhases,
    cpu: Duration,
    span: Option<FrameSpan>,
    groups: &[ExecutedGroup],
  ) {
    self.pacer.note_ready();
    self.pacer.wait_for_present();

    for window in windows {
      // A window composed unseen is counted as drawn, as it shows; nothing of it is presented.
      if !window.has_target() {
        continue;
      }

      let presenting: Instant = Instant::now();

      if let Some(image) = window.image {
        xrf_profiler::scope!("present");

        queue.present(image);
      }

      let presented: Instant = Instant::now();
      let window_phases: FramePhases = FramePhases {
        acquire: window.acquire + window.acquire_ahead,
        present: presented.duration_since(presenting),
        ..phases
      };
      // Between present calls, as PresentMon and the overlays built on it measure a frame, so how long a call blocks
      // does not read as uneven pacing.
      let interval: Duration = self
        .last_present
        .insert(window.key, presenting)
        .map_or(Duration::ZERO, |last| presenting.duration_since(last));

      for drawn in &window.drawn {
        if let Some(viewport) = self.viewports.get_mut(&drawn.id) {
          viewport.count_frame(interval, cpu, span, &window_phases, groups);

          if let Some(record) = viewport.get_record_mut() {
            record.present(presented);
          }
        }
      }
    }

    // A recorded viewport whose window gave no image was still drawn; its frame is done now.
    let done: Instant = Instant::now();

    for record in self.viewports.values_mut().filter_map(RenderViewport::get_record_mut) {
      record.present(done);
    }
  }
}
