use xrf_error::XrfResult;
use xrf_gltf::{GltfFile, GltfImage, GltfImageSource};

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
  /// Directory of the textures in a tree.
  const TEXTURES: &'static str = "textures";

  /// Lists the pictures of `file`, whose content is `model`. A small one that Blender writes beside a reference is not
  /// among them.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub(crate) fn list(file: &ModelFile, model: &'a GltfFile) -> XrfResult<Vec<Self>> {
    let find = |image: GltfImage<'a>| -> Option<Self> {
      let source: ModelPictureSource<'a> = match image.source {
        GltfImageSource::Buffer(bytes) => ModelPictureSource::Inside(bytes),
        GltfImageSource::Text(text) if text.starts_with("data:") => ModelPictureSource::Text(text),
        GltfImageSource::Text(_) => return None,
        GltfImageSource::File(path) => {
          // One outside the tree is no concern of the game's.
          let place: Vec<String> = file.place_beside(&path)?;

          if place.first().is_some_and(|it| it == Self::TEXTURES) {
            return None;
          }

          if file.locate_beside(&path).is_file() {
            ModelPictureSource::Beside(path)
          } else {
            ModelPictureSource::Lost
          }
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
}
