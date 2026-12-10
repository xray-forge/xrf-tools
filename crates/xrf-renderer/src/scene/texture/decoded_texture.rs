use image::imageops::{self, FilterType};
use xrf_dds::{
  D3DFormat, DdsFile, DdsFormat, DdsMetadata, DdsMipChain, DdsMipFilter, DdsMipmaps, DxgiFormat, RgbaImage,
};
use xrf_error::{XrfError, XrfResult};

use crate::scene::texture::height_field::HeightField;

/// Texels a side a derived height is integrated at most, the bump read at its largest level within it, so a load spends
/// a fraction of a second on one rather than seconds.
const DERIVED_HEIGHT_MOST: u32 = 2048;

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

  /// The heights a tiling bump's normals integrate to (`height_field`), as a texture of one channel from nought to one
  /// about a half, its mips averaged down to a texel: read at the bump's largest level within `DERIVED_HEIGHT_MOST`
  /// texels a side, `dropped` levels below that, as a texture quality drops them. The normal is a bump's `.wzy`.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or one whose sides are not powers of two.
  pub(crate) fn from_bump_heights(bytes: &[u8], dropped: u32) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let levels: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let largest: u32 = metadata.width.max(metadata.height);
    let within: u32 = largest.div_ceil(DERIVED_HEIGHT_MOST).max(1).ilog2();
    let level: u32 = (within + dropped).min(levels - 1);
    let image = file.decode_rgba(level)?;
    let (width, height): (u32, u32) = (image.width(), image.height());

    if !width.is_power_of_two() || !height.is_power_of_two() {
      return Err(XrfError::invalid(format!(
        "A bump of {width} by {height} texels has no height derived from it"
      )));
    }

    let normals: Vec<[f32; 3]> = image
      .as_raw()
      .as_chunks::<4>()
      .0
      .iter()
      .map(|texel| {
        let unit = |channel: u8| f32::from(channel) / 255.0 * 2.0 - 1.0;

        [unit(texel[3]), unit(texel[2]), unit(texel[1])]
      })
      .collect();
    let heights: Vec<f32> = HeightField::normalize_heights(&HeightField::integrate_normals(
      width as usize,
      height as usize,
      &normals,
      (
        HeightField::BUMP_LOW_CUT,
        width.max(height) as f32 / HeightField::BUMP_GRAIN_TEXELS,
      ),
    ));

    Ok(Self::from_heights(width, height, heights))
  }

  /// Heights from nought to one as a texture of one channel, each mip the average of the four texels above it.
  pub(crate) fn from_heights(width: u32, height: u32, heights: Vec<f32>) -> Self {
    let mut levels: Vec<Vec<u8>> = Vec::new();
    let (mut level_width, mut level_height, mut level): (u32, u32, Vec<f32>) = (width, height, heights);

    loop {
      levels.push(
        level
          .iter()
          .map(|it| (it.clamp(0.0, 1.0) * 255.0).round() as u8)
          .collect(),
      );

      if level_width == 1 && level_height == 1 {
        break;
      }

      let (next_width, next_height): (u32, u32) = ((level_width / 2).max(1), (level_height / 2).max(1));
      let at =
        |column: u32, row: u32| level[(row.min(level_height - 1) * level_width + column.min(level_width - 1)) as usize];

      level = (0..next_width * next_height)
        .map(|index| {
          let (column, row): (u32, u32) = ((index % next_width) * 2, (index / next_width) * 2);

          (at(column, row) + at(column + 1, row) + at(column, row + 1) + at(column + 1, row + 1)) * 0.25
        })
        .collect();
      (level_width, level_height) = (next_width, next_height);
    }

    Self {
      format: wgpu::TextureFormat::R8Unorm,
      width,
      height,
      layers: 1,
      is_volume: false,
      levels,
      layout: String::from("derived height"),
      is_expanded: false,
    }
  }

  /// Makes a texture of it on the GPU, every level of every layer written, and answers its view: a cube's, a volume's
  /// slices as an array, or a two dimensional one.
  pub(crate) fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue, label: &str) -> wgpu::TextureView {
    self
      .upload_layers(device, queue, label, self.layers, wgpu::TextureUsages::empty())
      .create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(self.get_view_dimension()),
        ..Default::default()
      })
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

  /// A texture of its first `layers`, each level's read from the start of its bytes, sampled and written to and used
  /// for `usage` besides.
  pub(crate) fn upload_layers(
    &self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    layers: u32,
    usage: wgpu::TextureUsages,
  ) -> wgpu::Texture {
    let size: wgpu::Extent3d = wgpu::Extent3d {
      width: self.width,
      height: self.height,
      depth_or_array_layers: layers,
    };
    let gpu: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size,
      mip_level_count: self.levels.len() as u32,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: self.format,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | usage,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let (block_width, block_height) = self.format.block_dimensions();
    let block_bytes: u32 = self.format.block_copy_size(None).unwrap_or(4);

    for (level, bytes) in self.levels.iter().enumerate() {
      let physical: wgpu::Extent3d = size
        .mip_level_size(level as u32, wgpu::TextureDimension::D2)
        .physical_size(self.format);

      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &gpu,
          mip_level: level as u32,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(physical.width / block_width * block_bytes),
          rows_per_image: Some(physical.height / block_height),
        },
        wgpu::Extent3d {
          depth_or_array_layers: layers,
          ..physical
        },
      );
    }

    gpu
  }

  /// Lays a DDS file out for upload as the engine samples it: block compressed layouts as stored, raw and never
  /// decoded from sRGB, with the file's own mip chain; anything else expanded to eight bits a channel. A cube keeps
  /// its six faces, which only a block layout may hold.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse, a layout neither stored nor expandable, or a cube or volume no
  /// texture is made of: a cube's faces not square, or either's sides not whole blocks.
  pub(crate) fn from_dds(bytes: &[u8]) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let levels: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));

    if metadata.is_cubemap && metadata.width != metadata.height {
      return Err(XrfError::invalid(format!(
        "A cube of {} by {} texels has no square faces",
        metadata.width, metadata.height
      )));
    }

    match Self::find_block_format(&metadata.format) {
      Some(format) if (metadata.is_volume || metadata.is_cubemap) && !Self::is_whole_blocks(&metadata, format) => {
        Err(XrfError::invalid(format!(
          "A cube or volume of {} by {} texels is not whole {} blocks",
          metadata.width,
          metadata.height,
          metadata.get_format_label()
        )))
      }
      Some(format) if metadata.is_volume => Self::from_volume_blocks(&file, &metadata, format),
      Some(format) if metadata.is_cubemap => Self::from_cube_blocks(&file, &metadata, format, levels),
      None if metadata.is_cubemap => match Self::find_texel_cube_format(&metadata.format) {
        Some(format) => Self::from_cube_blocks(&file, &metadata, format, levels),
        None => Err(XrfError::invalid(format!(
          "A {} cube cannot be expanded",
          metadata.get_format_label()
        ))),
      },
      // A block texture's base must be whole blocks to upload as stored; a smaller one is expanded instead.
      Some(format) if Self::is_whole_blocks(&metadata, format) => Self::from_blocks(&file, &metadata, format, levels),
      _ => Self::from_pixels(&file, &metadata, levels),
    }
  }

  /// Whether a file's largest level is whole blocks of a format, which a texture of the format must be.
  fn is_whole_blocks(metadata: &DdsMetadata, format: wgpu::TextureFormat) -> bool {
    let (block_width, block_height) = format.block_dimensions();

    metadata.width.is_multiple_of(block_width) && metadata.height.is_multiple_of(block_height)
  }

  fn from_blocks(file: &DdsFile, metadata: &DdsMetadata, format: wgpu::TextureFormat, levels: u32) -> XrfResult<Self> {
    let (block_width, block_height) = format.block_dimensions();
    let block_bytes: u32 = format
      .block_copy_size(None)
      .ok_or_else(|| XrfError::invalid("A block format without a block size"))?;
    let data: &[u8] = file.get_data();
    let mut offset: usize = 0;
    let mut chain: Vec<Vec<u8>> = Vec::with_capacity(levels as usize);

    for level in 0..levels {
      let width: u32 = (metadata.width >> level).max(1);
      let height: u32 = (metadata.height >> level).max(1);
      let length: usize =
        width.div_ceil(block_width) as usize * height.div_ceil(block_height) as usize * block_bytes as usize;

      // A chain cut short in the file keeps the levels it has.
      let Some(bytes) = offset.checked_add(length).and_then(|end| data.get(offset..end)) else {
        break;
      };

      chain.push(bytes.to_vec());
      offset += length;
    }

    if chain.is_empty() {
      return Err(XrfError::invalid("The texture holds no whole mip level"));
    }

    Ok(Self {
      format,
      width: metadata.width,
      height: metadata.height,
      layers: 1,
      is_volume: false,
      levels: chain,
      layout: metadata.get_format_label(),
      is_expanded: false,
    })
  }

  /// A volume's slices at its top level, one after another, as layers.
  fn from_volume_blocks(file: &DdsFile, metadata: &DdsMetadata, format: wgpu::TextureFormat) -> XrfResult<Self> {
    let (block_width, block_height) = format.block_dimensions();
    let block_bytes: u32 = format
      .block_copy_size(None)
      .ok_or_else(|| XrfError::invalid("A block format without a block size"))?;
    let slices: u32 = metadata.depth.unwrap_or(1).max(1);
    let slice: usize =
      (metadata.width.div_ceil(block_width) * metadata.height.div_ceil(block_height) * block_bytes) as usize;
    let bytes: &[u8] = file
      .get_data()
      .get(..slice * slices as usize)
      .ok_or_else(|| XrfError::invalid("The volume stops before its last slice ends"))?;

    Ok(Self {
      format,
      width: metadata.width,
      height: metadata.height,
      layers: slices,
      is_volume: true,
      levels: vec![bytes.to_vec()],
      layout: metadata.get_format_label(),
      is_expanded: false,
    })
  }

  /// A cube's faces, stored one whole chain after another, regrouped by level: each level's faces together, in order.
  /// Texels four bytes each are blocks of one texel here, uploaded as stored.
  fn from_cube_blocks(
    file: &DdsFile,
    metadata: &DdsMetadata,
    format: wgpu::TextureFormat,
    levels: u32,
  ) -> XrfResult<Self> {
    let (block_width, block_height) = format.block_dimensions();
    let block_bytes: u32 = format
      .block_copy_size(None)
      .ok_or_else(|| XrfError::invalid("A block format without a block size"))?;
    let lengths: Vec<usize> = (0..levels)
      .map(|level| {
        let width: u32 = (metadata.width >> level).max(1);
        let height: u32 = (metadata.height >> level).max(1);

        width.div_ceil(block_width) as usize * height.div_ceil(block_height) as usize * block_bytes as usize
      })
      .collect();
    let face: usize = lengths.iter().sum();
    let data: &[u8] = file.get_data();

    if face
      .checked_mul(Self::CUBE_FACES as usize)
      .is_none_or(|length| data.len() < length)
    {
      return Err(XrfError::invalid("The cube stops before its sixth face ends"));
    }

    let mut offset: usize = 0;
    let chain: Vec<Vec<u8>> = lengths
      .iter()
      .map(|length| {
        let level: Vec<u8> = (0..Self::CUBE_FACES as usize)
          .flat_map(|index| &data[index * face + offset..index * face + offset + length])
          .copied()
          .collect();

        offset += length;

        level
      })
      .collect();

    Ok(Self {
      format,
      width: metadata.width,
      height: metadata.height,
      layers: Self::CUBE_FACES,
      is_volume: false,
      levels: chain,
      layout: metadata.get_format_label(),
      is_expanded: false,
    })
  }

  /// Expands a flat DDS file, its largest `dropped` levels left out, to eight bits a channel at `width` by `height` in
  /// `levels` levels, so frames of other layouts and sizes can share one array. A file whose first kept level is that
  /// size keeps its own levels as authored, any it lacks reduced from it; one of another size is resampled to it from
  /// that level, then reduced. No channel is lost, and a frame is resampled only where it is smaller than the largest.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or one that is not flat.
  pub(crate) fn from_dds_expanded(
    bytes: &[u8],
    dropped: u32,
    (width, height): (u32, u32),
    levels: u32,
  ) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();

    if metadata.is_volume || metadata.is_cubemap {
      return Err(XrfError::invalid("A cube or volume cannot be a sequence's frame"));
    }

    let stored: u32 = metadata.mipmap_levels.max(1);
    let first: u32 = dropped.min(stored - 1);
    let levels: usize = levels.clamp(1, Self::get_chain_length(width, height)) as usize;
    let first_size: (u32, u32) = ((metadata.width >> first).max(1), (metadata.height >> first).max(1));
    let mut chain: Vec<RgbaImage> = if first_size == (width, height) {
      let own: u32 = (stored - first).min(levels as u32);

      (first..first + own)
        .map_while(|level| file.decode_rgba(level).ok())
        .collect()
    } else {
      vec![imageops::resize(
        &file.decode_rgba(first)?,
        width,
        height,
        FilterType::CatmullRom,
      )]
    };
    let base: RgbaImage = chain
      .first()
      .cloned()
      .ok_or_else(|| XrfError::invalid("The texture holds no level that decodes"))?;

    if chain.len() < levels {
      let reduced: DdsMipChain = DdsMipChain::build(base, DdsMipmaps::Filtered(DdsMipFilter::Kaiser))?;

      chain.extend(reduced.levels()[chain.len()..levels].iter().cloned());
    }

    Ok(Self {
      format: wgpu::TextureFormat::Rgba8Unorm,
      width,
      height,
      layers: 1,
      is_volume: false,
      levels: chain.into_iter().map(RgbaImage::into_raw).collect(),
      layout: metadata.get_format_label(),
      is_expanded: true,
    })
  }

  fn from_pixels(file: &DdsFile, metadata: &DdsMetadata, levels: u32) -> XrfResult<Self> {
    let chain: Vec<Vec<u8>> = (0..levels)
      .map_while(|level| file.decode_rgba(level).ok().map(|image| image.into_raw()))
      .collect();

    if chain.is_empty() {
      return Err(XrfError::invalid(format!(
        "A {} texture cannot be expanded",
        metadata.get_format_label()
      )));
    }

    Ok(Self {
      format: wgpu::TextureFormat::Rgba8Unorm,
      width: metadata.width,
      height: metadata.height,
      layers: 1,
      is_volume: false,
      levels: chain,
      layout: metadata.get_format_label(),
      is_expanded: true,
    })
  }

  /// The GPU format a block compressed layout uploads as, raw; `None` for a layout that is expanded instead.
  fn find_block_format(format: &DdsFormat) -> Option<wgpu::TextureFormat> {
    use wgpu::TextureFormat as Gpu;

    Some(match format {
      DdsFormat::D3d(D3DFormat::DXT1) => Gpu::Bc1RgbaUnorm,
      DdsFormat::D3d(D3DFormat::DXT2 | D3DFormat::DXT3) => Gpu::Bc2RgbaUnorm,
      DdsFormat::D3d(D3DFormat::DXT4 | D3DFormat::DXT5) => Gpu::Bc3RgbaUnorm,
      DdsFormat::Dxgi(DxgiFormat::BC1_UNorm | DxgiFormat::BC1_UNorm_sRGB | DxgiFormat::BC1_Typeless) => {
        Gpu::Bc1RgbaUnorm
      }
      DdsFormat::Dxgi(DxgiFormat::BC2_UNorm | DxgiFormat::BC2_UNorm_sRGB | DxgiFormat::BC2_Typeless) => {
        Gpu::Bc2RgbaUnorm
      }
      DdsFormat::Dxgi(DxgiFormat::BC3_UNorm | DxgiFormat::BC3_UNorm_sRGB | DxgiFormat::BC3_Typeless) => {
        Gpu::Bc3RgbaUnorm
      }
      DdsFormat::Dxgi(DxgiFormat::BC4_UNorm | DxgiFormat::BC4_Typeless) => Gpu::Bc4RUnorm,
      DdsFormat::Dxgi(DxgiFormat::BC4_SNorm) => Gpu::Bc4RSnorm,
      DdsFormat::Dxgi(DxgiFormat::BC5_UNorm | DxgiFormat::BC5_Typeless) => Gpu::Bc5RgUnorm,
      DdsFormat::Dxgi(DxgiFormat::BC5_SNorm) => Gpu::Bc5RgSnorm,
      DdsFormat::Dxgi(DxgiFormat::BC6H_UF16 | DxgiFormat::BC6H_Typeless) => Gpu::Bc6hRgbUfloat,
      DdsFormat::Dxgi(DxgiFormat::BC6H_SF16) => Gpu::Bc6hRgbFloat,
      DdsFormat::Dxgi(DxgiFormat::BC7_UNorm | DxgiFormat::BC7_UNorm_sRGB | DxgiFormat::BC7_Typeless) => {
        Gpu::Bc7RgbaUnorm
      }
      _ => return None,
    })
  }

  /// The GPU format a cube of texels four bytes each uploads as, raw, the way an irradiance cube is stored; `None` for
  /// any other texel layout.
  fn find_texel_cube_format(format: &DdsFormat) -> Option<wgpu::TextureFormat> {
    Some(match format {
      DdsFormat::D3d(D3DFormat::A8R8G8B8 | D3DFormat::X8R8G8B8) => wgpu::TextureFormat::Bgra8Unorm,
      DdsFormat::D3d(D3DFormat::A8B8G8R8 | D3DFormat::X8B8G8R8) => wgpu::TextureFormat::Rgba8Unorm,
      DdsFormat::Dxgi(DxgiFormat::B8G8R8A8_UNorm | DxgiFormat::B8G8R8X8_UNorm) => wgpu::TextureFormat::Bgra8Unorm,
      DdsFormat::Dxgi(DxgiFormat::R8G8B8A8_UNorm) => wgpu::TextureFormat::Rgba8Unorm,
      _ => return None,
    })
  }
}
