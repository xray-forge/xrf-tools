use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::graph::timing::stamp_place::StampPlace;
use crate::graph::timing::stamp_resolve::StampResolve;
use crate::graph::timing::stamped_pass::StampedPass;

/// One frame's timestamps in flight: their queries and buffers, their state, and the passes they time.
pub(crate) struct TimerSlot {
  pub resolve: StampResolve,
  state: Arc<AtomicU8>,
  pub passes: Vec<StampedPass>,
  /// Tag of the timed frame.
  pub tag: u64,
}

impl TimerSlot {
  /// Free for a frame.
  pub(super) const IDLE: u8 = 0;
  /// Recorded in a frame not yet submitted.
  pub(super) const RECORDED: u8 = 1;
  /// Submitted and waiting for the GPU to finish the frame, only when passes stamp their own ends.
  pub(super) const DRAWING: u8 = 2;
  /// Written but not yet resolved, only when passes stamp their own ends.
  pub(super) const DRAWN: u8 = 3;
  /// Resolved, with the buffer's mapping requested.
  pub(super) const MAPPING: u8 = 4;
  /// Ready for the CPU to read.
  pub(super) const MAPPED: u8 = 5;

  /// Creates a slot with its own query set and buffers for up to `capacity` stamps.
  pub(super) fn new(device: &wgpu::Device, capacity: u32) -> Self {
    let size: u64 = u64::from(capacity) * u64::from(wgpu::QUERY_SIZE);

    Self {
      resolve: StampResolve {
        queries: device.create_query_set(&wgpu::QuerySetDescriptor {
          label: Some("graph timer"),
          ty: wgpu::QueryType::Timestamp,
          count: capacity,
        }),
        resolved: device.create_buffer(&wgpu::BufferDescriptor {
          label: Some("graph timer resolve"),
          size,
          usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
          mapped_at_creation: false,
        }),
        read: device.create_buffer(&wgpu::BufferDescriptor {
          label: Some("graph timer readback"),
          size,
          usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
          mapped_at_creation: false,
        }),
        count: 0,
      },
      state: Arc::new(AtomicU8::new(Self::IDLE)),
      passes: Vec::new(),
      tag: 0,
    }
  }

  pub(super) fn is_at(&self, state: u8) -> bool {
    self.state.load(Ordering::Acquire) == state
  }

  pub(super) fn set_state(&self, state: u8) {
    self.state.store(state, Ordering::Release);
  }

  /// Advances the stamps after a submit as far as possible without waiting.
  ///
  /// Stamps between passes were resolved with their frame. Stamps at passes' ends are resolved in a later submit, once
  /// the GPU has finished the frame, because Metal resolves stamps before it writes them within one submit.
  pub(super) fn advance(&self, device: &wgpu::Device, queue: &wgpu::Queue, place: StampPlace) {
    if self.is_at(Self::RECORDED) {
      match place {
        StampPlace::BetweenPasses => self.map(),
        StampPlace::PassEnds => {
          let state: Arc<AtomicU8> = Arc::clone(&self.state);

          self.set_state(Self::DRAWING);
          queue.on_submitted_work_done(move || state.store(Self::DRAWN, Ordering::Release));
        }
      }
    } else if self.is_at(Self::DRAWN) {
      let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("graph timer resolve"),
      });

      self.resolve.record(&mut encoder);
      queue.submit([encoder.finish()]);
      self.map();
    }
  }

  /// Requests the mapping of the resolved stamps.
  fn map(&self) {
    let state: Arc<AtomicU8> = Arc::clone(&self.state);

    self.set_state(Self::MAPPING);
    self
      .resolve
      .read
      .slice(..)
      .map_async(wgpu::MapMode::Read, move |result| {
        state.store(
          if result.is_ok() { Self::MAPPED } else { Self::IDLE },
          Ordering::Release,
        );
      });
  }
}
