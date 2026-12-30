use crate::schema::ltx_section_issue::LtxSectionIssue;

/// Outcome of the check of one section that has a schema.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LtxSectionCheck<'a> {
  /// Written fields that the schema describes, in the order of the section.
  pub checked_fields: Vec<&'a str>,
  pub issues: Vec<LtxSectionIssue>,
}
