use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;

/// Texture a loader thread read for a slot: a single one, or the frames of a sequence.
pub(crate) enum LoadedTexture {
  Still(DecodedTexture),
  Sequence(DecodedSequence),
}

impl LoadedTexture {
  /// Returns the texture, or a sequence's stacked frames, for its sides, layout and levels.
  pub(crate) fn get_decoded(&self) -> &DecodedTexture {
    match self {
      Self::Still(texture) => texture,
      Self::Sequence(sequence) => &sequence.frames,
    }
  }
}
