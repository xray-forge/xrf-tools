use xray_thm::{ThmFile, ThmFormat, ThmTextureFlag, ThmTextureParamChunk, ThmTextureType};
use xrf_dds::{D3DFormat, DdsFormat, DdsMetadata, DxgiFormat};
use xrf_error::{XrfError, XrfResult};
use xrf_texture::TextureEncodingFormat;

/// Descriptor the SDK gives a texture that has none (`CImageManager::CreateTextureThumbnail`,
/// `xray/trunk/editors/ECore/Editor/ImageManager.cpp`).
///
/// The format is read from the encoded file, where the SDK guesses it from the alpha.
pub struct TextureEncodedDescriptor;

impl TextureEncodedDescriptor {
  /// Creates the descriptor of the texture `metadata` describes, in `format` or, without one, in the format of its
  /// layout.
  ///
  /// A cube map gets the size of the strip of six faces the SDK builds it from, and no mip map generation, as in the
  /// SDK.
  ///
  /// # Errors
  ///
  /// Returns an error for a volume, for a cube map whose strip is wider than a `u32`, and, without `format`, for a
  /// layout that `ETFormat` cannot name.
  pub fn of(metadata: &DdsMetadata, format: Option<ThmFormat>) -> XrfResult<ThmFile> {
    if metadata.is_volume {
      return Err(XrfError::invalid(
        "Cannot describe a volume texture, which no texture descriptor type names",
      ));
    }

    let format: ThmFormat = format.or_else(|| Self::format_of(metadata.format)).ok_or_else(|| {
      XrfError::invalid(format!(
        "Cannot describe a texture in {} without being told its format, which no descriptor format names",
        metadata.get_format_label()
      ))
    })?;
    let mut file: ThmFile = ThmFile::new_texture();
    let param: &mut ThmTextureParamChunk = file.texture_param.get_or_insert_default();

    param.format = format;
    param.width = metadata.width;
    param.height = metadata.height;
    param.flags.set(ThmTextureFlag::HasAlpha, format.has_alpha_channel());

    if metadata.is_cubemap {
      param.width = metadata.width.checked_mul(6).ok_or_else(|| {
        XrfError::invalid(format!(
          "Cannot describe a cube map of {} texel faces, whose strip of six no descriptor width holds",
          metadata.width
        ))
      })?;
      param.flags.set(ThmTextureFlag::GenerateMipMaps, false);
      file.texture_type = Some(ThmTextureType::CubeMap);
    }

    Ok(file)
  }

  /// Returns the `ETFormat` of an offered format, or `None` for BC7, which `ETFormat` cannot name.
  ///
  /// With `has_alpha`, BC1 is `tfADXT1`, cut-out alpha, instead of `tfDXT1`.
  pub const fn format_of_encoding(format: TextureEncodingFormat, has_alpha: bool) -> Option<ThmFormat> {
    match format {
      TextureEncodingFormat::Bc1 if has_alpha => Some(ThmFormat::Dxt1Alpha),
      TextureEncodingFormat::Bc1 => Some(ThmFormat::Dxt1),
      TextureEncodingFormat::Bc2 => Some(ThmFormat::Dxt3),
      TextureEncodingFormat::Bc3 => Some(ThmFormat::Dxt5),
      TextureEncodingFormat::Rgba8 => Some(ThmFormat::Rgba),
      TextureEncodingFormat::Bc7 => None,
    }
  }

