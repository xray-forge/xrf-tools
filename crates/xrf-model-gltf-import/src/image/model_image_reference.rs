use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::Path;

use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_image::{ImageFileReader, RgbaImage};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::gltf_model_source::GltfModelSource;

/// Reference to a texture that is a picture of a glTF model: `<path of the model>#image<index>` for one inside the model,
/// `<path of the picture>#image` for a file beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelImageReference {
  /// File that holds the picture.
  pub file: XrayLogicalPath,
  /// Place in the model's list of images, or `None` when the file is the picture itself.
  pub index: Option<usize>,
}

impl ModelImageReference {
  /// Most texels along a side of a picture, the largest texture that the renderer's device is sure to take.
  pub const MAX_SIDE: u32 = 8192;

  const LABEL: &'static str = "#image";

  /// Reads a reference, or returns `None` for one to a texture of the game data.
  pub fn parse(reference: &str) -> Option<Self> {
    let (file, index) = reference.rsplit_once(Self::LABEL)?;
    let index: Option<usize> = if index.is_empty() {
      None
    } else {
      Some(index.parse().ok()?)
    };

    if index.is_some() != GltfFormat::find_by_path(Path::new(file)).is_some() {
      return None;
    }

    Some(Self {
      file: XrayLogicalPath::new(file).ok()?,
      index,
    })
  }

  /// Returns the logical path of the file that holds the picture, or `None` when it is not there.
  pub fn locate(&self, search: &XraySearch) -> Option<String> {
    search
      .find(self.file.as_str())
      .ok()?
      .map(|asset| asset.get_logical_path().as_str().to_owned())
  }

  /// Reads the picture.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or has no such picture, or for the reasons of [`Self::decode`].
  pub fn read(&self, search: &XraySearch) -> XrfResult<RgbaImage> {
    Self::decode(&self.read_bytes(search)?)
  }

  /// Reads the PNG or JPEG bytes of the picture, without decoding them.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or has no such picture.
  pub fn read_bytes(&self, search: &XraySearch) -> XrfResult<Vec<u8>> {
    match self.index {
      Some(index) => GltfModelSource::new(search, self.file.as_str())?.read_image(index),
      None => search.read(self.file.as_str()),
    }
  }

  /// Decodes a picture as the game does.
  ///
  /// # Errors
  ///
  /// Returns an error when it is neither PNG nor JPEG, does not decode, or has a side over [`Self::MAX_SIDE`].
  pub fn decode(bytes: &[u8]) -> XrfResult<RgbaImage> {
    ImageFileReader::decode_png_or_jpeg(bytes, Self::MAX_SIDE)
  }
}

impl Display for ModelImageReference {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(formatter, "{}{}", self.file, Self::LABEL)?;

    self.index.map_or(Ok(()), |it| write!(formatter, "{it}"))
  }
}
