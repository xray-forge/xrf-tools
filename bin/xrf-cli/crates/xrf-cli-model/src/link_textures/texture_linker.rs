use std::sync::OnceLock;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedBatch, format_path, resolve_file_link};
use xrf_gltf::{GltfFile, GltfImageLinks, format_uri};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::link_textures::buffer_users::BufferUsers;
use crate::link_textures::file_link::FileLink;
use crate::model_file::ModelFile;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;
use crate::model_tree::ModelTree;
use crate::texture_match::TextureMatch;

/// Replaces the pictures in the files of a tree by references to the textures that their materials name.
pub(crate) struct TextureLinker<'a> {
  tree: &'a ModelTree,
  search: &'a XraySearch,
  is_dry_run: bool,
  /// Read once a file beside a model is to be written, which few runs do.
  buffers: OnceLock<XrfResult<BufferUsers>>,
}

impl<'a> TextureLinker<'a> {
  pub(crate) fn new(tree: &'a ModelTree, search: &'a XraySearch, is_dry_run: bool) -> Self {
    Self {
      tree,
      search,
      is_dry_run,
      buffers: OnceLock::new(),
    }
  }

  /// Replaces the pictures in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read or write, holds data that would not survive, or shares its arrays,
  /// which would change, with another.
  pub(crate) fn link(&self, file: &ModelFile) -> XrfResult<FileLink> {
    let bytes: Vec<u8> = file.read()?;
    let model: GltfFile = GltfFile::read(&bytes, |it| file.read_beside(it))?;
    let textures: TextureMatch<'_> = TextureMatch { search: self.search };
    let mut links: GltfImageLinks = GltfImageLinks::default();
    let mut link: FileLink = FileLink::default();
    // Files beside the model by their places, since two pictures may be in one.
    let mut replaced: BTreeMap<XrayLogicalPath, String> = BTreeMap::new();
    let mut kept: BTreeSet<XrayLogicalPath> = BTreeSet::new();

    for picture in ModelPicture::list(file, &model, self.search)? {
      let found: Result<XrayAsset, String> = textures.find(&picture);

      if let ModelPictureSource::Beside { path, asset } = picture.source {
        let place: XrayLogicalPath = asset.get_logical_path().clone();

        if found.is_ok() {
          replaced.entry(place).or_insert(path);
        } else {
          kept.insert(place);
        }
      }

      match found {
        Ok(asset) => {
          let texture: &str = asset.get_logical_path().as_str();

          if !self.tree.root.join(texture.replace('\\', "/")).is_file() {
            link.elsewhere += 1;
          }

          links.insert(picture.index, Self::format_reference(file, texture));
          link.linked += 1;
        }
        Err(reason) => link.kept.push(format!("picture {} {reason}", picture.index)),
      }
    }

    link.unused = replaced
      .into_iter()
      .filter(|(place, _)| !kept.contains(place))
      .map(|(_, path)| path)
      .collect();

    let Some(written) = links.apply(&bytes, |it| file.read_beside(it))? else {
      return Ok(link);
    };
    let mut before: usize = bytes.len();
    let mut after: usize = written.bytes.len();

    if let Some(buffer) = &written.buffer {
      self.ensure_own_buffer(file, &buffer.path)?;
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

  /// Refuses to change the file at `buffer` beside `file` when another glTF file keeps its arrays there.
  fn ensure_own_buffer(&self, file: &ModelFile, buffer: &str) -> XrfResult {
    let users: &BufferUsers = self
      .buffers
      .get_or_init(|| BufferUsers::read(&self.tree.root))
      .as_ref()
      .map_err(XrfError::clone)?;

    match users.find_other(&file.path, &file.locate_beside(buffer))? {
      Some(other) => Err(XrfError::invalid(format!(
        "{} keeps its arrays in {buffer} too, which a change would break",
        format_path(other)
      ))),
      None => Ok(()),
    }
  }

  /// Writes the reference to a texture as a path from the directory of `file`.
  fn format_reference(file: &ModelFile, texture: &str) -> String {
    let depth: usize = file.place.as_str().matches('\\').count();

    format_uri(&format!("{}{texture}", "../".repeat(depth)))
  }
}