  /// Returns the `ETFormat` of a DDS layout, or `None` for one it cannot name.
  ///
  /// BC1 is always `tfDXT1`, never `tfADXT1`, because the header does not say whether its one bit of alpha is used.
  pub fn format_of(format: DdsFormat) -> Option<ThmFormat> {
    match format {
      DdsFormat::D3d(format) => match format {
        D3DFormat::DXT1 => Some(ThmFormat::Dxt1),
        D3DFormat::DXT3 => Some(ThmFormat::Dxt3),
        D3DFormat::DXT5 => Some(ThmFormat::Dxt5),
        D3DFormat::A8R8G8B8 | D3DFormat::A8B8G8R8 => Some(ThmFormat::Rgba),
        D3DFormat::R8G8B8 | D3DFormat::X8R8G8B8 | D3DFormat::X8B8G8R8 => Some(ThmFormat::Rgb),
        D3DFormat::R5G6B5 => Some(ThmFormat::Rgb565),
        D3DFormat::A1R5G5B5 | D3DFormat::X1R5G5B5 => Some(ThmFormat::Rgba1555),
        D3DFormat::A4R4G4B4 | D3DFormat::X4R4G4B4 => Some(ThmFormat::Rgba4444),
        D3DFormat::A8 => Some(ThmFormat::A8),
        D3DFormat::L8 => Some(ThmFormat::L8),
        D3DFormat::A8L8 => Some(ThmFormat::A8L8),
        _ => None,
      },
      DdsFormat::Dxgi(format) => match format {
        DxgiFormat::BC1_UNorm | DxgiFormat::BC1_UNorm_sRGB => Some(ThmFormat::Dxt1),
        DxgiFormat::BC2_UNorm | DxgiFormat::BC2_UNorm_sRGB => Some(ThmFormat::Dxt3),
        DxgiFormat::BC3_UNorm | DxgiFormat::BC3_UNorm_sRGB => Some(ThmFormat::Dxt5),
        DxgiFormat::R8G8B8A8_UNorm
        | DxgiFormat::R8G8B8A8_UNorm_sRGB
        | DxgiFormat::B8G8R8A8_UNorm
        | DxgiFormat::B8G8R8A8_UNorm_sRGB => Some(ThmFormat::Rgba),
        DxgiFormat::B8G8R8X8_UNorm | DxgiFormat::B8G8R8X8_UNorm_sRGB => Some(ThmFormat::Rgb),
        DxgiFormat::B5G6R5_UNorm => Some(ThmFormat::Rgb565),
        DxgiFormat::B5G5R5A1_UNorm => Some(ThmFormat::Rgba1555),
        DxgiFormat::B4G4R4A4_UNorm => Some(ThmFormat::Rgba4444),
        DxgiFormat::A8_UNorm => Some(ThmFormat::A8),
        _ => None,
      },
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xray_thm::{ThmFile, ThmFormat, ThmTextureFlag, ThmTextureParamChunk, ThmTextureType};
  use xrf_dds::{DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, DdsMipFilter, DdsMipmaps, ImageFormat, Quality};
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};
  use xrf_testing::GeneratedResources;

  use super::TextureEncodedDescriptor;

  fn encoded(case: &str, format: ImageFormat, mipmaps: DdsMipmaps) -> XrfResult<DdsFile> {
    let path: PathBuf = GeneratedResources::path(&format!("xray-texture-build/encoded_descriptor/{case}.dds"));

    xrf_fs::create_dir_all(path.parent().expect("case directory"))?;
    DdsEncoding::new(format, Quality::Fast)
      .encode(&DdsMipChain::build(
        RgbaImage::from_pixel(16, 8, Rgba([10, 20, 30, 40])),
        mipmaps,
      )?)?
      .write_to_path(&path)?;

    DdsFile::read_from_path(&path)
  }

  fn param(file: &ThmFile) -> ThmTextureParamChunk {
    file.texture_param.expect("a texture descriptor carries its parameters")
  }

  #[test]
  fn starts_from_the_sdk_defaults_with_the_size_and_format_of_the_file() -> XrfResult {
    let file: ThmFile = TextureEncodedDescriptor::of(
      &encoded(
        "bc3",
        ImageFormat::BC3RgbaUnorm,
        DdsMipmaps::Filtered(DdsMipFilter::Box),
      )?
      .metadata(),
      None,
    )?;
    let expected: ThmFile = ThmFile::new_texture();

    assert_eq!((param(&file).width, param(&file).height), (16, 8));
    assert_eq!(param(&file).format, ThmFormat::Dxt5);
    assert!(param(&file).flags.has(ThmTextureFlag::HasAlpha));
    assert!(param(&file).flags.has(ThmTextureFlag::GenerateMipMaps));
    assert_eq!(param(&file).mip_filter, param(&expected).mip_filter);
    assert_eq!(file.texture_type, Some(ThmTextureType::Image));
    assert_eq!(file.bump, expected.bump);
    assert_eq!(file.version, Some(ThmFile::VERSION));

    Ok(())
  }

  #[test]
  fn refuses_a_cube_whose_strip_is_wider_than_a_descriptor_holds() -> XrfResult {
    let faces: Vec<DdsMipChain> = (0..6)
      .map(|_| DdsMipChain::build(RgbaImage::new(4, 4), DdsMipmaps::Disabled))
      .collect::<XrfResult<_>>()?;
    let mut bytes: Vec<u8> = DdsEncoding::new(ImageFormat::BC1RgbaUnorm, Quality::Fast)
      .encode_cube(&faces)?
      .write_to_bytes()?;

    // The header states faces so wide that a strip of six does not fit a `u32`.
    bytes[12..20].copy_from_slice(&[0x00, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00, 0x30]);

    let metadata: DdsMetadata = DdsFile::read_metadata_from_bytes(&bytes)?;

    assert!(metadata.is_cubemap);
    assert!(TextureEncodedDescriptor::of(&metadata, None).is_err());

    Ok(())
  }

  #[test]
  fn names_bc1_without_alpha_as_the_sdk_starts_it() -> XrfResult {
    let file: ThmFile = TextureEncodedDescriptor::of(
      &encoded("bc1", ImageFormat::BC1RgbaUnorm, DdsMipmaps::Disabled)?.metadata(),
      None,
    )?;

    assert_eq!(param(&file).format, ThmFormat::Dxt1);
    assert!(!param(&file).flags.has(ThmTextureFlag::HasAlpha));

    Ok(())
  }

  #[test]
  fn refuses_a_layout_no_descriptor_format_names_unless_told_one() -> XrfResult {
    let metadata: DdsMetadata = encoded("bc7", ImageFormat::BC7RgbaUnorm, DdsMipmaps::Disabled)?.metadata();

    assert!(TextureEncodedDescriptor::of(&metadata, None).is_err());
    assert_eq!(
      param(&TextureEncodedDescriptor::of(&metadata, Some(ThmFormat::Dxt5))?).format,
      ThmFormat::Dxt5
    );

    Ok(())
  }
}
