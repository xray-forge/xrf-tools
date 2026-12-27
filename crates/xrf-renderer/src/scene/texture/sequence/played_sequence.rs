use xrf_error::XrfResult;
use xrf_renderer_core::UploadContext;

use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;
use crate::scene::texture::sequence::texture_sequence_timing::TextureSequenceTiming;
use crate::scene::texture::staged_texture::StagedTexture;

/// Sequence on the GPU: its frames as an array, and the texture its slot samples, into which the current frame is
/// copied when it changes.
///
/// The slot's view never changes, so no bind group is rebuilt.
pub(crate) struct PlayedSequence {
  frames: wgpu::Texture,
  shown: wgpu::Texture,
  count: u32,
  timing: TextureSequenceTiming,
  /// Frame currently in `shown`.
  current: u32,
}

impl PlayedSequence {
  /// Stages a sequence's frames and its first shown one (`DecodedTexture::stage_layers`), and returns it with the view
  /// for its slot and the copies a frame must record first.
  ///
  /// # Errors
  ///
  /// Returns an error when the device refuses either texture, is out of memory or is lost.
  pub(crate) fn stage(
    uploads: &UploadContext,
    sequence: &DecodedSequence,
  ) -> XrfResult<(Self, wgpu::TextureView, [StagedTexture; 2])> {
    let frames: StagedTexture = sequence.frames.stage_layers(
      uploads,
      "texture sequence frames",
      sequence.get_count(),
      wgpu::TextureUsages::COPY_SRC,
    )?;
    let shown: StagedTexture =
      sequence
        .frames
        .stage_layers(uploads, "level texture", 1, wgpu::TextureUsages::empty())?;
    let view: wgpu::TextureView = shown.get_texture().create_view(&wgpu::TextureViewDescriptor {
      dimension: Some(wgpu::TextureViewDimension::D2),
      ..Default::default()
    });

    Ok((
      Self {
        frames: frames.get_texture().clone(),
        shown: shown.get_texture().clone(),
        count: sequence.get_count(),
        timing: sequence.timing,
        current: 0,
      },
      view,
      [frames, shown],
    ))
  }

  /// Copies every level of the frame at `elapsed_ms` into the shown texture, if it is not already there.
  pub(crate) fn play(&mut self, encoder: &mut wgpu::CommandEncoder, elapsed_ms: u64) {
    let frame: u32 = self.timing.get_frame(elapsed_ms, self.count);

    if frame == self.current {
      return;
    }

    self.current = frame;

    let size: wgpu::Extent3d = self.shown.size();

    for level in 0..self.shown.mip_level_count() {
      encoder.copy_texture_to_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &self.frames,
          mip_level: level,
          origin: wgpu::Origin3d { x: 0, y: 0, z: frame },
          aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyTextureInfo {
          texture: &self.shown,
          mip_level: level,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        wgpu::Extent3d {
          depth_or_array_layers: 1,
          ..size
            .mip_level_size(level, wgpu::TextureDimension::D2)
            .physical_size(self.shown.format())
        },
      );
    }
  }

  /// Returns the frame currently shown.
  #[cfg(test)]
  pub(crate) fn get_current(&self) -> u32 {
    self.current
  }
}
