use std::io::{Cursor, Read, Write};
use std::path::Path;

use ddsfile::{Dds, DxgiFormat};
use image::{GrayImage, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_fs::{File, StagedFile, format_path};

use crate::encode::dds_image_difference::DdsImageDifference;
use crate::file::dds_base_patch::DdsBasePatch;
use crate::file::dds_base_patcher::DdsBasePatcher;
use crate::file::dds_block_decoder::DdsBlockDecoder;
use crate::file::dds_metadata::DdsMetadata;
use crate::file::dds_png::DdsPng;
use crate::file::dds_sdk_alpha_decoder::DdsSdkAlphaDecoder;
use crate::file::dds_uncompressed_decoder::DdsUncompressedDecoder;
use crate::mip::dds_mip_chain::DdsMipChain;
use crate::renderer::dds_format_support::DdsFormatSupport;
use crate::renderer::dds_renderer::DdsRenderer;

/// Bytes of a DDS header, magic included, without the DX10 extension.
const HEADER_SIZE: u64 = 128;
const DX10_HEADER_SIZE: u64 = 148;

/// Parsed DDS texture: its header and payload.
pub struct DdsFile {
  dds: Dds,
  file_size: u64,
  metadata_size: u64,
}

impl DdsFile {
  /// Bytes of the longest header, DX10 extension included.
  pub const MAX_HEADER_SIZE: usize = DX10_HEADER_SIZE as usize;

  /// Reads a whole texture from a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or does not hold a readable DDS.
  pub fn read_from_path<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    let mut file: File = File::open(path.as_ref())?;
    let file_size: u64 = file.metadata()?.len();
    let dds: Dds = Self::parse(&mut file).map_err(|error| {
      XrfError::invalid(format!(
        "Failed to read texture by path {}, error: {}",
        format_path(path.as_ref()),
        error,
      ))
    })?;

    Self::from_parsed(dds, file_size)
  }

  /// Reads a texture's header facts without its payload, at most [`Self::MAX_HEADER_SIZE`] bytes of the file.
  ///
  /// The payload size comes from the file's length.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or does not begin with a readable DDS header.
  pub fn read_metadata_from_path<P: AsRef<Path>>(path: P) -> XrfResult<DdsMetadata> {
    let file: File = File::open(path.as_ref())?;
    let file_size: u64 = file.metadata()?.len();
    let dds: Dds = Self::parse(&mut file.take(DX10_HEADER_SIZE)).map_err(|error| {
      XrfError::invalid(format!(
        "Failed to read texture header by path {}, error: {}",
        format_path(path.as_ref()),
        error,
      ))
    })?;

    Self::header_metadata(&dds, file_size)
  }

  /// Reads header facts from the bytes of a texture, without copying the payload.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not begin with a readable DDS header.
  pub fn read_metadata_from_bytes(bytes: &[u8]) -> XrfResult<DdsMetadata> {
    let file_size: u64 =
      u64::try_from(bytes.len()).map_err(|_| XrfError::invalid("DDS input exceeds the supported size range"))?;
    let dds: Dds = Self::read_header(bytes)
      .map_err(|error| XrfError::invalid(format!("Failed to read DDS header from memory: {error}.")))?;

    Self::header_metadata(&dds, file_size)
  }

  /// Reads a whole texture from bytes, copying its payload.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not hold a readable DDS.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    let file_size: u64 =
      u64::try_from(bytes.len()).map_err(|_| XrfError::invalid("DDS input exceeds the supported size range"))?;
    let dds: Dds = Self::parse(&mut Cursor::new(bytes))
      .map_err(|error| XrfError::invalid(format!("Failed to read DDS from memory: {error}.")))?;

    Self::from_parsed(dds, file_size)
  }

  /// Reads a whole texture, keeping the given bytes as its payload instead of copying them.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not hold a readable DDS.
  pub fn read_from_vec(mut bytes: Vec<u8>) -> XrfResult<Self> {
    let file_size: u64 =
      u64::try_from(bytes.len()).map_err(|_| XrfError::invalid("DDS input exceeds the supported size range"))?;
    let mut dds: Dds = Self::read_header(&bytes)
      .map_err(|error| XrfError::invalid(format!("Failed to read DDS from memory: {error}.")))?;
    let header_size: usize = usize::try_from(Self::header_size(&dds))
      .map_err(|_| XrfError::invalid("DDS header exceeds the supported size range"))?;

    // The payload is everything after the header, as when the whole file is read.
    bytes.drain(..header_size);
    dds.data = bytes;

    Self::from_parsed(dds, file_size)
  }

  /// Wraps a freshly encoded texture and computes its header and payload sizes.
  pub(crate) fn from_encoded(dds: Dds) -> XrfResult<Self> {
    let data_size: u64 =
      u64::try_from(dds.data.len()).map_err(|_| XrfError::invalid("Encoded DDS exceeds the supported size range"))?;
    let metadata_size: u64 = Self::header_size(&dds);
    let file_size: u64 = metadata_size
      .checked_add(data_size)
      .ok_or_else(|| XrfError::invalid("Encoded DDS size overflowed"))?;

    Ok(Self {
      dds,
      file_size,
      metadata_size,
    })
  }

  /// Returns the header facts of this texture, with sizes measured from its data.
  pub fn metadata(&self) -> DdsMetadata {
    DdsMetadata::from_dds(&self.dds, self.file_size, self.metadata_size)
  }

  /// Returns the payload as stored: every layer's mip chain, largest level first.
  pub fn get_data(&self) -> &[u8] {
    &self.dds.data
  }

  /// Decodes one mip level to RGBA.
  ///
  /// `image_dds` decodes every block-compressed layout and the packings it names. Any other uncompressed packing is
  /// expanded from its header's channel masks. Together they cover every layout found in the shipped textures:
  ///
  /// | Layout | Decoded by |
  /// | --- | --- |
  /// | `DXT1`, `DXT3`, `DXT5` (BC1-BC3), `ATI2` (BC5), `BC7_UNorm` | `image_dds` |
  /// | `A8R8G8B8`, `R8G8B8`, `A8B8G8R8`, `R8G8B8A8_UNorm_sRGB` | `image_dds` |
  /// | `A8` (alpha only), `L8` (luminance), 16-bit alpha-luminance | mask expansion |
  /// | `R5G6B5`, `X8R8G8B8` (no alpha mask) | mask expansion |
  ///
  /// # Errors
  ///
  /// Returns an error when neither decoder reads the layout, the file is a cubemap or volume, or the level is missing
  /// or cut short.
  pub fn decode_rgba(&self, mipmap_level: u32) -> XrfResult<RgbaImage> {
    // Flat block-compressed levels decode in parallel stripes. Anything refused there takes the whole-level path below,
    // which returns the pixels or the error.
    if let Some(image) = DdsBlockDecoder::decode(&self.dds, mipmap_level) {
      return Ok(image);
    }

    match image_dds::image_from_dds(&self.dds, mipmap_level) {
      Ok(image) => Ok(image),
      Err(error) => DdsUncompressedDecoder::decode(&self.dds, mipmap_level).map_err(|fallback| {
        XrfError::invalid(format!(
          "Failed to convert DDS to RGBA image: {error}, and it is no expandable packing either: {fallback}"
        ))
      }),
    }
  }

  /// Compares a decoded mip level with `reference`, as [`DdsImageDifference::between`] does.
  ///
  /// A flat block-compressed level is compared in parallel stripes and never held decoded whole.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::decode_rgba`] and [`DdsImageDifference::between`].
  pub fn compare_rgba(&self, mipmap_level: u32, reference: &RgbaImage) -> XrfResult<DdsImageDifference> {
    match DdsBlockDecoder::compare(&self.dds, mipmap_level, reference) {
      Some(squares) => squares.finish(),
      None => DdsImageDifference::between(reference, &self.decode_rgba(mipmap_level)?),
    }
  }

  /// Decodes the base level's alpha as the X-Ray SDK's compilers read it through FreeImage 3.9, one byte a texel, top
  /// row first.
  ///
  /// It differs from the alpha of [`Self::decode_rgba`] in two cases: DXT5 interpolated alpha rounds to nearest, and
  /// 16-bit and 24-bit packings read opaque.
  ///
  /// # Errors
  ///
  /// Returns an error for a layout FreeImage 3.9 does not load (a DX10 header, alpha-only, luminance), a
  /// block-compressed level whose sides are not whole blocks, or a payload shorter than the level.
  pub fn decode_sdk_alpha(&self) -> XrfResult<GrayImage> {
    DdsSdkAlphaDecoder::decode(&self.dds)
  }

  /// Encodes the base level as a PNG.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::decode_rgba`] and [`DdsPng::encode`].
  pub fn to_png(&self) -> XrfResult<DdsPng> {
    DdsPng::encode(&self.decode_rgba(0)?)
  }

  /// Returns this texture with `patches` painted over its base level in order, each reading the level as it was.
  ///
  /// A block-compressed level keeps the bytes of every block that no patch changes or that a move carries whole between
  /// block boundaries; only blocks a patch cuts through or clears are encoded again.
  ///
  /// # Errors
  ///
  /// Returns an error for a cube, an array, a volume or a texture with mip levels, whose other images would no longer
  /// match the base; when a patch lies off the level; and when [`Self::decode_rgba`] or the encoder fails.
  pub fn patch_base(&self, patches: &[DdsBasePatch]) -> XrfResult<Self> {
    let metadata: DdsMetadata = self.metadata();

    self.patch_base_sized(metadata.width, metadata.height, patches)
  }

  /// Patches as [`Self::patch_base`] does, onto a base level cut or extended from its top left to `width` by `height`
  /// pixels.
  ///
  /// Any new area is transparent, and blocks the new size neither cuts short nor uncovers keep their bytes. Each patch
  /// reads the old level and paints the new one.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::patch_base`], and an error when the new level has no texels or a patch paints off
  /// it.
  pub fn patch_base_sized(&self, width: u32, height: u32, patches: &[DdsBasePatch]) -> XrfResult<Self> {
    DdsBasePatcher::new(&self.dds, &self.decode_rgba(0)?, patches, width, height)?.patch()
  }

  /// Writes the file to `path`, creating its parent directories, through a staged file.
  pub fn write_to_path(&self, path: &Path) -> XrfResult {
    Ok(StagedFile::write_creating_directories(path, &self.write_to_bytes()?)?)
  }

  /// Returns the bytes of the whole file, header and payload.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    self.write_to(&mut bytes)?;

    Ok(bytes)
  }

  /// Writes the whole file, header and payload, into `out`.
  ///
  /// # Errors
  ///
  /// Returns an error when `out` refuses a write.
  pub fn write_to(&self, out: &mut impl Write) -> XrfResult {
    self.dds.write(out).map_invalid_err()
  }

  /// Returns whether the D3D9 renderer, the narrowest of the three, may load this texture.
  ///
  /// It is `false` only for a layout known to be refused; a layout this crate cannot name is `true`.
  pub fn is_xray_compatible(&self) -> bool {
    Self::is_xray_compatible_header(&self.dds)
  }

  /// Returns [`Self::is_xray_compatible`] for the bytes of a file, reading its header alone.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not begin with a readable DDS header.
  pub fn read_xray_compatibility_from_bytes(bytes: &[u8]) -> XrfResult<bool> {
    let dds: Dds = Self::read_header(bytes)
      .map_err(|error| XrfError::invalid(format!("Failed to read DDS from memory: {error}.")))?;

    Ok(Self::is_xray_compatible_header(&dds))
  }

  /// Returns whether `renderer` loads this file's layout.
  ///
  /// A layout this crate cannot name is [`DdsFormatSupport::Unverified`].
  pub fn renderer_support(&self, renderer: DdsRenderer) -> DdsFormatSupport {
    Self::header_renderer_support(&self.dds, renderer)
  }

  fn is_xray_compatible_header(dds: &Dds) -> bool {
    Self::header_renderer_support(dds, DdsRenderer::Dx9) != DdsFormatSupport::Unsupported
  }

  /// Returns [`Self::renderer_support`] from a header alone.
  fn header_renderer_support(dds: &Dds, renderer: DdsRenderer) -> DdsFormatSupport {
    if let Some(header10) = &dds.header10 {
      return renderer.supports(header10.dxgi_format);
    }

    if let Some(format) = dds.get_d3d_format() {
      return renderer.supports_d3d(format);
    }

    match DxgiFormat::try_from_pixel_format(&dds.header.spf) {
      Some(format) => renderer.supports(format),
      None => DdsFormatSupport::Unverified,
    }
  }

  /// Reads the header at the start of `bytes`, with the few bytes after it as its payload.
  ///
  /// `Dds::read` checks no payload length, so the longest header's worth of bytes yields the whole header.
  fn read_header(bytes: &[u8]) -> Result<Dds, ddsfile::Error> {
    Self::parse(&mut Cursor::new(&bytes[..bytes.len().min(Self::MAX_HEADER_SIZE)]))
  }

  /// Reads the header and any payload after it.
  ///
  /// Every read goes through here. The decoders rely on its checks: both sides have texels, and there are no more mip
  /// levels than the size allows. The payload's length is not checked, since a header-only read has none and a chain
  /// cut short still holds its whole levels.
  fn parse(reader: &mut impl Read) -> Result<Dds, ddsfile::Error> {
    let dds: Dds = Dds::read(reader)?;
    let (width, height, depth): (u32, u32, u32) = (dds.get_width(), dds.get_height(), dds.get_depth());

    if width == 0 || height == 0 {
      return Err(ddsfile::Error::InvalidField(format!(
        "a size of {width}x{height}, which holds no texels"
      )));
    }

    // A volume's chain halves its depth too.
    let limit: u32 = DdsMipChain::level_count(width.max(depth), height);
    let levels: u32 = dds.get_num_mipmap_levels();

    if levels > limit {
      return Err(ddsfile::Error::InvalidField(format!(
        "{levels} mip levels, more than the {limit} of {width}x{height}x{depth} texels"
      )));
    }

    Ok(dds)
  }

  fn from_parsed(dds: Dds, file_size: u64) -> XrfResult<Self> {
    let data_size: u64 =
      u64::try_from(dds.data.len()).map_err(|_| XrfError::invalid("DDS payload exceeds the supported size range"))?;
    let metadata_size: u64 = file_size
      .checked_sub(data_size)
      .ok_or_else(|| XrfError::invalid("DDS payload is larger than its source"))?;

    Ok(Self {
      dds,
      file_size,
      metadata_size,
    })
  }

  /// Returns the facts of a header read without its payload, whose size comes from the file's length.
  fn header_metadata(dds: &Dds, file_size: u64) -> XrfResult<DdsMetadata> {
    let metadata_size: u64 = Self::header_size(dds);

    Ok(DdsMetadata {
      data_size: usize::try_from(file_size.saturating_sub(metadata_size))
        .map_err(|_| XrfError::invalid("DDS payload exceeds the supported size range"))?,
      ..DdsMetadata::from_dds(dds, file_size, metadata_size)
    })
  }

  /// Returns the bytes of this texture's header, which the DX10 extension lengthens.
  fn header_size(dds: &Dds) -> u64 {
    if dds.header10.is_some() {
      DX10_HEADER_SIZE
    } else {
      HEADER_SIZE
    }
  }
}

