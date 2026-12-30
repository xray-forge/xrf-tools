use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_editor_core::TauriResult;
use xrf_ltx::LtxDocumentSource;
use xrf_ltx_inspect::{
  LtxAnchoredFinding, LtxDeclarationQuery, LtxDeclarationReader, LtxDeclarationSearch, LtxFileStructure, LtxFileText,
  LtxResolvedIndex, LtxRootReader, LtxTextReader,
};
use xrf_ltx_project::{LtxEntryVerification, LtxProject};
use xrf_text::XrayEncoding;
use xrf_vfs::XrayLogicalPath;

use crate::project::{ConfigsDeclarationSearch, ConfigsDocument, ConfigsProjectDescriptor, ConfigsResolvedRoot};

/// Opened configs project and its last resolved root.
pub struct ConfigsProject {
  /// Shared, since a restore returns it too and its inventory has thousands of entries on an installation.
  pub descriptor: Arc<ConfigsProjectDescriptor>,
  project: LtxProject,
  /// Last resolved root.
  resolved: Mutex<Option<Arc<ConfigsResolvedRoot>>>,
}

impl ConfigsProject {
  /// Creates the project `descriptor` describes, with nothing resolved yet.
  pub fn new(project: LtxProject, descriptor: Arc<ConfigsProjectDescriptor>) -> Self {
    Self {
      descriptor,
      project,
      resolved: Mutex::new(None),
    }
  }

  /// Returns the description the page lists the project by.
  pub fn describe(&self) -> Arc<ConfigsProjectDescriptor> {
    Arc::clone(&self.descriptor)
  }

