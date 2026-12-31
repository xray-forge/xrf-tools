use std::borrow::Cow;

use xrf_error::XrfResult;
use xrf_gltf::{GltfFile, GltfImage, GltfImageSource};
use xrf_model_gltf_import::GltfModelSource;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::model_file::ModelFile;
use crate::model_picture_source::ModelPictureSource;

/// Picture that an export put into a model or beside it, and not a texture of the game data.
pub(crate) struct ModelPicture<'a> {
  /// Place in the document's list of images.
  pub(crate) index: usize,
  pub(crate) source: ModelPictureSource<'a>,
  /// Names of the materials whose base colour it is.
  pub(crate) materials: Vec<&'a str>,
}

impl<'a> ModelPicture<'a> {
  /// Lists the pictures of `file`, whose content is `model`, found in `search` as the game finds them. A small one that
  /// Blender writes beside a reference is not among them.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub(crate) fn list(file: &ModelFile, model: &'a GltfFile, search: &XraySearch) -> XrfResult<Vec<Self>> {
    let find = |image: GltfImage<'a>| -> Option<Self> {
      let source: ModelPictureSource<'a> = match image.source {
        GltfImageSource::Buffer(bytes) => ModelPictureSource::Inside(bytes),
        GltfImageSource::Text(text) => ModelPictureSource::Text(text),
        GltfImageSource::File(path) => {
          // One outside the tree is no concern of the game's.
          let place: XrayLogicalPath = GltfModelSource::locate_own_image(&file.place, &path)?;
          let asset: Option<XrayAsset> = search.find(place.as_str()).ok().flatten();

          asset.map_or(ModelPictureSource::Lost, |asset| ModelPictureSource::Beside {
            path,
            asset,
          })
        }
      };

      Some(Self {
        index: image.index,
        source,
        materials: image.materials,
      })
    };

    Ok(model.list_images()?.into_iter().filter_map(find).collect())
  }

  /// Returns whether the game draws a material with the picture in place of a texture.
  pub(crate) fn is_drawn(&self) -> bool {
    !self.materials.is_empty()
      && matches!(
        self.source,
        ModelPictureSource::Inside(_) | ModelPictureSource::Beside { .. }
      )
  }

  /// Reads the picture from `search`, in which it was found.
  ///
  /// # Errors
  ///
  /// Returns why it does not read, phrased with the picture as its subject.
  pub(crate) fn read(&self, search: &XraySearch) -> Result<Cow<'a, [u8]>, String> {
    match &self.source {
      ModelPictureSource::Inside(bytes) => Ok(Cow::Borrowed(*bytes)),
      ModelPictureSource::Beside { asset, .. } => search
        .read_asset(asset)
        .map(Cow::Owned)
        .map_err(|error| format!("does not read: {error}")),
      ModelPictureSource::Lost => Err(String::from("is not there")),
      ModelPictureSource::Text(_) => Err(String::from("is written as text, which is not read")),
    }
  }

  /// Returns how many bytes the picture takes, none for one that does not read from `search`.
  pub(crate) fn read_size(&self, search: &XraySearch) -> u64 {
    match &self.source {
      ModelPictureSource::Text(text) => text.len() as u64,
      _ => self.read(search).map_or(0, |it| it.len() as u64),
    }
  }
}
