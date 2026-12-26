use std::fmt::Write;

use xrf_collections::BTreeSet;

use crate::write::written_field::WrittenField;
use crate::write::written_part::WrittenPart;

/// A definition as a file writes it, whatever its name: two alike in everything written are equal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WrittenDefinition {
  kind: &'static str,
  parts: Vec<WrittenPart>,
  issues: Vec<String>,
}

impl WrittenDefinition {
  /// Puts `fields` under their headers, in the order each part is first named.
  pub(crate) fn new(kind: &'static str, fields: &[WrittenField], issues: Vec<String>) -> Self {
    let mut told: BTreeSet<&str> = BTreeSet::new();
    let parts: Vec<WrittenPart> = fields
      .iter()
      .filter(|field| told.insert(&field.part))
      .map(|WrittenField { part, .. }| WrittenPart {
        name: part.clone(),
        lines: fields
          .iter()
          .filter(|field| field.part == *part)
          .map(|WrittenField { name, text, .. }| format!("{name} = {text}"))
          .collect(),
      })
      .collect();

    Self { kind, parts, issues }
  }

  /// Returns why the game would not take what was written, a field at a time; none for a definition it reads.
  pub fn get_issues(&self) -> &[String] {
    &self.issues
  }

  /// Returns the header of a definition of `name`: `weapon.wpn_ak74`.
  pub fn get_header(&self, name: &str) -> String {
    format!("{}.{name}", self.kind)
  }

  /// Adds it to the file `text` as the definition `name`, a blank line before each header but the file's first.
  pub fn write(&self, name: &str, text: &mut String) {
    let header: String = self.get_header(name);

    if self.parts.is_empty() {
      Self::write_header(&header, text);
    }

    for WrittenPart { name: part, lines } in &self.parts {
      if part.is_empty() {
        Self::write_header(&header, text);
      } else {
        Self::write_header(&format!("{header}.{part}"), text);
      }

      for line in lines {
        // Writing to a `String` never fails.
        let _ = writeln!(text, "{line}");
      }
    }
  }

  fn write_header(path: &str, text: &mut String) {
    if !text.is_empty() {
      text.push('\n');
    }

    let _ = writeln!(text, "[{path}]");
  }
}
