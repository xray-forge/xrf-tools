use std::time::Instant;

use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::frame::timing::span::gpu_clock_calibration::GpuClockCalibration;

/// How long the GPU spends on each frame from its first command to its last, whether or not its passes are timed: a
/// stamp at the start of the frame's own encoder and one in a buffer submitted after every other, read back without
/// waiting a few frames late. Where the GPU's clock can be placed on the CPU's, the last stamp also tells how long
/// after its camera read the frame was done. A device without timestamps inside encoders measures nothing.
pub(crate) struct FrameSpanTimer {
  queries: Option<wgpu::QuerySet>,
  /// Each slot's two stamps resolved at its own aligned offset.
  resolve: wgpu::Buffer,
  slots: Vec<GpuReadback>,
  /// The slot the frame being recorded stamps into, where one was free.
  slot: Option<usize>,
  /// The tag of the frame each slot holds.
  tags: Vec<u64>,
  /// When the frame each slot holds read its cameras.
  started: Vec<Instant>,
  /// Milliseconds a timestamp tick lasts.
  period: f32,
  /// Where the GPU's clock last stood against the CPU's, none where the backend cannot tell; read again once older
  /// than `GpuClockCalibration::KEPT`.
  calibration: Option<GpuClockCalibration>,
  /// When the calibration was last asked for, whether or not one came.
  calibrated: Option<Instant>,
}

impl FrameSpanTimer {
  /// Frames on their way back at once.
  const SLOTS: usize = 3;
  /// Bytes between two slots' resolved stamps: a query resolve's offset alignment.
  const STRIDE: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let queries: Option<wgpu::QuerySet> = device
      .features()
      .contains(wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
      .then(|| {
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
      period: queue.get_timestamp_period() / 1_000_000.0,
      calibration: None,
      calibrated: None,
    }
  }

  /// Stamps the start of a frame tagged `tag`, which read its cameras at `started`, into the first free slot, at the
  /// start of the frame's own encoder, which is submitted first; nothing while every slot is on its way back.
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
  }

  /// The commands stamping the end of the frame and copying its two stamps out, to submit after all of the frame's
  /// others; none where its start was not stamped.
  pub(crate) fn end(&mut self, device: &wgpu::Device) -> Option<wgpu::CommandBuffer> {
    let (queries, slot) = (self.queries.as_ref()?, self.slot.take()?);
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

  /// Asks for the stamps of the frame just submitted; call after each submit.
  pub(crate) fn request(&self) {
    for slot in &self.slots {
      slot.request();
    }
  }

  /// Each frame read back since the last call, oldest first, its render latency placed by `queue`'s clock calibration,
  /// read again once older than `GpuClockCalibration::KEPT`.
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

    for ((slot, tag), started) in self.slots.iter().zip(&self.tags).zip(&self.started) {
      let Some(Ok((start, end))) = slot.take(|bytes| {
        let (stamps, _) = bytes.as_chunks::<8>();

        (u64::from_le_bytes(stamps[0]), u64::from_le_bytes(stamps[1]))
      }) else {
        continue;
      };

      spans.push(FrameSpan {
        tag: *tag,
        // A tick count running backwards is a driver's, not a negative span.
        gpu: end.saturating_sub(start) as f32 * period,
        render_latency: self
          .calibration
          .and_then(|calibration| calibration.get_instant(end))
          .map(|done| done.saturating_duration_since(*started).as_secs_f32() * 1000.0),
      });
    }

    spans.sort_by_key(|span| span.tag);

    spans
  }
}
