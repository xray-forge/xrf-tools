use xrf_renderer_core::{FrameGraph, GraphBuffer, GraphBufferAccess};

use crate::feature::weather::water::reflection::water_visibility_hold::WaterVisibilityHold;
use crate::frame::readback::value_readback::ValueReadback;

/// Whether any of a view's water is visible by the GPU's depth, not only inside the frustum.
///
/// Every reflection pixel in front of the scene sets a word (`water_seen` in `static/water_reflection`). It is read
/// back a frame or more late without waiting, and `WaterVisibilityHold` keeps the water visible for a while after its
/// last sighting.
pub(crate) struct WaterVisibility {
  /// Word set by the reflection's pixels: one if any was drawn since the last copy, else zero.
  pub seen: wgpu::Buffer,
  readback: ValueReadback<u32>,
  hold: WaterVisibilityHold,
}

impl WaterVisibility {
  /// Creates the word unset, with the water counted as visible until reads say otherwise.
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      seen: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("water seen"),
        size: size_of::<u32>() as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }),
      readback: ValueReadback::new(device, "water seen readback"),
      hold: WaterVisibilityHold::default(),
    }
  }

  /// Takes the word copied by a recent frame, if it has arrived. A failed read counts as visible, and no read leaves
  /// the hold unchanged.
  pub(crate) fn take_readback(&mut self) {
    match self.readback.take() {
      Some(Ok(0)) => self.hold.see_nothing(),
      Some(_) => self.hold.see(),
      None => {}
    }
  }

  /// Counts the water as visible from this frame on, for when no read can tell yet.
  pub(crate) fn see(&mut self) {
    self.hold.see();
  }

  /// Returns whether the water was visible recently enough to count as visible this frame.
  pub(crate) fn is_visible(&self) -> bool {
    self.hold.is_visible()
  }

  /// Adds a copy of the word (`seen`) for reading back, after every pass that sets it, and clears it.
  ///
  /// While an earlier copy is still in flight the word is left as it is and collects the marks of every frame until the
  /// next copy.
  pub(crate) fn add_readback<'a>(&'a self, graph: &mut FrameGraph<'a>, seen: GraphBuffer) {
    graph
      .add_encoder_pass("water seen readback")
      .buffer(seen, GraphBufferAccess::CopySource)
      .buffer(seen, GraphBufferAccess::CopyDestination)
      .keep()
      .record(move |context| {
        let seen: &wgpu::Buffer = context.get_buffer(seen);
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        if self.readback.record(encoder, seen, 0) {
          encoder.clear_buffer(seen, 0, None);
        }
      });
  }

  /// Requests the copy recorded with the frame just submitted.
  pub(crate) fn request(&self) {
    self.readback.request();
  }

  /// Drops the copy recorded with a frame that was not submitted.
  pub(crate) fn abandon(&self) {
    self.readback.abandon();
  }
}
