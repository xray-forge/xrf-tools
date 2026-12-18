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

/// A sequence's frame on its way back: the finished frame as a screenshot draws it, and the G-buffer's material target
/// beside it, whose alpha holds the flags.
pub(crate) struct SequenceShot {
  frame: SequenceFrame,
  picture: FrameCapture,
  material: GpuReadback,
  /// How the material target's copy lies in its buffer, four bytes a texel as the frame is.
  material_rows: CopiedRows,
}

impl SequenceShot {
  /// A frame `size` pixels across, drawn in `format`, the viewport's frame `drawn`, and its material target
  /// `material_size` texels across, waiting for their copies; `frame` says which of the sequence's frames it is.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame of a format a capture cannot read.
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

  /// The finished frame's copy, which the present draws into.
  pub(crate) fn get_picture(&self) -> &FrameCapture {
    &self.picture
  }

  /// The copy of the frame's material target beside the picture, whose alpha holds the flags.
  pub(crate) fn get_flags_copy(&self) -> ReadbackCopy<'_> {
    ReadbackCopy {
      rows: self.material_rows,
      readback: &self.material,
    }
  }

  /// Whether both copies were recorded with the frame, which a frame that drew nothing of it did not.
  pub(crate) fn is_recorded(&self) -> bool {
    self.picture.is_recorded() && self.material.is_recorded()
  }

  /// Asks for both copies back, after the frame copying them is submitted.
  pub(crate) fn request(&self) {
    self.picture.request();
    self.material.request();
  }

  /// The frame once both copies are back, as its sequence tells it; nothing while either is on its way.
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
