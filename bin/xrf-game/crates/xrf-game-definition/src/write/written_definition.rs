use std::fmt::Write;

use xrf_collections::BTreeSet;

use crate::write::written_field::WrittenField;
use crate::write::written_part::WrittenPart;

/// Definition in its written form, without a name, so two that differ only in name are equal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WrittenDefinition {
  kind: &'static str,
  parts: Vec<WrittenPart>,
  issues: Vec<String>,
}

impl WrittenDefinition {
  /// Groups `fields` under their headers, in the order their parts first appear.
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

  /// Returns the reasons the game would refuse the definition, one for each refused field; empty when it reads.
  pub fn get_issues(&self) -> &[String] {
    &self.issues
  }

  /// Returns the header path of a definition called `name`: `weapon.wpn_ak74`.
  pub fn get_header(&self, name: &str) -> String {
    format!("{}.{name}", self.kind)
  }

  /// Appends the definition to the file `text` under `name`, with a blank line before each header except the file's
  /// first.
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
