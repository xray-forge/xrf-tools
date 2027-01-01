use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;
use crate::scene::texture::texture_mip_chain::TextureMipChain;

/// Texture a loader thread read for a slot: a single one, or the frames of a sequence.
pub(crate) enum LoadedTexture {
  Still {
    texture: DecodedTexture,
    chain: TextureMipChain,
  },
  Sequence(DecodedSequence),
}

impl LoadedTexture {
  /// Returns the texture, or a sequence's stacked frames, for its sides, layout and levels.
  pub(crate) fn get_decoded(&self) -> &DecodedTexture {
    match self {
      Self::Still { texture, .. } => texture,
      Self::Sequence(sequence) => &sequence.frames,
    }
  }

  /// Returns the mip chain of a single texture's file, or `None` for a sequence, whose frames may differ.
  pub(crate) fn get_chain(&self) -> Option<TextureMipChain> {
    match self {
      Self::Still { chain, .. } => Some(*chain),
      Self::Sequence(_) => None,
    }
  }
}
