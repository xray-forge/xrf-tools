mod decoded_texture_cut_out_edge;
mod decoded_texture_dds;
mod decoded_texture_diffuse;
mod decoded_texture_heights;
mod decoded_texture_staging;
mod decoded_texture_upload;

use crate::scene::texture::texture_mip_chain::TextureMipChain;

/// Texture decoded from its file and laid out for upload: its mip chain, with a cube's six faces in each level, or a
/// volume's slices as layers of the top level only.
pub(crate) struct DecodedTexture {
  pub format: wgpu::TextureFormat,
  pub width: u32,
  pub height: u32,
  /// One, a cube's six faces, or a volume's slice count.
  pub layers: u32,
  /// Whether the layers are a volume's slices, which the shader blends itself.
  pub is_volume: bool,
  /// Bytes of each mip level, largest first, layer after layer.
  pub levels: Vec<Vec<u8>>,
  /// Name of the file's layout.
  pub layout: String,
  /// Whether it was expanded to eight bits a channel instead of kept as stored.
  pub is_expanded: bool,
}

impl DecodedTexture {
  /// Faces of a cube.
  pub(crate) const CUBE_FACES: u32 = 6;

  /// Returns the most mip levels a texture of these sides can have, down to one texel.
  pub(crate) fn get_chain_length(width: u32, height: u32) -> u32 {
    u32::BITS - width.max(height).max(1).leading_zeros()
  }

  /// Returns whether the texture's sides and layers are within the device's limits for two dimensional textures.
  pub(crate) fn is_within(&self, limits: &wgpu::Limits) -> bool {
    self.width <= limits.max_texture_dimension_2d
      && self.height <= limits.max_texture_dimension_2d
      && self.layers <= limits.max_texture_array_layers
  }

  /// Removes the largest levels until the longer side fits `max_size` texels, as far as its chain allows, and returns
  /// the mip chain it was cut from.
  pub(crate) fn limit_size(&mut self, max_size: u32) -> TextureMipChain {
    let chain: TextureMipChain = TextureMipChain::of(self).with_limit(max_size);

    self.levels.drain(..chain.first_mip as usize);
    self.width >>= chain.first_mip;
    self.height >>= chain.first_mip;

    chain
  }

  /// Returns whether the texture is one flat image, neither a cube nor a volume.
  pub(crate) fn is_flat(&self) -> bool {
    !self.is_volume && self.layers == 1
  }

  /// Returns whether any texel may hold blue, judged by block colour endpoints for compressed layouts and by texels for
  /// 8-bit ones; any other layout counts as blue.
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

  /// Returns the view dimension: an array for a volume, a cube, or flat.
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
