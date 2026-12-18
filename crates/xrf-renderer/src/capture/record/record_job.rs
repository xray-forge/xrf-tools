use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use xrf_error::XrfError;

use crate::capture::record::record_event::RecordEvent;
use crate::capture::record::record_frame::RecordFrame;
use crate::capture::record::record_shot::RecordShot;
use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;

/// A ring buffer's state: free, copied into this frame, awaiting readback (with its present time once known), or held
/// by the recorder.
#[derive(Clone, Copy, Debug, PartialEq)]
enum RecordSlot {
  Free,
  Drawn { index: u64 },
  Asked { index: u64, presented: Option<Instant> },
  Sent,
}

/// A viewport recording: up to 60 presented frames a second at a fixed size, copied into a ring of buffers the
/// recorder reads on its own thread.
///
/// A due frame finding no free buffer is dropped and counted, so the render thread never waits on a recording.
pub(crate) struct RecordJob {
  rows: CopiedRows,
  readbacks: Vec<Arc<GpuReadback>>,
  slots: [RecordSlot; Self::RING],
  /// When the first frame was due, which indices count from, and the last index taken or dropped.
  started: Option<Instant>,
  last: Option<u64>,
  dropped: u64,
  events: Sender<RecordEvent>,
  is_ended: bool,
}

impl RecordJob {
  /// Buffers in the readback ring.
  pub(crate) const RING: usize = 4;

  /// A recording at `size` pixels, reporting to `events`.
  pub(crate) fn new(size: (u32, u32), events: Sender<RecordEvent>) -> Self {
    Self {
      rows: CopiedRows::new(size),
      readbacks: Vec::new(),
      slots: [RecordSlot::Free; Self::RING],
      started: None,
      last: None,
      dropped: 0,
      events,
      is_ended: false,
    }
  }

  /// The shot to draw at `now` if a frame is due and a buffer free; a due frame without one is dropped and counted.
  /// The buffers are leased from `pool` on the first call and go back to it with the job.
  pub(crate) fn take_shot(&mut self, pool: &ReadbackPool, now: Instant) -> Option<RecordShot> {
    if self.is_ended {
      return None;
    }

    // Rounded to the nearest sixtieth, so a slightly early or late frame keeps its slot.
    let started: Instant = *self.started.get_or_insert(now);
    let index: u64 = (now.duration_since(started).as_secs_f64() / RecordFrame::INTERVAL.as_secs_f64()).round() as u64;

    if self.last.is_some_and(|last| index <= last) {
      return None;
    }

    self.last = Some(index);

    if self.readbacks.is_empty() {
      self.readbacks = (0..Self::RING)
        .map(|_| Arc::new(self.rows.lease_readback(pool)))
        .collect();
    }

    let Some(slot) = (0..Self::RING).find(|slot| self.is_free(*slot)) else {
      self.dropped += 1;

      return None;
    };

    self.slots[slot] = RecordSlot::Drawn { index };

    Some(RecordShot::new(slot, Arc::clone(&self.readbacks[slot]), self.rows))
  }

  /// After submission, requests `shot`'s copy back, or frees its buffer where nothing was copied.
  pub(crate) fn advance(&mut self, shot: RecordShot) {
    let readback: &GpuReadback = &self.readbacks[shot.slot];

    self.slots[shot.slot] = match self.slots[shot.slot] {
      RecordSlot::Drawn { index } if readback.is_recorded() => {
        readback.request();

        RecordSlot::Asked { index, presented: None }
      }
      _ => {
        readback.abandon();

        RecordSlot::Free
      }
    };
  }

  /// Frees `shot`'s buffer when its frame was never submitted.
  pub(crate) fn abandon(&mut self, shot: &RecordShot) {
    self.readbacks[shot.slot].abandon();
    self.slots[shot.slot] = RecordSlot::Free;
  }

  /// Sets `at` as the present time of every awaited frame that has none yet.
  pub(crate) fn present(&mut self, at: Instant) {
    for slot in &mut self.slots {
      if let RecordSlot::Asked { presented, .. } = slot {
        presented.get_or_insert(at);
      }
    }
  }

  /// Reclaims the buffers the recorder read or dropped, and sends it every frame back and presented in the order they
  /// were drawn, which is not the buffers' once one is taken again: a frame back before an earlier one waits for it.
  pub(crate) fn poll(&mut self) {
    for slot in 0..self.slots.len() {
      if self.slots[slot] == RecordSlot::Sent && self.readbacks[slot].is_free() {
        self.slots[slot] = RecordSlot::Free;
      }
    }

    loop {
      let next: Option<(u64, usize, Option<Instant>)> = self
        .slots
        .iter()
        .enumerate()
        .filter_map(|(slot, state)| match state {
          RecordSlot::Asked { index, presented } => Some((*index, slot, *presented)),
          _ => None,
        })
        .min_by_key(|(index, ..)| *index);
      let Some((index, slot, Some(presented))) = next else {
        return;
      };

      if !self.readbacks[slot].is_back() {
        return;
      }

      self.slots[slot] = RecordSlot::Sent;

      let frame: RecordFrame = RecordFrame::new(
        Arc::clone(&self.readbacks[slot]),
        self.rows,
        index,
        presented,
        self.dropped,
      );

      if self.events.send(RecordEvent::Frame(frame)).is_err() {
        self.is_ended = true;
      }
    }
  }

  /// Frames dropped so far, every buffer on its way or held.
  #[cfg(test)]
  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped
  }

  /// Stops it, telling the recorder why; nothing more is kept.
  pub(crate) fn stop(&mut self, error: XrfError) {
    if !self.is_ended {
      self.is_ended = true;
      let _ = self.events.send(RecordEvent::Stopped { error });
    }
  }

  /// Whether it stopped or its recorder went.
  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended
  }

  fn is_free(&self, slot: usize) -> bool {
    self.slots[slot] == RecordSlot::Free && self.readbacks[slot].is_free()
  }
}
