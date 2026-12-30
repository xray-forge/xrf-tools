use crate::scene::texture::decoded_texture::DecodedTexture;

/// Mip chain of a texture's file, and the first of its mips on the GPU.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TextureMipChain {
  /// Size of the file's largest mip.
  pub width: u32,
  pub height: u32,
  /// Largest mip on the GPU, counted from the file's largest.
  pub first_mip: u32,
  /// Greatest `first_mip` the file allows: a block compressed one stays whole blocks, and the smallest mip is kept.
  pub max_first_mip: u32,
}

impl TextureMipChain {
  /// Returns the chain of a `texture` with every mip of its file.
  pub(crate) fn of(texture: &DecodedTexture) -> Self {
    let (block_width, block_height) = texture.format.block_dimensions();
    let is_whole_blocks = |side: u32, block: u32| side > 0 && side.is_multiple_of(block);
    let max_first_mip: u32 = (1..texture.levels.len() as u32)
      .take_while(|mip| {
        is_whole_blocks(texture.width >> mip, block_width) && is_whole_blocks(texture.height >> mip, block_height)
      })
      .count() as u32;

    Self {
      width: texture.width,
      height: texture.height,
      first_mip: 0,
      max_first_mip,
    }
  }

  /// Returns the chain starting at its largest mip within `max_size` texels a side.
  pub(crate) fn with_limit(self, max_size: u32) -> Self {
    Self {
      first_mip: self.find_mip(max_size),
      ..self
    }
  }

  /// Returns the largest mip within `max_size` texels a side, as far as the chain allows.
  pub(crate) fn find_mip(&self, max_size: u32) -> u32 {
    (0..self.max_first_mip)
      .find(|mip| self.get_size(*mip) <= max_size)
      .unwrap_or(self.max_first_mip)
  }

  /// Returns the longer side of a mip.
  pub(crate) fn get_size(&self, mip: u32) -> u32 {
    self.width.max(self.height) >> mip
  }
}
