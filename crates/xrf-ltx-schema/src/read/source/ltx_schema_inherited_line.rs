use crate::read::source::ltx_schema_line::LtxSchemaLine;

/// Line of a schema's field, of its own or of a parent.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LtxSchemaInheritedLine<'a> {
  pub(crate) line: &'a LtxSchemaLine,
  /// Whether the field that the line stands below was written anew since, perhaps without the word it is about.
  pub(crate) is_outdated: bool,
}