#[cfg(test)]
mod tests {
  use ddsfile::{AlphaMode, Caps2, D3D10ResourceDimension, D3DFormat, Dds, DxgiFormat, NewD3dParams, NewDxgiParams};
  use image::RgbaImage;
  use image_dds::{ImageFormat, Quality};
  use xrf_fs::StagingFaults;
  use xrf_testing::{GeneratedResources, RefusedPublication};

  use super::DdsFile;
  use crate::encode::dds_encoding::DdsEncoding;
  use crate::mip::dds_mip_chain::DdsMipChain;
  use crate::mip::dds_mip_filter::DdsMipFilter;
  use crate::mip::dds_mipmaps::DdsMipmaps;
  use crate::renderer::dds_format_support::DdsFormatSupport;
  use crate::renderer::dds_renderer::DdsRenderer;

  fn encoded_file(width: u32, height: u32, mipmaps: DdsMipmaps) -> DdsFile {
    let chain: DdsMipChain = DdsMipChain::build(RgbaImage::new(width, height), mipmaps).expect("expect a chain");

    DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Slow)
      .encode(&chain)
      .expect("expect the DDS to encode")
  }

  fn dx10_file(format: DxgiFormat) -> DdsFile {
    let dds: Dds = Dds::new_dxgi(NewDxgiParams {
      height: 4,
      width: 4,
      depth: None,
      format,
      mipmap_levels: None,
      array_layers: None,
      caps2: None,
      is_cubemap: false,
      resource_dimension: D3D10ResourceDimension::Texture2D,
      alpha_mode: AlphaMode::Unknown,
    })
    .expect("expect the test DDS to be constructible");
    let mut bytes: Vec<u8> = Vec::new();

    dds.write(&mut bytes).expect("expect the test DDS to serialize");

    DdsFile::read_from_bytes(&bytes).expect("expect the test DDS to parse")
  }

  /// Lists the error of every way to read `bytes` once the header's word at `offset` is `value`.
  fn list_refusals(mut bytes: Vec<u8>, offset: usize, value: u32) -> Vec<String> {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());

    // Tests run in parallel, so each header has its own file.
    let path = GeneratedResources::write(&format!("xrf-dds/refused-header-{offset}-{value}.dds"), &bytes)
      .expect("expect scratch DDS");

    [
      DdsFile::read_from_bytes(&bytes).err(),
      DdsFile::read_from_path(&path).err(),
      DdsFile::read_metadata_from_bytes(&bytes).err(),
      DdsFile::read_metadata_from_path(&path).err(),
      DdsFile::read_xray_compatibility_from_bytes(&bytes).err(),
      DdsFile::read_from_vec(bytes).err(),
    ]
    .into_iter()
    .map(|error| error.expect("expect the header to be refused").to_string())
    .collect()
  }

  #[test]
  fn keeps_the_previous_file_when_publication_fails() {
    let path: std::path::PathBuf = GeneratedResources::create_dir("dds_file/publication")
      .expect("expect a test directory")
      .join("texture.dds");

    xrf_fs::write(&path, b"previous").expect("expect the previous file to be written");
    StagingFaults::fail_next_write();

    assert!(encoded_file(4, 4, DdsMipmaps::Disabled).write_to_path(&path).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");
  }

  #[test]
  fn answers_compatibility_from_the_header_as_the_whole_read_does() {
    // DX10 layouts the D3D9 path loads and refuses, and a file cut short inside its header.
    let files: Vec<DdsFile> = vec![
      encoded_file(8, 8, DdsMipmaps::Disabled),
      dx10_file(DxgiFormat::BC3_UNorm),
      dx10_file(DxgiFormat::BC7_UNorm),
      dx10_file(DxgiFormat::R32G32B32A32_Float),
    ];

    for file in files {
      let bytes: Vec<u8> = file.write_to_bytes().expect("expect DDS bytes");

      assert_eq!(
        DdsFile::read_xray_compatibility_from_bytes(&bytes).expect("expect the header to parse"),
        file.is_xray_compatible()
      );

      let cut: &[u8] = &bytes[..60];

      assert_eq!(
        DdsFile::read_xray_compatibility_from_bytes(cut)
          .map(|_| ())
          .map_err(|error| error.to_string()),
        DdsFile::read_from_bytes(cut)
          .map(|_| ())
          .map_err(|error| error.to_string())
      );
    }
  }

  #[test]
  fn reads_the_same_metadata_from_the_header_alone() {
    let encoded: DdsFile = encoded_file(256, 128, DdsMipmaps::Filtered(DdsMipFilter::Box));
    let bytes: Vec<u8> = encoded.write_to_bytes().expect("expect DDS bytes");
    let path = GeneratedResources::write("xrf-dds/header-only.dds", &bytes).expect("expect scratch DDS");

    assert_eq!(
      DdsFile::read_metadata_from_path(&path).expect("expect the header to parse"),
      DdsFile::read_from_path(&path).expect("expect path to parse").metadata()
    );
  }

  #[test]
  fn reads_a_dx10_header_without_its_payload() {
    // A DX10 header is twenty bytes longer, which the payload size must account for.
    let file: DdsFile = dx10_file(DxgiFormat::BC3_UNorm);
    let bytes: Vec<u8> = file.write_to_bytes().expect("expect DDS bytes");
    let path = GeneratedResources::write("xrf-dds/header-only-dx10.dds", &bytes).expect("expect scratch DDS");

    let metadata = DdsFile::read_metadata_from_path(&path).expect("expect the header to parse");

    assert_eq!(metadata.metadata_size, 148);
    assert_eq!(metadata, file.metadata());
  }

  #[test]
  fn reads_the_same_metadata_from_bytes_and_path() {
    let encoded: DdsFile = encoded_file(64, 32, DdsMipmaps::Disabled);
    let bytes: Vec<u8> = encoded.write_to_bytes().expect("expect DDS bytes");
    let path = GeneratedResources::write("xrf-dds/read-path.dds", &bytes).expect("expect scratch DDS");

    assert_eq!(
      DdsFile::read_from_bytes(&bytes)
        .expect("expect bytes to parse")
        .metadata(),
      DdsFile::read_from_path(&path).expect("expect path to parse").metadata()
    );
  }

  #[test]
  fn reads_the_same_texture_from_bytes_handed_over() {
    // A legacy header and a DX10 one, whose payloads start twenty bytes apart.
    for bytes in [
      encoded_file(64, 32, DdsMipmaps::Filtered(DdsMipFilter::Box)).write_to_bytes(),
      dx10_file(DxgiFormat::BC7_UNorm).write_to_bytes(),
    ] {
      let bytes: Vec<u8> = bytes.expect("expect DDS bytes");
      let copied: DdsFile = DdsFile::read_from_bytes(&bytes).expect("expect bytes to parse");
      let kept: DdsFile = DdsFile::read_from_vec(bytes.clone()).expect("expect bytes to parse");

      assert_eq!(kept.metadata(), copied.metadata());
      assert_eq!(kept.get_data(), copied.get_data());
      assert_eq!(kept.write_to_bytes().expect("expect DDS bytes"), bytes);
    }

    assert!(DdsFile::read_from_vec(b"not a DDS".to_vec()).is_err());
  }

  #[test]
  fn transcodes_the_base_mip_to_png() {
    let png = encoded_file(16, 8, DdsMipmaps::Disabled)
      .to_png()
      .expect("expect the DDS to transcode");

    assert_eq!((png.width, png.height), (16, 8));
    assert_eq!(&png.bytes[..8], b"\x89PNG\r\n\x1a\n");
  }

  #[test]
  fn identifies_xray_compatible_formats() {
    assert!(dx10_file(DxgiFormat::BC1_UNorm_sRGB).is_xray_compatible());
    assert!(dx10_file(DxgiFormat::BC3_UNorm).is_xray_compatible());
    assert!(!dx10_file(DxgiFormat::BC4_UNorm).is_xray_compatible());
  }

  #[test]
  fn reports_which_renderer_paths_load_a_file() {
    assert_eq!(
      dx10_file(DxgiFormat::BC3_UNorm).renderer_support(DdsRenderer::Dx9),
      DdsFormatSupport::Supported
    );
    assert_eq!(
      dx10_file(DxgiFormat::BC7_UNorm).renderer_support(DdsRenderer::Dx9),
      DdsFormatSupport::Unsupported
    );
    assert_eq!(
      dx10_file(DxgiFormat::BC7_UNorm).renderer_support(DdsRenderer::Dx11),
      DdsFormatSupport::Supported
    );
    assert_eq!(
      dx10_file(DxgiFormat::BC7_UNorm).renderer_support(DdsRenderer::OpenGl),
      DdsFormatSupport::Unverified
    );
  }

  #[test]
  fn rejects_malformed_bytes() {
    assert!(DdsFile::read_from_bytes(b"not a DDS").is_err());
  }

  #[test]
  fn refuses_more_mip_levels_than_the_size_carries() {
    let bytes: Vec<u8> = encoded_file(64, 32, DdsMipmaps::Filtered(DdsMipFilter::Box))
      .write_to_bytes()
      .expect("expect DDS bytes");

    assert_eq!(
      DdsFile::read_metadata_from_bytes(&bytes)
        .expect("expect a full chain to parse")
        .declared_mipmap_levels,
      Some(7)
    );

    for count in [8, u32::MAX] {
      for message in list_refusals(bytes.clone(), 28, count) {
        assert!(message.contains("more than the 7 of 64x32x1 texels"), "got {message}");
      }
    }
  }

  #[test]
  fn refuses_a_side_of_no_texels() {
    let bytes: Vec<u8> = encoded_file(8, 8, DdsMipmaps::Disabled)
      .write_to_bytes()
      .expect("expect DDS bytes");

    for (offset, size) in [(12, "8x0"), (16, "0x8")] {
      for message in list_refusals(bytes.clone(), offset, 0) {
        assert!(message.contains(size), "got {message}");
      }
    }
  }

  #[test]
  fn counts_a_volumes_levels_by_its_depth_too() {
    let volume: Dds = Dds::new_d3d(NewD3dParams {
      height: 4,
      width: 4,
      depth: Some(16),
      format: D3DFormat::DXT1,
      mipmap_levels: Some(5),
      caps2: Some(Caps2::VOLUME),
    })
    .expect("expect the test DDS to be constructible");
    let mut bytes: Vec<u8> = Vec::new();

    volume.write(&mut bytes).expect("expect the test DDS to serialize");

    assert_eq!(
      DdsFile::read_metadata_from_bytes(&bytes)
        .expect("expect the header to parse")
        .mipmap_levels,
      5
    );
  }
}
