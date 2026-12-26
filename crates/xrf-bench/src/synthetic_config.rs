use std::fmt::Write;

/// Generated LTX config with a comment and a parent for each section, and values as wide as real ones.
pub struct SyntheticConfig;

impl SyntheticConfig {
  /// Number of fields in each section.
  pub const FIELDS: usize = 12;

  /// Renders a config of `sections` sections, from `[sect_00000]`, each with fields from `field_00`.
  ///
  /// # Panics
  ///
  /// Never: writing to a string does not fail.
  pub fn render(sections: usize) -> String {
    let mut text: String = String::new();

    for section in 0..sections {
      writeln!(text, "; section {section} generated for the benchmark").expect("a string takes text");
      writeln!(text, "[sect_{section:05}]:sect_base").expect("a string takes text");

      for field in 0..Self::FIELDS {
        writeln!(text, "field_{field:02} = value_{section:05}_{field:02}_padding").expect("a string takes text");
      }

      text.push('\n');
    }

    text
  }
}
