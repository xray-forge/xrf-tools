use xrf_dds::{D3DFormat, DdsFile, DdsFormat, DdsMetadata, DdsMipChain, DdsMipFilter, DdsMipmaps, DxgiFormat};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_image::imageops::{self, FilterType};

use crate::scene::texture::decoded_texture::DecodedTexture;

impl DecodedTexture {
  /// Decodes a DDS file for upload as the engine samples it, never decoding sRGB.
  ///
  /// Block compressed layouts keep their data and mip chain; any other flat layout is expanded to eight bits a channel.
  /// A cube keeps its faces and chain: block, four-byte and half-float texels as stored, three-byte texels widened to
  /// four.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse, an unsupported layout, a cube with faces that are not square, or
  /// a cube or volume with sides that are not whole blocks.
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
      Some(format) if metadata.is_cubemap => Self::from_cube_blocks(file.get_data(), &metadata, format, levels),
      None if metadata.is_cubemap => match Self::find_texel_cube_format(&metadata.format) {
        Some(format) => Self::from_cube_blocks(file.get_data(), &metadata, format, levels),
        // No GPU format has three bytes a texel, so a 24-bit cube, as in modded night skies, gains an opaque alpha.
        None if metadata.format == DdsFormat::D3d(D3DFormat::R8G8B8) => Self::from_cube_blocks(
          &Self::widen_bgr(file.get_data()),
          &metadata,
          wgpu::TextureFormat::Bgra8Unorm,
          levels,
        ),
        None => Err(XrfError::invalid(format!(
          "A {} cube cannot be expanded",
          metadata.get_format_label()
        ))),
      },
      // A block texture's base must be whole blocks to upload as stored; a smaller one is expanded.
      Some(format) if Self::is_whole_blocks(&metadata, format) => Self::from_blocks(&file, &metadata, format, levels),
      _ => Self::from_pixels(&file, &metadata, levels),
    }
  }

  /// Decodes a flat DDS file from its first level within `max_size` texels a side to eight bits a channel, `width` by
  /// `height`, in `levels` levels, so unlike frames can share one array.
  ///
  /// A file whose first kept level has that size keeps its own levels, and missing ones are reduced from them. Any
  /// other is resampled from that level, then reduced.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or is not flat.
  pub(crate) fn from_dds_expanded(
    bytes: &[u8],
    max_size: u32,
    (width, height): (u32, u32),
    levels: u32,
  ) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();

    if metadata.is_volume || metadata.is_cubemap {
      return Err(XrfError::invalid("A cube or volume cannot be a sequence's frame"));
    }

    let stored: u32 = metadata.mipmap_levels.max(1);
    let side: u32 = metadata.width.max(metadata.height);
    let first: u32 = (0..stored)
      .find(|level| side >> level <= max_size)
      .unwrap_or(stored - 1);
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

  fn from_blocks(file: &DdsFile, metadata: &DdsMetadata, format: wgpu::TextureFormat, levels: u32) -> XrfResult<Self> {
    let data: &[u8] = file.get_data();
    let mut offset: usize = 0;
    let mut chain: Vec<Vec<u8>> = Vec::with_capacity(levels as usize);

    for level in 0..levels {
      let length: usize = Self::get_level_length(metadata, format, level)?;

      // A truncated chain keeps the levels it has.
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

  /// Reads a volume's top level, with its slices as layers.
  fn from_volume_blocks(file: &DdsFile, metadata: &DdsMetadata, format: wgpu::TextureFormat) -> XrfResult<Self> {
    let slices: u32 = metadata.depth.unwrap_or(1).max(1);
    let bytes: &[u8] = Self::get_level_length(metadata, format, 0)?
      .checked_mul(slices as usize)
      .and_then(|length| file.get_data().get(..length))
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

  /// Reads a cube, regrouping faces stored one whole chain after another into levels with all six faces each. Plain
  /// texels count as blocks of one texel, taken from `data`.
  fn from_cube_blocks(
    data: &[u8],
    metadata: &DdsMetadata,
    format: wgpu::TextureFormat,
    levels: u32,
  ) -> XrfResult<Self> {
    let lengths: Vec<usize> = (0..levels)
      .map(|level| Self::get_level_length(metadata, format, level))
      .collect::<XrfResult<Vec<usize>>>()?;
    let face: usize = lengths.iter().sum();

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

  /// Returns whether a file's largest level is whole blocks of a format, as the GPU requires.
  fn is_whole_blocks(metadata: &DdsMetadata, format: wgpu::TextureFormat) -> bool {
    let (block_width, block_height) = format.block_dimensions();

    metadata.width.is_multiple_of(block_width) && metadata.height.is_multiple_of(block_height)
  }

  /// Returns the bytes one layer of a file's level takes in a format.
  fn get_level_length(metadata: &DdsMetadata, format: wgpu::TextureFormat, level: u32) -> XrfResult<usize> {
    let (block_width, block_height) = format.block_dimensions();
    let block_bytes: u32 = format
      .block_copy_size(None)
      .ok_or_else(|| XrfError::invalid("A block format without a block size"))?;
    let (width, height): (u32, u32) = ((metadata.width >> level).max(1), (metadata.height >> level).max(1));

    Ok(width.div_ceil(block_width) as usize * height.div_ceil(block_height) as usize * block_bytes as usize)
  }

  /// Returns the raw GPU format of a block compressed layout, or `None` for one that is expanded.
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

  /// Returns the raw GPU format of a cube of plain texels: four bytes each, as in irradiance cubes, or four half
  /// floats, as in modded high dynamic range skies. `None` for any other layout.
  fn find_texel_cube_format(format: &DdsFormat) -> Option<wgpu::TextureFormat> {
    Some(match format {
      DdsFormat::D3d(D3DFormat::A8R8G8B8 | D3DFormat::X8R8G8B8) => wgpu::TextureFormat::Bgra8Unorm,
      DdsFormat::D3d(D3DFormat::A8B8G8R8 | D3DFormat::X8B8G8R8) => wgpu::TextureFormat::Rgba8Unorm,
      DdsFormat::Dxgi(DxgiFormat::B8G8R8A8_UNorm | DxgiFormat::B8G8R8X8_UNorm) => wgpu::TextureFormat::Bgra8Unorm,
      DdsFormat::Dxgi(DxgiFormat::R8G8B8A8_UNorm) => wgpu::TextureFormat::Rgba8Unorm,
      // Direct3D 9 names channels from the high bits down, so A16B16G16R16F stores red first, as in DXGI.
      DdsFormat::D3d(D3DFormat::A16B16G16R16F) | DdsFormat::Dxgi(DxgiFormat::R16G16B16A16_Float) => {
        wgpu::TextureFormat::Rgba16Float
      }
      _ => return None,
    })
  }

  /// Widens `R8G8B8` texels, stored blue first, to `Bgra8Unorm` with an opaque alpha, for every level and face alike.
  fn widen_bgr(data: &[u8]) -> Vec<u8> {
    data
      .as_chunks::<3>()
      .0
      .iter()
      .flat_map(|&[blue, green, red]| [blue, green, red, u8::MAX])
      .collect()
  }
}
