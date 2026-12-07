use xrf_error::XrfResult;
use xrf_renderer_core::{FrameGraph, GraphBuffer, GraphBufferAccess};

use crate::feature::weather::water::reflection::water_visibility_hold::WaterVisibilityHold;
use crate::frame::readback::gpu_readback::GpuReadback;

/// Whether any of a view's water shows, by the GPU's own depth rather than the frustum: every pixel of the reflection
/// drawn in front of the scene marks a word (`water_seen` in `static/water_reflection`), copied out and read back
/// without waiting, a frame or more late, and held a while after it last showed water (`WaterVisibilityHold`). A view
/// whose frames end without asking for their copy counts its water seen (`take_readback`).
pub(crate) struct WaterVisibility {
  /// The word the reflection's pixels mark: nought, or one once any drew since it was last copied out.
  pub seen: wgpu::Buffer,
  readback: GpuReadback,
  hold: WaterVisibilityHold,
}

impl WaterVisibility {
  /// Bytes the marked word takes.
  const SEEN_BYTES: u64 = size_of::<u32>() as u64;

  /// A word marked by no pixel yet, the water counting as seen as at a first frame.
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      seen: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("water seen"),
        size: Self::SEEN_BYTES,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }),
      readback: GpuReadback::new(device, "water seen readback", Self::SEEN_BYTES),
      hold: WaterVisibilityHold::default(),
    }
  }

  /// Takes the word a recent frame copied out, where it is back: marked, or not read at all, counts as seen; nothing
  /// back leaves the hold as it stands. A copy an earlier frame recorded and never asked for means the view's frames
  /// are not read back (a capture's), so its water counts as seen whatever it showed before.
  pub(crate) fn take_readback(&mut self) {
    if self.readback.is_recorded() {
      self.hold.see();

      return;
    }

    let read: Option<XrfResult<Option<u32>>> = self
      .readback
      .take(|bytes| bytes.first_chunk::<4>().map(|word| u32::from_le_bytes(*word)));

    match read {
      Some(Ok(Some(0))) => self.hold.see_nothing(),
      Some(_) => self.hold.see(),
      None => {}
    }
  }

  /// Counts the water seen from this frame, as at a first frame: where nothing read back can tell yet whether it shows.
  pub(crate) fn see(&mut self) {
    self.hold.see();
  }

  /// Whether any of the water showed lately enough to count as seen this frame.
  pub(crate) fn is_visible(&self) -> bool {
    self.hold.is_visible()
  }

  /// Copies the word (`seen`, as the frame imported it) out for reading back after every pass marking it, and clears it
  /// for the frames after, unless an earlier copy is still on its way: then it keeps every frame's mark until the next.
  pub(crate) fn add_readback<'a>(&'a self, graph: &mut FrameGraph<'a>, seen: GraphBuffer) {
    graph
      .add_encoder_pass("water seen readback")
      .buffer(seen, GraphBufferAccess::CopySource)
      .buffer(seen, GraphBufferAccess::CopyDestination)
      .keep()
      .record(move |context| {
        if !self.readback.is_free() {
          return;
        }

        let seen: &wgpu::Buffer = context.get_buffer(seen);
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        encoder.copy_buffer_to_buffer(seen, 0, self.readback.get_buffer(), 0, Self::SEEN_BYTES);
        encoder.clear_buffer(seen, 0, None);
        self.readback.mark_recorded();
      });
  }

  /// Asks for the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops the copy recorded with a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }
}
