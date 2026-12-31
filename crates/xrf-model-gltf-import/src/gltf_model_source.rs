use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_gltf::{GltfFile, GltfFormat, GltfImageSource};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::image::ModelImageReference;

/// glTF file of the game data, with the files that it names.
pub struct GltfModelSource<'a> {
  search: &'a XraySearch,
  path: XrayLogicalPath,
}

impl<'a> GltfModelSource<'a> {
  /// Directory of the textures that materials name, in which no picture is a model's own.
  const TEXTURES: &'static str = "textures";

  /// Creates the source of the file at `path`, without reading it.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is invalid, or its extension is not that of a glTF file.
  pub fn new(search: &'a XraySearch, path: &str) -> XrfResult<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(path)?;

    if GltfFormat::find_by_path(Path::new(path.as_str())).is_none() {
      return Err(XrfError::invalid(format!("its source {path} is no glTF file")));
    }

    Ok(Self { search, path })
  }

  /// Reads the file, whose arrays may be in one beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when it is no glTF file, or it or the arrays cannot be read.
  pub fn read(&self) -> XrfResult<GltfFile> {
    GltfFile::read(&self.search.read(self.path.as_str())?, |name| {
      let directory: XrayLogicalPath = self
        .path
        .parent()
        .ok_or_else(|| XrfError::invalid("the file is in no directory"))?;

      self.search.read(directory.join(name)?.as_str())
    })
  }

  /// Returns the reference to image `index` of `file` when its picture is the model's own: in the file, or beside it.
  /// `None` for a texture of the game data, a file that is not there, and a picture written as text.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture passes the end of the file's buffer.
  pub fn find_own_image(&self, file: &GltfFile, index: usize) -> XrfResult<Option<ModelImageReference>> {
    Ok(match file.find_image(index)? {
      Some(GltfImageSource::Buffer(_)) => Some(ModelImageReference {
        file: self.path.clone(),
        index: Some(index),
      }),
      Some(GltfImageSource::File(path)) => Self::locate_own_image(&self.path, &path)
        .filter(|it| self.search.find(it.as_str()).is_ok_and(|asset| asset.is_some()))
        .map(|file| ModelImageReference { file, index: None }),
      Some(GltfImageSource::Text(_)) | None => None,
    })
  }

  /// Reads the bytes of a picture that is inside the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or has no such picture in it.
  pub(crate) fn read_image(&self, index: usize) -> XrfResult<Vec<u8>> {
    match self.read()?.find_image(index)? {
      Some(GltfImageSource::Buffer(bytes)) => Ok(bytes.to_vec()),
      _ => Err(XrfError::not_found(format!(
        "{} has no picture {index} in it",
        self.path
      ))),
    }
  }

  /// Returns the place of a picture that the glTF file at `model` names by its path from there, or `None` for a texture
  /// of the game data and for a path that leaves it.
  pub fn locate_own_image(model: &XrayLogicalPath, path: &str) -> Option<XrayLogicalPath> {
    let mut parts: Vec<&str> = model.as_str().split('\\').collect();

    parts.pop();

    for part in path.split(['/', '\\']) {
      match part {
        ".." => {
          parts.pop()?;
        }
        "." | "" => {}
        part => parts.push(part),
      }
    }

    let place: XrayLogicalPath = XrayLogicalPath::new(&parts.join("\\")).ok()?;

    (!XrayLogicalPath::is_component_prefix(place.as_str(), Self::TEXTURES)).then_some(place)
  }
}
