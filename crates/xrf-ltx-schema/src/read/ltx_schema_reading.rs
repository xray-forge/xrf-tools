use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::read::ltx_schema_issue::LtxSchemaIssue;

/// Schemas read from files, and what is wrong in the files.
///
/// An issue costs only the line it is in, which then takes any value, so no value is refused for it.
#[derive(Clone, Debug, Default)]
pub struct LtxSchemaReading {
  pub schemas: LtxSchemaSet,
  /// Issues in the order of the files' paths and lines.
  pub issues: Vec<LtxSchemaIssue>,
}
