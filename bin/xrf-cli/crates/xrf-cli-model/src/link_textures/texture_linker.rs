use std::path::Path;

use xrf_error::XrfResult;
use xrf_fs::{StagedBatch, resolve_file_link};
use xrf_gltf::{GltfFile, GltfImageLinks, format_uri};
use xrf_vfs::XraySearch;

use crate::link_textures::file_link::FileLink;
use crate::model_file::ModelFile;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;
use crate::texture_match::TextureMatch;

/// Replaces the pictures in the files of a tree by references to the textures that their materials name.
pub(crate) struct TextureLinker<'a> {
  /// Root of the tree the files are in.
  pub(crate) root: &'a Path,
  pub(crate) search: &'a XraySearch,
  pub(crate) is_dry_run: bool,
}

impl TextureLinker<'_> {
  /// Replaces the pictures in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or write, or holds data that would not survive.
  pub(crate) fn link(&self, file: &ModelFile) -> XrfResult<FileLink> {
    let bytes: Vec<u8> = file.read()?;
    let model: GltfFile = GltfFile::read(&bytes, |it| file.read_beside(it))?;
    let textures: TextureMatch<'_> = TextureMatch { search: self.search };
    let mut links: GltfImageLinks = GltfImageLinks::default();
    let mut link: FileLink = FileLink::default();

    for picture in ModelPicture::list(file, &model, self.search)? {
      match textures.find(&picture) {
        Ok(asset) => {
          let texture: &str = asset.get_logical_path().as_str();

          if !self.root.join(texture.replace('\\', "/")).is_file() {
            link.elsewhere += 1;
          }

          links.insert(picture.index, Self::format_reference(file, texture));
          link.linked += 1;

          if let ModelPictureSource::Beside { path, .. } = picture.source {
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

  /// Writes the reference to a texture as a path from the directory of `file`.
  fn format_reference(file: &ModelFile, texture: &str) -> String {
    let depth: usize = file.place.as_str().matches('\\').count();

    format_uri(&format!("{}{texture}", "../".repeat(depth)))
  }
}
