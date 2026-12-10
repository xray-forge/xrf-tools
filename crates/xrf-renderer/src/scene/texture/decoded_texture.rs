mod decoded_texture_dds;
mod decoded_texture_heights;
mod decoded_texture_upload;

/// A texture read off its file and laid out for upload: its mip chain as the GPU stores it, a cube's six faces each
/// level, or a volume's slices as the layers of its top level alone.
pub(crate) struct DecodedTexture {
  pub format: wgpu::TextureFormat,
  pub width: u32,
  pub height: u32,
  /// One, a cube's six faces, or a volume's slices.
  pub layers: u32,
  /// Whether its layers are a volume's slices, which a shader blends between itself.
  pub is_volume: bool,
  /// Each mip level's bytes, largest first, every layer's in turn.
  pub levels: Vec<Vec<u8>>,
  /// The file's own layout.
  pub layout: String,
  /// Whether it was expanded to eight bits a channel rather than kept as stored.
  pub is_expanded: bool,
}

impl DecodedTexture {
  /// Faces a cube holds.
  pub(crate) const CUBE_FACES: u32 = 6;

  /// Levels a texture of these sides can hold, down to one texel: a header claiming more is read for these.
  pub(crate) fn get_chain_length(width: u32, height: u32) -> u32 {
    u32::BITS - width.max(height).max(1).leading_zeros()
  }

  /// Whether a device can hold it, its sides and its layers within the largest two dimensional texture the device makes.
  pub(crate) fn is_within(&self, limits: &wgpu::Limits) -> bool {
    self.width <= limits.max_texture_dimension_2d
      && self.height <= limits.max_texture_dimension_2d
      && self.layers <= limits.max_texture_array_layers
  }

  /// Bytes the upload carries, which is what an upload budget spends.
  pub(crate) fn get_size(&self) -> u64 {
    self.levels.iter().map(|level| level.len() as u64).sum()
  }

  /// Without its `count` largest levels, as the engine loads a texture coarser (`img_loaded_lod`): its smallest always
  /// kept, and a block compressed one's top level a whole number of blocks.
  pub(crate) fn without_levels(mut self, count: u32) -> Self {
    let (block_width, block_height) = self.format.block_dimensions();
    let mut dropped: usize = 0;

    while dropped < count as usize
      && dropped + 1 < self.levels.len()
      && (self.width >> (dropped + 1)).is_multiple_of(block_width)
      && (self.height >> (dropped + 1)).is_multiple_of(block_height)
      && self.width >> (dropped + 1) > 0
      && self.height >> (dropped + 1) > 0
    {
      dropped += 1;
    }

    self.levels.drain(..dropped);
    self.width >>= dropped;
    self.height >>= dropped;

    self
  }

  /// Whether it is one flat image, neither a cube nor a volume: what a two dimensional binding samples.
  pub(crate) fn is_flat(&self) -> bool {
    !self.is_volume && self.layers == 1
  }

  /// Whether any texel may hold blue, judged by block colour endpoints for compressed layouts and by texels for 8-bit
  /// ones; any other layout counts as blue.
  pub(crate) fn has_blue(&self) -> bool {
    // Block size and colour endpoint offset; each endpoint is little-endian 5:6:5, blue lowest.
    let block = |size: usize, colors: usize| {
      self.levels.iter().any(|level| {
        level.chunks_exact(size).any(|block| {
          let endpoint = |at: usize| u16::from_le_bytes([block[colors + at], block[colors + at + 1]]) & 0x1f;

          endpoint(0) != 0 || endpoint(2) != 0
        })
      })
    };
    let texel = |blue: usize| {
      self
        .levels
        .iter()
        .any(|level| level.as_chunks::<4>().0.iter().any(|texel| texel[blue] != 0))
    };

    match self.format {
      wgpu::TextureFormat::Bc1RgbaUnorm | wgpu::TextureFormat::Bc1RgbaUnormSrgb => block(8, 0),
      wgpu::TextureFormat::Bc2RgbaUnorm
      | wgpu::TextureFormat::Bc2RgbaUnormSrgb
      | wgpu::TextureFormat::Bc3RgbaUnorm
      | wgpu::TextureFormat::Bc3RgbaUnormSrgb => block(16, 8),
      wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => texel(2),
      wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => texel(0),
      _ => true,
    }
  }

  /// How a shader reads it: a volume's slices as an array, a cube's faces as a cube, anything else flat.
  pub(crate) fn get_view_dimension(&self) -> wgpu::TextureViewDimension {
    if self.is_volume {
      wgpu::TextureViewDimension::D2Array
    } else if self.layers == Self::CUBE_FACES {
      wgpu::TextureViewDimension::Cube
    } else {
      wgpu::TextureViewDimension::D2
    }
  }
}
