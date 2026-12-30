use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDocument, LtxDocumentSource, LtxFieldOrigin, LtxResolution};
use xrf_ltx_project::{LtxFinding, LtxFindingKind};

use crate::findings::LtxAnchoredFinding;
use crate::structure::{LtxDocumentScan, LtxFileStructure};

/// Places findings on the lines that produced them, for [`crate::LtxRootReader`].
pub(crate) struct LtxFindingAnchor {}

impl LtxFindingAnchor {
  /// Places each finding of a verified root on its line.
  pub(crate) fn read_findings(
    resolution: &LtxResolution,
    source: &dyn LtxDocumentSource,
    findings: &[LtxFinding],
  ) -> XrfResult<Vec<LtxAnchoredFinding>> {
    findings
      .iter()
      .map(|finding| {
        Ok(LtxAnchoredFinding {
          line: Self::find_finding_line(resolution, source, finding)?,
          finding: finding.clone(),
        })
      })
      .collect()
  }

  /// Returns one file's own problems, read from its structure without a resolution: a parse error, an include of a
  /// missing file, or keys above the first section header.
  pub(crate) fn read_file_findings(
    entry: &str,
    source: &dyn LtxDocumentSource,
    structure: &LtxFileStructure,
  ) -> Vec<LtxAnchoredFinding> {
    let mut findings: Vec<LtxAnchoredFinding> = Vec::new();

    if let Some(parse_error) = &structure.parse_error {
      findings.push(Self::file_finding(
        LtxFindingKind::Parse,
        entry,
        structure,
        Some(parse_error.line),
        parse_error.message.clone(),
        None,
      ));
    }

    // Keys above the first header are never loaded: the extended engine drops them, and vanilla dereferences a null
    // section. A config with no section at all is a list, such as `default_controls.ltx`, and raises nothing.
    if !structure.root_entries.is_empty() && !structure.sections.is_empty() {
      findings.push(Self::file_finding(
        LtxFindingKind::RootKeys,
        entry,
        structure,
        structure.root_entries.first().map(|first| first.line),
        format!(
          "{} key(s) written above [{}], where no section holds them",
          structure.root_entries.len(),
          structure.sections.first().map_or("", |section| section.name.as_str())
        ),
        Some(String::from(
          "the extended engine's ini loader drops keys read before the first section header; vanilla X-Ray \
           dereferences a null section",
        )),
      ));
    }

    let directory: &str = Ltx::directory_of(&structure.path);

    for include in &structure.includes {
      let is_missing: bool = include.resolved.is_empty()
        && source
          .is_include_missing(directory, &include.statement)
          .unwrap_or(false);

      if !is_missing {
        continue;
      }

      findings.push(LtxAnchoredFinding {
        finding: LtxFinding::new_missing_include(entry, &structure.path, &include.statement),
        line: Some(include.line),
      });
    }

    findings
  }

  /// Creates a finding about a whole file, at a line its structure holds.
  fn file_finding(
    kind: LtxFindingKind,
    entry: &str,
    structure: &LtxFileStructure,
    line: Option<u32>,
    message: String,
    engine_behaviour: Option<String>,
  ) -> LtxAnchoredFinding {
    LtxAnchoredFinding {
      finding: LtxFinding {
        engine_behaviour,
        entry: String::from(entry),
        field: None,
        file: Some(structure.path.clone()),
        kind,
        message,
        section: None,
      },
      line,
    }
  }

  /// Returns the line a finding marks: the field's for a schema finding, the section's header for any other.
  fn find_finding_line(
    resolution: &LtxResolution,
    source: &dyn LtxDocumentSource,
    finding: &LtxFinding,
  ) -> XrfResult<Option<u32>> {
    let (Some(file), Some(section)) = (&finding.file, &finding.section) else {
      return Ok(None);
    };

    let Some(document) = source.read_document(file)? else {
      return Ok(None);
    };

    Ok(match finding.kind {
      LtxFindingKind::Schema => Self::find_line(resolution, &document, section, finding.field.as_deref()),
      _ => LtxDocumentScan::find_section_header_line(&document, section),
    })
  }

  /// Returns the field's line when the section writes it, or the section's header.
  fn find_line(resolution: &LtxResolution, document: &LtxDocument, section: &str, field: Option<&str>) -> Option<u32> {
    let header: Option<u32> = LtxDocumentScan::find_section_header_line(document, section);

    // An inherited or missing field has no line in this section, so it is marked on the header.
    let Some(field) = field.filter(|field| !Self::is_inherited(resolution, section, field)) else {
      return header;
    };

    LtxDocumentScan::find_section_key_line(document, section, field).or(header)
  }

  /// Returns whether the resolution recorded a field as inherited.
  fn is_inherited(resolution: &LtxResolution, section: &str, field: &str) -> bool {
    resolution
      .get_origin(section, field)
      .is_some_and(LtxFieldOrigin::is_inherited)
  }
}
