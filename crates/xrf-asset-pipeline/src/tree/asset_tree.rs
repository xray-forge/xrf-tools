use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{format_path, resolve_absolute_path};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayMountMode, XraySearchPlan};

use crate::form::SourceForm;
use crate::level::LevelPaths;
use crate::rule::{AssetRefusal, AssetRule};
use crate::tree::asset_listing::AssetListing;

/// Directory that the pipeline owns, rawdata or compiled gamedata, identified by the record at its root.
pub(crate) struct AssetTree {
  root: PathBuf,
  listing: AssetListing,
  /// Host path of each listed file, as the host spells it.
  files: HashMap<XrayLogicalPath, PathBuf>,
}

impl AssetTree {
  /// Opens the tree at `root`.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory is missing or cannot be listed.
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

  /// Opens the tree at `root` to write into: one with the record `record_name` of an earlier run, or a directory that
  /// is empty or does not exist yet.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory has files but no such record, since a run would mix its files with them, or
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

  /// Refuses a source and destination where one contains the other, since the run would read its own output.
  ///
  /// # Errors
  ///
  /// Returns an error naming the two when one is inside the other.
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

  /// Lists the tree's files, ordered by path.
  pub(crate) fn list_files(&self) -> Vec<&XrayLogicalPath> {
    self.listing.assets.iter().map(XrayAsset::get_logical_path).collect()
  }

  /// Returns the refusal of an ambiguous file, as [`AssetListing::find_ambiguity`] does.
  pub(crate) fn find_ambiguity(&self, path: &XrayLogicalPath) -> Option<&AssetRefusal> {
    self.listing.find_ambiguity(path)
  }

  /// Finds the first file of the tree that prevents keeping the gamedata file at `asset` as it is: one of its sources,
  /// the scene of the level it is the main file of, or a file in a directory with its name.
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

  /// Finds the host path of the file at `path`.
  pub(crate) fn find(&self, path: &XrayLogicalPath) -> Option<&Path> {
    self.files.get(path).map(PathBuf::as_path)
  }

  /// Reads the file at `path`; `None` when the tree does not have it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read.
  pub(crate) fn read(&self, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    self
      .find(path)
      .map(|file| {
        xrf_fs::read(file)
          .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(file)), error.kind()))
      })
      .transpose()
  }

  /// Deletes the file at `path`, and each parent directory that this leaves empty, up to the root. Does nothing when
  /// the tree does not have the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be deleted.
  pub(crate) fn remove(&self, path: &XrayLogicalPath) -> XrfResult {
    let Some(file) = self.find(path) else {
      return Ok(());
    };

    xrf_fs::remove_file(file)
      .map_err(|error| XrfError::io(format!("{} was not deleted: {error}", format_path(file)), error.kind()))?;

    let mut directory: Option<&Path> = file.parent();

    // Removing a directory that is not empty fails, which ends the walk. The root and its parents are never tried.
    while let Some(parent) = directory
      .filter(|parent| parent.starts_with(&self.root) && *parent != self.root && xrf_fs::remove_dir(parent).is_ok())
    {
      directory = parent.parent();
    }

    Ok(())
  }

  /// Reads the file at `path`, which must be one of [`Self::list_files`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or the tree does not have it.
  pub(crate) fn read_listed(&self, path: &XrayLogicalPath) -> XrfResult<Vec<u8>> {
    self
      .read(path)?
      .ok_or_else(|| XrfError::internal(format!("{path} was listed but is not in {}", format_path(&self.root))))
  }
}
