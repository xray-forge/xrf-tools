use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::graph::timing::stamp_place::StampPlace;
use crate::graph::timing::stamp_resolve::StampResolve;
use crate::graph::timing::stamped_pass::StampedPass;

/// One frame's timestamps on their way back: where they are written and read, how far they came, and what they time.
pub(crate) struct TimerSlot {
  pub resolve: StampResolve,
  state: Arc<AtomicU8>,
  pub passes: Vec<StampedPass>,
  /// The tag the frame was timed under.
  pub tag: u64,
}

impl TimerSlot {
  /// No frame's.
  pub(super) const IDLE: u8 = 0;
  /// Recorded in a frame not submitted yet.
  pub(super) const RECORDED: u8 = 1;
  /// Submitted, the GPU still to finish the frame: only where passes stamp their own ends.
  pub(super) const DRAWING: u8 = 2;
  /// Written, and still to be resolved: only where passes stamp their own ends.
  pub(super) const DRAWN: u8 = 3;
  /// Resolved, its buffer's map asked for.
  pub(super) const MAPPING: u8 = 4;
  /// There for the CPU to read.
  pub(super) const MAPPED: u8 = 5;

  /// A slot of its own query set and buffers, for a frame of up to `capacity` stamps.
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

  /// Moves the stamps on after a submit, as far as they can go without waiting: those between passes were resolved with
  /// their frame, and those at passes' ends are resolved in a submit of their own once the GPU is done with it, since
  /// Metal resolves a pass's stamps in the submit writing them before it writes them.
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

  /// Asks for the resolved stamps.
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
