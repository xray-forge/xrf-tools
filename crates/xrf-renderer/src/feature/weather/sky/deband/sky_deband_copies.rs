use crate::feature::weather::sky::deband::sky_deband_copy::SkyDebandCopy;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// Smoothed copies of one kind of the sky's textures, one a keyframe.
///
/// When the weather passes a keyframe its later picture becomes the earlier one, and that copy moves along instead of
/// being smoothed again. The other's texture takes the new picture, as making one costs a frame about a millisecond.
pub(crate) struct SkyDebandCopies {
  dimension: wgpu::TextureViewDimension,
  copies: [Option<SkyDebandCopy>; 2],
  /// Keyframes whose picture is loaded and drawn; the copy of another only waits for its next picture.
  is_drawn: [bool; 2],
}

impl SkyDebandCopies {
  /// Returns the copies of textures read as `dimension`, none made yet.
  pub(crate) fn new(dimension: wgpu::TextureViewDimension) -> Self {
    Self {
      dimension,
      copies: [None, None],
      is_drawn: [false; 2],
    }
  }

  /// Prepares the copies of this frame's `uploads`, one a keyframe; none for a picture that is not loaded or not drawn.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, uploads: [Option<WeatherTextureUpload>; 2]) {
    if self.is_crossed(uploads) {
      self.copies.swap(0, 1);
    }

    self.is_drawn = uploads.map(|upload| upload.is_some());

    for (copy, upload) in self.copies.iter_mut().zip(uploads) {
      let Some(upload) = upload else {
        continue;
      };

      copy.take_if(|copy| copy.size != upload.size);
      copy
        .get_or_insert_with(|| SkyDebandCopy::new(device, upload.size, self.dimension))
        .hold(upload);
    }
  }

  /// Returns the copies drawn this frame, one a keyframe.
  pub(crate) fn list_drawn(&self) -> [Option<&SkyDebandCopy>; 2] {
    [0, 1].map(|keyframe| self.copies[keyframe].as_ref().filter(|_| self.is_drawn[keyframe]))
  }

  /// Empties the copies smoothed in a frame that was not submitted (`SkyDebandCopy::abandon_frame`).
  pub(crate) fn abandon_frame(&mut self) {
    for copy in self.copies.iter_mut().flatten() {
      copy.abandon_frame();
    }
  }

  /// Returns whether a keyframe's picture is held by the other keyframe's copy and not by its own.
  fn is_crossed(&self, uploads: [Option<WeatherTextureUpload>; 2]) -> bool {
    let is_held = |keyframe: usize, upload: WeatherTextureUpload| {
      self.copies[keyframe].as_ref().is_some_and(|copy| copy.is_of(upload))
    };

    uploads.into_iter().enumerate().any(|(keyframe, upload)| {
      upload.is_some_and(|upload| is_held(1 - keyframe, upload) && !is_held(keyframe, upload))
    })
  }
}
