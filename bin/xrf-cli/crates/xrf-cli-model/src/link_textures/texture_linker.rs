use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{StagedFile, resolve_file_link};
use xrf_gltf::{EmbeddedImage, GlbFile, GlbImageLinks, format_uri};
use xrf_image::{PngFile, RgbaImage};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::link_textures::file_link::FileLink;
use crate::model_file::ModelFile;
use crate::model_material::ModelMaterial;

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
    let glb: Vec<u8> = xrf_fs::read_file(&file.path, "Model was not read")?;
    let model: GlbFile = GlbFile::read(&glb)?;
    let mut links: GlbImageLinks = GlbImageLinks::default();
    let mut link: FileLink = FileLink::default();

    for index in ModelMaterial::list_written_images(model.get_document()) {
      link
        .kept
        .push(format!("picture {index} is written as text, which is not read"));
    }

    for image in model.list_embedded_images()? {
      match self.find_texture(&image) {
        Ok(asset) => {
          let texture: &str = asset.get_logical_path().as_str();

          if !self.root.join(texture.replace('\\', "/")).is_file() {
            link.elsewhere += 1;
          }

          links.insert(image.index, Self::format_reference(file, texture));
          link.linked += 1;
        }
        Err(reason) => link.kept.push(format!("picture {} {reason}", image.index)),
      }
    }

    let written: Option<Vec<u8>> = links.apply(&glb)?;

    if let Some(written) = &written
      && !self.is_dry_run
    {
      StagedFile::write(&resolve_file_link(&file.path)?, written)
        .map_err(|error| XrfError::io(format!("Model was not written: {error}"), error.kind()))?;
    }

    link.saved = written.map(|it| glb.len().saturating_sub(it.len()) as u64);

    Ok(link)
  }

  /// Finds the texture that a picture shows.
  ///
  /// # Errors
  ///
  /// Returns why there is none, phrased with the picture as its subject.
  fn find_texture(&self, image: &EmbeddedImage<'_>) -> Result<XrayAsset, String> {
    let Some(name) = image.materials.first() else {
      return Err(String::from("is the colour of no material"));
    };
    let texture: &str =
      ModelMaterial::find_texture(name).ok_or_else(|| format!("is of {name}, whose name has no texture"))?;

    if let Some(other) = image
      .materials
      .iter()
      .find(|it| ModelMaterial::find_texture(it) != Some(texture))
    {
      return Err(format!("is of {name} and {other}, which name different textures"));
    }

    let asset: XrayAsset = ModelMaterial::locate_texture(self.search, texture)
      .ok_or_else(|| format!("is of {texture}, which is not found"))?;

    self
      .compare(image, &asset)
      .map_err(|reason| format!("is of {texture} and {reason}"))?;

    Ok(asset)
  }

  /// Makes sure that nothing painted on a picture is lost with it.
  fn compare(&self, image: &EmbeddedImage<'_>, asset: &XrayAsset) -> Result<(), String> {
    let unread = |error: XrfError| format!("cannot be compared with it: {error}");
    let picture: RgbaImage = PngFile::decode(image.bytes).map_err(unread)?;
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
