use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_fs::format_path;

use crate::mount::{FsgameFile, XrayMountMode, XrayRoot};
use crate::search::XraySearchPlan;

/// Places to read from: an optional asset, then ordered roots.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayRoots {
  /// Host path of an asset whose own X-Ray root and installation are searched first.
  pub asset: Option<PathBuf>,
  /// Roots searched after the asset's own, in this order.
  pub roots: Vec<XrayRoot>,
}

impl XrayRoots {
  /// Creates a set with one root, read as `mode`.
  pub fn one(path: PathBuf, mode: XrayMountMode) -> Self {
    Self {
      asset: None,
      roots: vec![XrayRoot::new(path, mode)],
    }
  }

  /// Creates a set of roots in search order.
  pub fn new(roots: impl IntoIterator<Item = XrayRoot>) -> Self {
    Self {
      asset: None,
      roots: roots.into_iter().collect(),
    }
  }

  /// Creates a root for each of `paths`, in search order, all read as `mode`.
  pub fn from_paths(paths: impl IntoIterator<Item = PathBuf>, mode: XrayMountMode) -> Self {
    Self::new(paths.into_iter().map(|path| XrayRoot::new(path, mode)))
  }

  /// Returns the same roots with `asset` searched first, unless they already name one.
  pub fn centred_on(&self, asset: Option<&Path>) -> Self {
    Self {
      asset: self.asset.clone().or_else(|| asset.map(Path::to_path_buf)),
      roots: self.roots.clone(),
    }
  }

  /// Lists the installations these roots sit in, the asset's first and each once. An installation is the path itself or
  /// its nearest ancestor with an fsgame file.
  pub fn list_installations(&self) -> Vec<PathBuf> {
    let mut installations: Vec<PathBuf> = Vec::new();

    for path in self.asset.iter().chain(self.roots.iter().map(|root| &root.path)) {
      if let Some(installation) = path.ancestors().find(|candidate| FsgameFile::find(candidate).is_some())
        && !installations.iter().any(|known| known == installation)
      {
        installations.push(installation.to_path_buf());
      }
    }

    installations
  }

  /// Returns whether neither an asset nor a root is named.
  pub fn is_empty(&self) -> bool {
    self.asset.is_none() && self.roots.is_empty()
  }

  /// Renders the roots for a log line or an error message.
  pub fn describe(&self) -> String {
    if self.roots.is_empty() {
      return match &self.asset {
        Some(asset) => format_path(asset).to_string(),
        None => String::from("<no roots>"),
      };
    }

    self
      .roots
      .iter()
      .map(|root| format_path(&root.path).to_string())
      .collect::<Vec<String>>()
      .join(", ")
  }

  /// Plans the search: the asset's own root and installation, then each root, labelled by its path.
  ///
  /// # Errors
  ///
  /// Returns an error when a source cannot be planned, such as `Installation` on a path declaring none or an unreadable
  /// fsgame file. A missing root is not an error: its search path is empty and reported as skipped.
  pub fn to_search_plan(&self) -> XrfResult<XraySearchPlan> {
    let mut plan: XraySearchPlan = XraySearchPlan::new();

    if let Some(asset) = &self.asset {
      plan = plan.with_asset(Path::new(asset))?;
    }

    for root in &self.roots {
      plan = plan.with_root_mode(format_path(&root.path).to_string(), &root.path, root.mode)?;
    }

    Ok(plan)
  }
}