  /// Runs `consumer` with a reader over a resolved root that records every field's origin.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry point cannot be resolved, or the error of `consumer`.
  pub fn with_reader<T>(
    &self,
    entry: &XrayLogicalPath,
    consumer: impl FnOnce(&LtxRootReader<'_>, &ConfigsResolvedRoot) -> TauriResult<T>,
  ) -> TauriResult<T> {
    self.with_resolution_reader(entry, true, consumer)
  }

  /// Returns every section of an entry point, by name and with counts, indexed once and kept with the resolved root.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry point cannot be resolved or indexed.
  pub fn index(&self, entry: &XrayLogicalPath) -> TauriResult<Arc<LtxResolvedIndex>> {
    self.with_reader(entry, |reader, resolved| {
      if let Some(index) = resolved.get_index() {
        return Ok(index);
      }

      let index: LtxResolvedIndex = reader
        .read_index()
        .map_err(|error| format!("Cannot index '{}': {error}", resolved.entry.as_str()))?;

      Ok(resolved.hold_index(Arc::new(index)))
    })
  }

  /// Returns the findings of a root, verified once and kept with the resolved root.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry point cannot be resolved or a config cannot be read back.
  pub fn find_findings(&self, entry: &XrayLogicalPath) -> TauriResult<Arc<Vec<LtxAnchoredFinding>>> {
    // A schema finding points at the file that wrote the field, which only a recorded origin names.
    self.with_reader(entry, |reader, resolved| {
      if let Some(held) = resolved.get_findings() {
        return Ok(held);
      }

      let verification: LtxEntryVerification = self.project.verify_resolved(&resolved.entry, &resolved.resolution);

      let findings: Vec<LtxAnchoredFinding> = reader
        .read_findings(&verification.findings)
        .map_err(|error| format!("Cannot anchor the findings of '{}': {error}", resolved.entry.as_str()))?;

      Ok(resolved.hold_findings(Arc::new(findings)))
    })
  }

  /// Finds where the project writes what `query` names, reading documents without resolving them.
  ///
  /// The project's dialect decides whether section names ignore case, overriding `query`.
  ///
  /// # Errors
  ///
  /// Returns an error when a listed config cannot be read; one that does not parse is recorded instead.
  pub fn find_declarations(&self, query: LtxDeclarationQuery) -> TauriResult<ConfigsDeclarationSearch> {
    let query: LtxDeclarationQuery = LtxDeclarationQuery {
      is_section_case_folded: self.project.get_dialect().is_folding_section_names(),
      ..query
    };
    let source = self.project.document_source();

    let search: LtxDeclarationSearch = LtxDeclarationReader::new(&self.descriptor.inventory, &source)
      .search(&query)
      .map_err(|error| format!("Cannot search the project's configs: {error}"))?;

    Ok(ConfigsDeclarationSearch::new(search))
  }

  /// Reads a config for the authored view: its text, its structure and its own findings.
  ///
  /// The structure is judged against the resolution of the config's first entry point.
  ///
  /// # Errors
  ///
  /// Returns an error when the config cannot be read or decoded, or its entry point cannot be resolved.
  pub fn read_document(&self, path: &XrayLogicalPath) -> TauriResult<ConfigsDocument> {
    let bytes: Vec<u8> = self
      .project
      .search()
      .read(path.as_str())
      .map_err(|error| format!("Cannot read '{}': {error}", path.as_str()))?;

    // Configs are strict Windows-1251, loose and archived alike; a lossy decode would show text the file does not
    // contain.
    let contents: String = XrayEncoding::WINDOWS_1251
      .decode(&bytes)
      .map_err(|error| format!("Cannot decode '{}': {error}", path.as_str()))?;

    let text: LtxFileText = LtxTextReader::read(path.as_str(), &contents);

    // An entry point lists itself, so a config nothing includes is judged by its own resolution. A config with several
    // entry points uses the first in project order, which the returned structure names.
    let entry_points: Vec<String> = self.descriptor.inventory.list_entry_points_of(path.as_str());

    let Some(first) = entry_points.first() else {
      // No entry point reaches this config, such as a patch attachment: its text is returned with no resolution to
      // judge it against. A schema file still has the issues found when the schemas were read.
      return Ok(ConfigsDocument {
        findings: self
          .project
          .get_schemas()
          .issues
          .iter()
          .filter(|issue| issue.path == path.as_str())
          .map(LtxAnchoredFinding::from)
          .collect(),
        structure: LtxFileStructure::new_unreached(path.as_str()),
        text,
      });
    };

    let entry: XrayLogicalPath = XrayLogicalPath::new(first)?;

    let (structure, findings): (LtxFileStructure, Vec<LtxAnchoredFinding>) =
      // No origins: a structure needs only the names of the root's sections, and a plain resolution takes 0.5 of the time
      // and 0.5 of the memory of one that records origins.
      self.with_resolution_reader(&entry, false, |reader, _| {
        let structure: LtxFileStructure = reader
          .read_structure(path.as_str(), &entry_points)
          .map_err(|error| format!("Cannot read the structure of '{}': {error}", path.as_str()))?;
        let findings: Vec<LtxAnchoredFinding> = reader.read_file_findings(&structure);

        Ok((structure, findings))
      })?;

    Ok(ConfigsDocument {
      text,
      structure,
      findings,
    })
  }

  /// Runs `consumer` with a reader over a resolved root, recording origins when `is_explaining`.
  fn with_resolution_reader<T>(
    &self,
    entry: &XrayLogicalPath,
    is_explaining: bool,
    consumer: impl FnOnce(&LtxRootReader<'_>, &ConfigsResolvedRoot) -> TauriResult<T>,
  ) -> TauriResult<T> {
    let resolved: Arc<ConfigsResolvedRoot> = self.resolve(entry, is_explaining)?;
    let source = self.project.document_source();

    let reader: LtxRootReader<'_> = LtxRootReader::new(
      resolved.entry.as_str(),
      self.project.get_dialect().get_name(),
      &resolved.resolution,
      &source as &dyn LtxDocumentSource,
    )
    .with_schemas(&self.project.get_schemas().schemas);

    consumer(&reader, &resolved)
  }

  /// Returns the resolved root of an entry point, resolving it unless it is the one held.
  ///
  /// A held root with origins also serves a request without them.
  fn resolve(&self, entry: &XrayLogicalPath, is_explaining: bool) -> TauriResult<Arc<ConfigsResolvedRoot>> {
    if let Some(held) = self.held_resolution().as_ref()
      && held.entry == *entry
      && (held.is_explained || !is_explaining)
    {
      return Ok(Arc::clone(held));
    }

    let resolved: Arc<ConfigsResolvedRoot> = Arc::new(if is_explaining {
      self.project.forget_root(entry);

      ConfigsResolvedRoot::explained(
        entry.clone(),
        self
          .project
          .resolve_explained(entry)
          .map_err(|error| format!("Cannot resolve '{}': {error}", entry.as_str()))?,
      )
    } else {
      ConfigsResolvedRoot::plain(
        entry.clone(),
        self
          .project
          .read_resolution(entry)
          .map_err(|error| format!("Cannot resolve '{}': {error}", entry.as_str()))?,
      )
    });

    *self.held_resolution() = Some(Arc::clone(&resolved));

    Ok(resolved)
  }

  /// Locks the held root; it is only replaced whole, so it is valid even after a panic.
  fn held_resolution(&self) -> MutexGuard<'_, Option<Arc<ConfigsResolvedRoot>>> {
    self.resolved.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
