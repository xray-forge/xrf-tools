use xrf_ltx_schema::LtxSchema;

/// Schema that a section takes.
#[derive(Clone, Debug)]
pub struct LtxSectionSchema<'a> {
  /// Its name as the section writes it, or `$` and the part of the section's name before the `@`.
  pub name: String,
  /// `None` when no file declares the name.
  pub schema: Option<&'a LtxSchema>,
}
