use std::borrow::Cow;
use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedBatch, resolve_file_link};
use xrf_gltf::{GltfFile, GltfImageLinks, format_uri};
use xrf_image::{PngFile, RgbaImage};
use xrf_model_gltf_import::GltfMaterialName;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::link_textures::file_link::FileLink;
use crate::model_file::ModelFile;
use crate::model_material::ModelMaterial;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;

/// Replaces the pictures in the files of a tree by references to the textures that their materials name.
pub(crate) struct TextureLinker<'a> {
  /// Root of the tree the files are in.
  pub(crate) root: &'a Path,
  pub(crate) search: &'a XraySearch,
  pub(crate) is_dry_run: bool,
}

impl TextureLinker<'_> {
  /// Largest difference of a colour from the texture's, of 255. Decoders of compressed textures round differently.
  const TOLERANCE: u8 = 2;

  /// Replaces the pictures in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or write, or holds data that would not survive.
  pub(crate) fn link(&self, file: &ModelFile) -> XrfResult<FileLink> {
    let bytes: Vec<u8> = file.read()?;
    let model: GltfFile = GltfFile::read(&bytes, |it| file.read_beside(it))?;
    let mut links: GltfImageLinks = GltfImageLinks::default();
    let mut link: FileLink = FileLink::default();

    for picture in ModelPicture::list(file, &model)? {
      match self.find_texture(file, &picture) {
        Ok(asset) => {
          let texture: &str = asset.get_logical_path().as_str();

          if !self.root.join(texture.replace('\\', "/")).is_file() {
            link.elsewhere += 1;
          }

          links.insert(picture.index, Self::format_reference(file, texture));
          link.linked += 1;

          if let ModelPictureSource::Beside(path) = picture.source {
            link.unused.push(path);
          }
        }
        Err(reason) => link.kept.push(format!("picture {} {reason}", picture.index)),
      }
    }

    let Some(written) = links.apply(&bytes, |it| file.read_beside(it))? else {
      return Ok(link);
    };
    let mut before: usize = bytes.len();
    let mut after: usize = written.bytes.len();

    if let Some(buffer) = &written.buffer {
      before += file.read_beside(&buffer.path)?.len();
      after += buffer.bytes.len();
    }

    if !self.is_dry_run {
      let batch: StagedBatch = StagedBatch::default();

      batch.stage(&resolve_file_link(&file.path)?, &written.bytes)?;

      if let Some(buffer) = &written.buffer {
        batch.stage(&resolve_file_link(&file.locate_beside(&buffer.path))?, &buffer.bytes)?;
      }

      batch.publish()?;
    }

    link.saved = Some(before.saturating_sub(after) as u64);

    Ok(link)
  }

  /// Finds the texture that a picture of `file` shows.
  ///
  /// # Errors
  ///
  /// Returns why there is none, phrased with the picture as its subject.
  fn find_texture(&self, file: &ModelFile, picture: &ModelPicture<'_>) -> Result<XrayAsset, String> {
    let Some(name) = picture.materials.first() else {
      return Err(String::from("is the colour of no material"));
    };
    let texture: &str =
      GltfMaterialName::find_texture(name).ok_or_else(|| format!("is of {name}, whose name has no texture"))?;

    if let Some(other) = picture
      .materials
      .iter()
      .find(|it| GltfMaterialName::find_texture(it) != Some(texture))
    {
      return Err(format!("is of {name} and {other}, which name different textures"));
    }

    let asset: XrayAsset = ModelMaterial::locate_texture(self.search, texture)
      .ok_or_else(|| format!("is of {texture}, which is not found"))?;

    let content: Cow<'_, [u8]> = match &picture.source {
      ModelPictureSource::Inside(bytes) => Cow::Borrowed(*bytes),
      ModelPictureSource::Beside(path) => Cow::Owned(
        file
          .read_beside(path)
          .map_err(|error| format!("does not read: {error}"))?,
      ),
      // There is nothing to lose.
      ModelPictureSource::Lost => return Ok(asset),
      ModelPictureSource::Text(_) => return Err(String::from("is written as text, which is not read")),
    };

    self
      .compare(&content, &asset)
      .map_err(|reason| format!("is of {texture} and {reason}"))?;

    Ok(asset)
  }

  /// Makes sure that nothing painted on a picture is lost with it.
  fn compare(&self, picture: &[u8], asset: &XrayAsset) -> Result<(), String> {
    let unread = |error: XrfError| format!("cannot be compared with it: {error}");
    let picture: RgbaImage = PngFile::decode(picture).map_err(unread)?;
    let bytes: Vec<u8> = self.search.read_asset(asset).map_err(unread)?;
    let texture: RgbaImage = if XrayExtension::Dds.matches_path(asset.get_logical_path().as_str().as_ref()) {
      DdsFile::read_from_vec(bytes).and_then(|it| it.decode_rgba(0))
    } else {
      PngFile::decode(&bytes)
    }
    .map_err(unread)?;

    if picture.dimensions() != texture.dimensions() {
      return Err(String::from("has another size, so it was changed"));
    }

    // An editor drops the alpha where the material does not use it, which leaves the whole picture opaque.
    let channels: usize = if picture.pixels().all(|it| it.0[3] == u8::MAX) {
      3
    } else {
      4
    };
    let is_same: bool = picture.pixels().zip(texture.pixels()).all(|(first, second)| {
      first.0[..channels]
        .iter()
        .zip(&second.0[..channels])
        .all(|(first, second)| first.abs_diff(*second) <= Self::TOLERANCE)
    });

    if is_same {
      Ok(())
    } else {
      Err(String::from("looks different, so it was changed"))
    }
  }

  /// Writes the reference to a texture as a path from the directory of `file`.
  fn format_reference(file: &ModelFile, texture: &str) -> String {
    let depth: usize = file.place.as_str().matches('\\').count();

    format_uri(&format!("{}{texture}", "../".repeat(depth)))
  }
}
