use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDocument, LtxDocumentSource};
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::inventory::{LtxInventory, LtxInventoryFile, LtxInventoryRole};

/// Configs that `#include` each config, keyed by the included one.
type Includers = HashMap<String, Vec<String>>;

/// Reads a project's configs into an inventory.
pub struct LtxInventoryReader<'a> {
  project: &'a LtxProject,
  source: &'a dyn LtxDocumentSource,
}

impl<'a> LtxInventoryReader<'a> {
  /// Creates a reader over an open project and its document source.
  pub fn new(project: &'a LtxProject, source: &'a dyn LtxDocumentSource) -> Self {
    Self { project, source }
  }

  /// Returns every config of the project, with its role and the mount that supplied it.
  ///
  /// # Errors
  ///
  /// Returns an error when an include cannot be resolved or the mounted files cannot be searched.
  pub fn read(&self) -> XrfResult<LtxInventory> {
    let attachments: HashSet<String> = self.list_attachments();
    let entries: HashSet<&str> = self.project.ltx_file_entries.iter().map(|it| it.as_str()).collect();
    let scheme_files: HashSet<&str> = self.project.ltx_scheme_files.iter().map(|it| it.as_str()).collect();
    let mut includers: Includers = self.list_includers()?;

    let mut files: Vec<LtxInventoryFile> = Vec::with_capacity(self.project.ltx_files.len());
    let search: &XraySearch = self.project.search();

    for path in &self.project.ltx_files {
      let asset: Option<XrayAsset> = search.find(path.as_str())?;

      files.push(LtxInventoryFile {
        included_by: includers.remove(path.as_str()).unwrap_or_default(),
        is_physical: asset.as_ref().is_some_and(|it| it.to_physical_path().is_some()),
        role: Self::role_of(path, &entries, &scheme_files, &attachments),
        source: asset
          .as_ref()
          .map_or_else(|| self.project.root.display().to_string(), XrayAsset::format_container),
        path: String::from(path.as_str()),
      });
    }

    Ok(LtxInventory { files })
  }

  /// Returns a config's role, checking scheme files first, then attachments, then entry points.
  fn role_of(
    path: &XrayLogicalPath,
    entries: &HashSet<&str>,
    scheme_files: &HashSet<&str>,
    attachments: &HashSet<String>,
  ) -> LtxInventoryRole {
    if scheme_files.contains(path.as_str()) {
      return LtxInventoryRole::SchemeFile;
    }

    if attachments.contains(path.as_str()) {
      return LtxInventoryRole::Attachment;
    }

    if entries.contains(path.as_str()) {
      return LtxInventoryRole::EntryPoint;
    }

    LtxInventoryRole::Included
  }

  /// Returns the configs the dialect identified as patches when the project was opened.
  fn list_attachments(&self) -> HashSet<String> {
    self.project.ltx_attachments.iter().cloned().collect()
  }

  /// Returns the include graph reversed: for each config, the configs whose `#include` reaches it.
  ///
  /// Includes of configs outside the project are dropped, and a config that cannot be read contributes none.
  fn list_includers(&self) -> XrfResult<Includers> {
    let held: HashSet<&str> = self.project.ltx_files.iter().map(|it| it.as_str()).collect();
    let mut includers: Includers = HashMap::new();

    for path in &self.project.ltx_files {
      let Ok(Some(document)) = self.source.read_document(path.as_str()) else {
        continue;
      };

      for included in Self::list_included(&document, path.as_str(), self.source)? {
        if !held.contains(included.as_str()) {
          continue;
        }

        includers.entry(included).or_default().push(String::from(path.as_str()));
      }
    }

    Ok(includers)
  }

  /// Returns every config a document's `#include` statements name, with wildcards expanded by the source.
  fn list_included(document: &LtxDocument, path: &str, source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>> {
    let directory: &str = Ltx::directory_of(path);
    let mut included: Vec<String> = Vec::new();

    for statement in document.list_included() {
      included.extend(source.resolve_include(directory, statement)?);
    }

    Ok(included)
  }
}
