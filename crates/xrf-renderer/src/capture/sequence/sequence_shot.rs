use xrf_error::XrfResult;
use xrf_renderer_contract::RenderCaptureCopy;

use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_frame::SequenceFrame;
use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;
use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::readback::readback_copy::ReadbackCopy;

/// Sequence frame being read back: the finished frame and its G-buffer material target, whose alpha holds the flags.
pub(crate) struct SequenceShot {
  frame: SequenceFrame,
  picture: FrameCapture,
  material: GpuReadback,
  /// Row layout of the material target's copy, four bytes a texel.
  material_rows: CopiedRows,
}

impl SequenceShot {
  /// Creates a shot for `frame`, with buffers for the picture and the material target.
  ///
  /// The picture is `size` pixels in `format`, showing the viewport's frame number `drawn`; the material target is
  /// `material_size` texels.
  ///
  /// # Errors
  ///
  /// Returns an error when a capture cannot read `format`.
  pub(crate) fn new(
    pool: &ReadbackPool,
    format: wgpu::TextureFormat,
    size: (u32, u32),
    drawn: u64,
    material_size: (u32, u32),
    frame: SequenceFrame,
  ) -> XrfResult<Self> {
    let material_rows: CopiedRows = CopiedRows::new(material_size);

    Ok(Self {
      frame,
      picture: FrameCapture::new_screenshot(pool, format, size, drawn)?,
      material: material_rows.lease_readback(pool),
      material_rows,
    })
  }

  /// Returns the finished frame's copy, which the present pass draws into.
  pub(crate) fn get_picture(&self) -> &FrameCapture {
    &self.picture
  }

  /// Returns the copy of the material target, whose alpha holds the flags.
  pub(crate) fn get_flags_copy(&self) -> ReadbackCopy<'_> {
    ReadbackCopy {
      rows: self.material_rows,
      readback: &self.material,
    }
  }

  /// Returns whether both copies were recorded; a frame that drew nothing records neither.
  pub(crate) fn is_recorded(&self) -> bool {
    self.picture.is_recorded() && self.material.is_recorded()
  }

  /// Requests both copies back; call it after submitting the frame that records them.
  pub(crate) fn request(&self) {
    self.picture.request();
    self.material.request();
  }

  /// Returns the frame as an event once both copies are back, or `None` before that.
  pub(crate) fn take(&self) -> Option<XrfResult<SequenceEvent>> {
    if !self.material.is_back() {
      return None;
    }

    let picture: RenderCaptureCopy = self.picture.take()?;
    let flags: XrfResult<Vec<u8>> = self.material.take(|copied| self.material_rows.read_alpha(copied))?;
    let (width, height): (u32, u32) = self.material_rows.get_size();
    let SequenceFrame { index, sample, time } = self.frame;

    Some(flags.map(|flags| SequenceEvent::Shot {
      index,
      sample,
      time,
      picture,
      flags: SequenceGBufferFlags { width, height, flags },
    }))
  }
}
