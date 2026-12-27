use std::fmt::{Display, Write};

use xrf_game_wire::{
  GameDefinitionKindDescription, GameDefinitionPartDescription, GameDefinitionVariantsDescription,
  GameFieldDescription, GameFieldShape, GameValueDescription,
};

use crate::docs::definition::game_definition_text::GameDefinitionText;

/// Writes a definition of one kind with every field it may hold, for a person to copy and fill in.
///
/// A required field is left empty, so the game reports each one not filled in. Any other is a comment at its default.
/// Every field has its whole path under one header, so a line works as soon as it is uncommented.
pub(crate) struct GameDefinitionTemplate<'a> {
  kind: &'a GameDefinitionKindDescription,
  text: String,
  /// Parts already written, each by its name with its path, so a later field holding the same part refers to it.
  written: Vec<(&'a str, String)>,
}

impl<'a> GameDefinitionTemplate<'a> {
  /// Width comments wrap at, in columns.
  const WIDTH: usize = 100;

  pub(crate) fn write(kind: &'a GameDefinitionKindDescription) -> String {
    let mut template: Self = Self {
      kind,
      text: String::new(),
      written: Vec::new(),
    };

    if let Some(definition) = kind.parts.first() {
      template.push_comment(&definition.about);
      template.push_line(format_args!("\n[{0}.my_{0}]", kind.name));
      template.write_fields(definition, "", None);
    }

    template.text
  }

  /// Writes the fields of `part`, at `path`.
  ///
  /// `optional` is the path of the nearest enclosing part that may be left out. Fields required inside it are not
  /// required of the definition.
  fn write_fields(&mut self, part: &'a GameDefinitionPartDescription, path: &str, optional: Option<&str>) {
    for field in &part.fields {
      let path: String = if path.is_empty() {
        field.name.clone()
      } else {
        format!("{path}.{}", field.name)
      };

      self.push_line("");

      match &field.shape {
        GameFieldShape::Value { value } | GameFieldShape::List { value } => {
          self.write_value(field, value, &path, optional);
        }
        GameFieldShape::NamedValues { value } => {
          self.write_value(field, value, &format!("{path}.my_name"), optional);
        }
        GameFieldShape::Part { part, is_optional } => {
          let own: Option<&str> = is_optional.then_some(path.as_str());

          self.push_comment(&format!("--- {path}: {}", field.about));
          self.write_part(part, &path, own.or(optional));
        }
        GameFieldShape::Records { part } => {
          self.push_comment(&format!(
            "--- {path}: {} A list: the next is {path}.2, then {path}.3.",
            field.about
          ));

          let record_path: String = format!("{path}.1");

          self.write_part(part, &record_path, Some(&record_path));
        }
        GameFieldShape::Map { part } => {
          let named_path: String = format!("{path}.my_name");

          self.push_comment(&format!(
            "--- {path}: {} Each stands under a name of your own, as {named_path}.",
            field.about
          ));
          self.write_part(part, &named_path, Some(&named_path));
        }
      }
    }

    if let Some(variants) = &part.variants {
      self.write_variants(variants, path);
    }
  }

  /// Writes the fields of each of `variants` of the part at `path`, all as comments.
  fn write_variants(&mut self, variants: &'a GameDefinitionVariantsDescription, path: &str) {
    for variant in &variants.variants {
      let picked: String = format!("{path}.{} = {}", variants.field, variant.name);

      self.push_line("");
      self.push_comment(&format!("--- Beside {picked}:"));

      for field in &variant.fields {
        if let Some(value) = field.shape.get_value() {
          self.push_line("");
          self.write_value(field, value, &format!("{path}.{}", field.name), Some(&picked));
        }
      }
    }
  }

  /// Writes the part `name` at `path`, or a reference to the same part written earlier.
  fn write_part(&mut self, name: &'a str, path: &str, optional: Option<&str>) {
    let Some(part) = GameDefinitionText::find_part(self.kind, name) else {
      return;
    };
    let written: Option<String> = self
      .written
      .iter()
      .find(|(written, _)| *written == name)
      .map(|(_, path)| path.clone());

    // Fields the definition requires are always written in full; an optional part only lists its required ones.
    if let Some(written) = written
      && (optional.is_some() || !part.fields.iter().any(|field| field.is_required))
    {
      self.push_comment(&format!("Its fields are those of {written}, written {path}.<field>."));
      self.write_needed(part, path);

      return;
    }

    self.written.push((name, String::from(path)));
    self.write_fields(part, path, optional);
  }

  /// Writes the required fields of `part` at `path`, without help, which stands where the part is written.
  fn write_needed(&mut self, part: &GameDefinitionPartDescription, path: &str) {
    for field in part.fields.iter().filter(|field| field.is_required) {
      let path: String = format!("{path}.{}", field.name);

      match &field.shape {
        GameFieldShape::Value { .. } | GameFieldShape::List { .. } => {
          self.push_line(format_args!("; {path} ="));
        }
        GameFieldShape::Part { part, .. } => {
          if let Some(part) = GameDefinitionText::find_part(self.kind, part) {
            self.write_needed(part, &path);
          }
        }
        GameFieldShape::NamedValues { .. } | GameFieldShape::Records { .. } | GameFieldShape::Map { .. } => {}
      }
    }
  }

  fn write_value(
    &mut self,
    field: &GameFieldDescription,
    value: &GameValueDescription,
    path: &str,
    optional: Option<&str>,
  ) {
    let several: &str = match field.shape {
      GameFieldShape::List { .. } => "; several are split by commas",
      GameFieldShape::NamedValues { .. } => "; each stands under a name of your own",
      _ => "",
    };
    let need: String = match (field.is_required, optional) {
      (true, None) => String::from(" Required."),
      (true, Some(optional)) => format!(" Required where {optional} is written."),
      (false, _) => String::new(),
    };

    self.push_comment(&field.about);
    self.push_comment(&format!(
      "Takes {}{several}.{need}",
      GameDefinitionText::describe_value(value)
    ));

    if GameDefinitionText::is_word(value) {
      let words: Vec<&str> = value.words.iter().map(|word| word.name.as_str()).collect();

      self.push_comment(&format!("Words: {}.", words.join(", ")));
    }

    match (&field.default, field.is_required && optional.is_none()) {
      (Some(text), _) => self.push_line(format_args!("; {path} = {text}")),
      (None, true) => self.push_line(format_args!("{path} =")),
      (None, false) => self.push_line(format_args!("; {path} =")),
    }
  }

  /// Writes `text` as comment lines.
  fn push_comment(&mut self, text: &str) {
    let mut line: String = String::from(";");

    for word in text.split_whitespace() {
      if line.len() + 1 + word.len() > Self::WIDTH && line.len() > 1 {
        self.push_line(&line);
        line.truncate(1);
      }

      line.push(' ');
      line.push_str(word);
    }

    self.push_line(&line);
  }

  fn push_line(&mut self, line: impl Display) {
    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "{line}");
  }
}
