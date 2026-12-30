use std::cell::RefCell;

use xrf_error::XrfResult;
use xrf_ltx::{LtxDocumentSource, LtxResolution};
use xrf_ltx_project::LtxFinding;
use xrf_ltx_schema::LtxSchemaSet;

use crate::declaration::{LtxSourceLocation, LtxSourceLocator};
use crate::findings::{LtxAnchoredFinding, LtxFindingAnchor};
use crate::resolved::{LtxResolvedIndex, LtxResolvedReader, LtxResolvedSection};
use crate::schema::{LtxSchemaReportReader, LtxSectionSchemaReport};
use crate::structure::{LtxDeclaredParents, LtxFileStructure, LtxStructureReader};

/// Reads one resolved root: file structure, resolved sections, schema reports, findings and source locations.
///
/// Keep one reader per root rather than one per request: it reads the headers of each declaring config only once.
pub struct LtxRootReader<'a> {
  entry: &'a str,
  dialect: &'a str,
  resolution: &'a LtxResolution,
  source: &'a dyn LtxDocumentSource,
  /// Schemas of the project, or `None` when the caller gave none.
  schemas: Option<&'a LtxSchemaSet>,
  /// Section headers read from declaring configs, cached across calls.
  declared_parents: RefCell<LtxDeclaredParents>,
}

impl<'a> LtxRootReader<'a> {
  /// Creates a reader over one resolved root; `dialect` names the dialect that produced `resolution`.
  pub fn new(
    entry: &'a str,
    dialect: &'a str,
    resolution: &'a LtxResolution,
    source: &'a dyn LtxDocumentSource,
  ) -> Self {
    Self {
      declared_parents: RefCell::new(LtxDeclaredParents::default()),
      dialect,
      entry,
      resolution,
      schemas: None,
      source,
    }
  }

  /// Sets the schemas of the project; without them, a schema that a section names is reported as undeclared.
  pub fn with_schemas(mut self, schemas: &'a LtxSchemaSet) -> Self {
    self.schemas = Some(schemas);

    self
  }

  /// Returns one config as written, judged against this root; `entry_points` are the ones that reach the config.
  ///
  /// A config that does not parse is returned with its parse error.
  ///
  /// # Errors
  ///
  /// Returns an error when the config is out of scope or cannot be read, or when an include cannot be resolved.
  pub fn read_structure(&self, path: &str, entry_points: &[String]) -> XrfResult<LtxFileStructure> {
    LtxStructureReader::read_structure(self.resolution, self.source, path, entry_points)
  }

  /// Returns every section of the root, with its parents, origin and field count.
  ///
  /// # Errors
  ///
  /// Returns an error when a declaring config cannot be read back.
  pub fn read_index(&self) -> XrfResult<LtxResolvedIndex> {
    LtxResolvedReader::read_index(
      self.entry,
      self.dialect,
      self.resolution,
      self.source,
      &mut self.declared_parents.borrow_mut(),
    )
  }

  /// Returns the named sections in the order asked, skipping names the root does not hold.
  ///
  /// # Errors
  ///
  /// Returns an error when a declaring config cannot be read back.
  pub fn read_sections(&self, names: &[&str]) -> XrfResult<Vec<LtxResolvedSection>> {
    LtxResolvedReader::read_sections(
      self.entry,
      self.resolution,
      self.source,
      &mut self.declared_parents.borrow_mut(),
      names,
    )
  }

  /// Returns the line that writes `key`, in an ancestor when it is inherited, or the section's header when there is no
  /// key or nothing writes it.
  ///
  /// `None` means the root does not hold the section. Without recorded origins, every key answers the header.
  ///
  /// # Errors
  ///
  /// Returns an error when the declaring config cannot be read back.
  pub fn find_location(&self, section: &str, key: Option<&str>) -> XrfResult<Option<LtxSourceLocation>> {
    LtxSourceLocator::new(self.entry, self.resolution, self.source).find(section, key)
  }

  /// Returns how a section measures against the schema it takes, judged as verification does, or `None` when the root
  /// does not hold the section. A section that takes no schema returns its plain fields.
  pub fn read_section_schema(&self, section: &str) -> Option<LtxSectionSchemaReport> {
    let none: LtxSchemaSet = LtxSchemaSet::default();

    LtxSchemaReportReader::new(self.resolution, self.schemas.unwrap_or(&none)).read(self.entry, section)
  }

  /// Places the findings of a verified root (`LtxProject::verify_resolved`) on source lines.
  ///
  /// # Errors
  ///
  /// Returns an error when a declaring config cannot be read back.
  pub fn read_findings(&self, findings: &[LtxFinding]) -> XrfResult<Vec<LtxAnchoredFinding>> {
    LtxFindingAnchor::read_findings(self.resolution, self.source, findings)
  }

  /// Returns one file's own problems: a parse error, an include of a missing file or of a schema file, or keys above
  /// the first section header.
  pub fn read_file_findings(&self, structure: &LtxFileStructure) -> Vec<LtxAnchoredFinding> {
    LtxFindingAnchor::read_file_findings(self.entry, self.source, structure)
  }
}
