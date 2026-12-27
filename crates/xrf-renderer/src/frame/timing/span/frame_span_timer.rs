use std::time::Instant;

use crate::context::gpu_requirements::can_stamp_between_passes;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::frame::timing::span::gpu_clock_calibration::GpuClockCalibration;

/// Measures the GPU time of each frame from its first command to its last, whether or not its passes are timed.
///
/// One timestamp is written at the start of the frame's own encoder and one in a buffer submitted last; both are read
/// back a few frames later without waiting. Without timestamp support inside encoders it measures nothing.
pub(crate) struct FrameSpanTimer {
  queries: Option<wgpu::QuerySet>,
  /// Resolved timestamps, two per slot at the slot's aligned offset.
  resolve: wgpu::Buffer,
  slots: Vec<GpuReadback>,
  /// Slot of the current frame, if one was free.
  slot: Option<usize>,
  /// Tag of the frame in each slot.
  tags: Vec<u64>,
  /// Time the frame in each slot read its cameras.
  started: Vec<Instant>,
  /// Time the frame in each slot is held until before it is shown, if it is.
  shown_at: Vec<Option<Instant>>,
  /// Milliseconds per timestamp tick.
  period: f32,
  /// Latest calibration of the GPU clock to the CPU's, renewed after `GpuClockCalibration::KEPT`; `None` where the
  /// backend has none.
  calibration: Option<GpuClockCalibration>,
  /// Time of the last calibration attempt, successful or not.
  calibrated: Option<Instant>,
}

impl FrameSpanTimer {
  /// Maximum number of frames being read back.
  const SLOTS: usize = 3;
  /// Bytes between two slots' resolved timestamps, the required alignment of a query resolve.
  const STRIDE: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let queries: Option<wgpu::QuerySet> = can_stamp_between_passes(device.features()).then(|| {
      device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("frame span"),
        ty: wgpu::QueryType::Timestamp,
        count: Self::SLOTS as u32 * 2,
      })
    });
    let now: Instant = Instant::now();

    Self {
      queries,
      resolve: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("frame span resolve"),
        size: Self::STRIDE * Self::SLOTS as u64,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      slots: (0..Self::SLOTS)
        .map(|_| GpuReadback::new(device, "frame span readback", 16))
        .collect(),
      slot: None,
      tags: vec![0; Self::SLOTS],
      started: vec![now; Self::SLOTS],
      shown_at: vec![None; Self::SLOTS],
      period: queue.get_timestamp_period() / 1_000_000.0,
      calibration: None,
      calibrated: None,
    }
  }

  /// Writes the start timestamp of the frame `tag`, which read its cameras at `started`, into a free slot.
  ///
  /// It must be the first command of the frame's own encoder, which is submitted first. Nothing is written while all
  /// slots are pending.
  pub(crate) fn begin(&mut self, encoder: &mut wgpu::CommandEncoder, tag: u64, started: Instant) {
    self.slot = None;

    let Some(queries) = &self.queries else {
      return;
    };
    let Some(slot) = self.slots.iter().position(GpuReadback::is_free) else {
      return;
    };

    encoder.write_timestamp(queries, slot as u32 * 2);
    self.slot = Some(slot);
    self.tags[slot] = tag;
    self.started[slot] = started;
    self.shown_at[slot] = None;
  }

  /// Returns the commands that write the end timestamp and copy both out, or `None` when the start was not written.
  ///
  /// They must be submitted after all other commands of the frame.
  pub(crate) fn end(&mut self, device: &wgpu::Device) -> Option<wgpu::CommandBuffer> {
    let (queries, slot) = (self.queries.as_ref()?, self.slot?);
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("frame span"),
    });
    let first: u32 = slot as u32 * 2;
    let offset: u64 = Self::STRIDE * slot as u64;

    encoder.write_timestamp(queries, first + 1);
    encoder.resolve_query_set(queries, first..first + 2, &self.resolve, offset);
    encoder.copy_buffer_to_buffer(&self.resolve, offset, self.slots[slot].get_buffer(), 0, 16);
    self.slots[slot].mark_recorded();

    Some(encoder.finish())
  }

  /// Records that the frame just submitted is held until `at` before it is shown, which counts in its latency.
  pub(crate) fn note_hold(&mut self, at: Instant) {
    if let Some(slot) = self.slot {
      self.shown_at[slot] = Some(at);
    }
  }

  /// Requests the timestamps of the frame just submitted; call it after each submit.
  pub(crate) fn request(&self) {
    for slot in &self.slots {
      slot.request();
    }
  }

  /// Returns the frames read back since the last call, oldest first, renewing the clock calibration when it has
  /// expired.
  pub(crate) fn take(&mut self, queue: &wgpu::Queue) -> Vec<FrameSpan> {
    let period: f32 = self.period;
    let mut spans: Vec<FrameSpan> = Vec::new();

    if self.queries.is_some()
      && self
        .calibrated
        .is_none_or(|calibrated| calibrated.elapsed() >= GpuClockCalibration::KEPT)
    {
      self.calibration = GpuClockCalibration::read(queue).filter(|calibration| calibration.is_ticking_at(period));
      self.calibrated = Some(Instant::now());
    }

    for (index, slot) in self.slots.iter().enumerate() {
      let Some(Ok((start, end))) = slot.take(|bytes| {
        let (stamps, _) = bytes.as_chunks::<8>();

        (u64::from_le_bytes(stamps[0]), u64::from_le_bytes(stamps[1]))
      }) else {
        continue;
      };

      spans.push(FrameSpan {
        tag: self.tags[index],
        // Some drivers return ticks that run backwards; those count as zero.
        gpu: end.saturating_sub(start) as f32 * period,
        render_latency: self
          .calibration
          .and_then(|calibration| calibration.get_instant(end))
          .map(|done| self.shown_at[index].map_or(done, |shown_at| shown_at.max(done)))
          .map(|ready| ready.saturating_duration_since(self.started[index]).as_secs_f32() * 1000.0),
      });
    }

    spans.sort_by_key(|span| span.tag);

    spans
  }
}
