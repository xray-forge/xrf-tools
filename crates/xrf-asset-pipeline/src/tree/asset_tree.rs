use std::fs;
use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{format_path, resolve_absolute_path};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayMountMode, XraySearchPlan};

use crate::form::SourceForm;
use crate::level::LevelPaths;
use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::asset_listing::AssetListing;

/// A directory the pipeline owns, rawdata or the gamedata compiled from it, told by the record at its root.
pub(crate) struct AssetTree {
  root: PathBuf,
  listing: AssetListing,
  /// Where each listed file stands, under the name the host holds it by.
  files: HashMap<XrayLogicalPath, PathBuf>,
}

impl AssetTree {
  /// The tree at `root`.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory is not there or cannot be listed.
  pub(crate) fn open(root: &Path) -> XrfResult<Self> {
    let listing: AssetListing = AssetListing::of(
      &XraySearchPlan::new()
        .with_root_mode("tree", root, XrayMountMode::Directory)?
        .open()?,
    )?;

    Ok(Self {
      root: root.to_path_buf(),
      files: listing
        .assets
        .iter()
        .filter_map(|asset| {
          asset
            .to_physical_path()
            .map(|file| (asset.get_logical_path().clone(), file))
        })
        .collect(),
      listing,
    })
  }

  /// The tree at `root` as a run writes it: one an earlier run left its record `record_name` in, or an empty directory
  /// or none yet.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory holds files but no such record, whose files a run would mix with its own, or
  /// when it cannot be listed.
  pub(crate) fn open_destination(root: &Path, record_name: &str) -> XrfResult<Self> {
    if !root.exists() {
      return Ok(Self {
        root: root.to_path_buf(),
        listing: AssetListing::default(),
        files: HashMap::default(),
      });
    }

    let tree: Self = Self::open(root)?;

    if !tree.files.is_empty() && !root.join(record_name).is_file() {
      return Err(XrfError::invalid(format!(
        "{} holds files but no {record_name}, so they are not this command's to replace; name an empty directory, or one \
         an earlier run wrote",
        format_path(root)
      )));
    }

    Ok(tree)
  }

  /// Refuses a run whose source and destination hold one another, as what it writes would be read as its source.
  ///
  /// # Errors
  ///
  /// Returns an error naming the two where one is inside the other.
  pub(crate) fn ensure_apart(source: &Path, destination: &Path) -> XrfResult {
    let [first, second] = [resolve_absolute_path(source)?, resolve_absolute_path(destination)?];

    if first.starts_with(&second) || second.starts_with(&first) {
      return Err(XrfError::invalid(format!(
        "{} and {} hold one another; name a destination outside the source",
        format_path(source),
        format_path(destination)
      )));
    }

    Ok(())
  }

  pub(crate) fn get_root(&self) -> &Path {
    &self.root
  }

  /// The tree's files, in the order of their paths.
  pub(crate) fn list_files(&self) -> Vec<&XrayLogicalPath> {
    self.listing.assets.iter().map(XrayAsset::get_logical_path).collect()
  }

  /// As [`AssetListing::find_ambiguity`].
  pub(crate) fn find_ambiguity(&self, path: &XrayLogicalPath) -> Option<&AssetRefusal> {
    self.listing.find_ambiguity(path)
  }

  /// The first file the tree holds that keeps the gamedata file at `asset` from standing there as it is: a source of
  /// it, the scene of the level it is the main file of, or any file of a directory taking its name.
  pub(crate) fn find_source(&self, asset: &XrayLogicalPath) -> Option<&XrayLogicalPath> {
    if let Some(level) = LevelPaths::find_of_level_file(asset) {
      let scene: XrayLogicalPath = LevelPaths::get_scene(&level).ok()?;

      return self.files.get_key_value(&scene).map(|(scene, _)| scene);
    }

    let form: &dyn SourceForm = AssetRule::of_asset(asset).get_source_form()?;
    let directory: XrayLogicalPath = form.get_directory(asset).ok()?;

    self.list_files().into_iter().find(|file| {
      *file != asset
        && XrayLogicalPath::is_component_prefix(file.as_str(), directory.as_str())
        && (directory == *asset || (form.holds(asset, file.file_name()) && file.parent().as_ref() == Some(&directory)))
    })
  }

  /// Where the file at `path` stands, if the tree holds it.
  pub(crate) fn find(&self, path: &XrayLogicalPath) -> Option<&Path> {
    self.files.get(path).map(PathBuf::as_path)
  }

  /// The bytes of the file at `path`, or none where the tree does not hold it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    self
      .find(path)
      .map(|file| {
        fs::read(file)
          .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(file)), error.kind()))
      })
      .transpose()
  }

  /// Deletes the file at `path`, and each directory that leaves empty up to the root; nothing where the tree does not
  /// hold the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be deleted.
  pub(crate) fn remove(&self, path: &XrayLogicalPath) -> XrfResult {
    let Some(file) = self.find(path) else {
      return Ok(());
    };

    fs::remove_file(file)
      .map_err(|error| XrfError::io(format!("{} was not deleted: {error}", format_path(file)), error.kind()))?;

    let mut directory: Option<&Path> = file.parent();

    // A directory still holding a file refuses to go, which ends the walk; none at or above the root is tried.
    while let Some(parent) = directory
      .filter(|parent| parent.starts_with(&self.root) && *parent != self.root && fs::remove_dir(parent).is_ok())
    {
      directory = parent.parent();
    }

    Ok(())
  }

  /// The bytes of the file at `path`, one of [`Self::list_files`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or the tree holds none.
  pub(crate) fn read_listed(&self, path: &XrayLogicalPath) -> XrfResult<Vec<u8>> {
    self
      .read(path)?
      .ok_or_else(|| XrfError::internal(format!("{path} was listed but is not in {}", format_path(&self.root))))
  }
}
