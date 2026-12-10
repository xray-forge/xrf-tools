use std::fmt::Write;

/// One config file shaped like the real thing: a comment and a parent for each section, and values wide enough to be
/// worth slicing rather than copying.
pub struct SyntheticConfig;

impl SyntheticConfig {
  /// Fields each section holds.
  pub const FIELDS: usize = 12;

  /// The text of a config of `sections` sections, `[sect_00000]` on, each with fields `field_00` on.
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
