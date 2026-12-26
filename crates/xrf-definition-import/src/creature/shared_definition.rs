use std::fmt::Display;

use crate::import::definition_text::DefinitionText;

/// A definition many creatures may share, as it is written: its fields by part, those at the game's default left out,
/// so sections alike in all of it give equal ones.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct SharedDefinition {
  parts: Vec<(&'static str, Vec<(String, String)>)>,
}

impl SharedDefinition {
  /// Adds `field` of `part`, a part empty for the definition's own fields. The fields of a part stay together, in the
  /// order the parts are first named.
  pub(crate) fn push(&mut self, part: &'static str, field: &str, value: impl Display) {
    let field: (String, String) = (String::from(field), value.to_string());

    match self.parts.iter_mut().find(|(name, _)| *name == part) {
      Some((_, fields)) => fields.push(field),
      None => self.parts.push((part, vec![field])),
    }
  }

  /// Adds `field` of `part` unless `value` is the game's `default`.
  pub(crate) fn push_unless<T: Display + PartialEq>(&mut self, part: &'static str, field: &str, value: T, default: &T) {
    if value != *default {
      self.push(part, field, value);
    }
  }

  /// Writes it to `text` as the definition `header` heads.
  pub(crate) fn write(&self, header: &str, text: &mut DefinitionText) {
    if self.parts.is_empty() {
      text.push_header(header);
    }

    for (index, (part, fields)) in self.parts.iter().enumerate() {
      let path: String = if part.is_empty() {
        String::from(header)
      } else {
        format!("{header}.{part}")
      };

      if index == 0 {
        text.push_header(&path);
      } else {
        text.push_part(&path);
      }

      for (field, value) in fields {
        text.push_field(field, value);
      }
    }
  }
}
