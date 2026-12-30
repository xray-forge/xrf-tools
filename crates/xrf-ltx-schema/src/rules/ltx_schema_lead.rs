/// Declaration that leads to another schema.
pub(crate) struct LtxSchemaLead<'a> {
  pub(crate) declaration: &'a str,
  /// Word of the field's mapping that leads there, `None` when the declaration itself does.
  pub(crate) word: Option<&'a str>,
  /// Name of the schema it leads to.
  pub(crate) target: &'a str,
}
