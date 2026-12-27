use std::fmt::{Display, Write};

use xrf_game_wire::{
  GameDefinitionKindDescription, GameDefinitionPartDescription, GameDefinitionVariantsDescription,
  GameFieldDescription, GameFieldShape, GamePartContainer, GameValueDescription, GameWordDescription,
};
use xrf_text::Markdown;

use crate::docs::definition::game_definition_text::GameDefinitionText;
use crate::docs::game_docs_text::GameDocsText;

/// Writes the Markdown page of one kind: a table of fields for the definition and for each part of it.
pub(crate) struct GameDefinitionPage<'a> {
  kind: &'a GameDefinitionKindDescription,
  /// Word lists already written, each with the path of its section, so a later field taking the same words links there.
  written: Vec<(&'a [GameWordDescription], &'a str)>,
  text: String,
}

impl<'a> GameDefinitionPage<'a> {
  /// Most paths a section lists as holding the same fields.
  const NAMED_PATHS: usize = 4;

  pub(crate) fn write(kind: &'a GameDefinitionKindDescription) -> String {
    let mut page: Self = Self {
      kind,
      written: Vec::new(),
      text: String::new(),
    };

    for part in &kind.parts {
      page.write_part(part);
    }

    page.text
  }

  fn write_part(&mut self, part: &'a GameDefinitionPartDescription) {
    let kind: &str = &self.kind.name;
    let path: &'a str = GameDefinitionText::get_name(part);
    let about: String = Markdown::escape_prose(&part.about);

    if path.is_empty() {
      self.push_line(format_args!("# {kind}\n\n{about}\n"));
      self.push_line(format_args!("```ltx\n[{kind}.<name>]\n```\n"));
    } else {
      self.push_line(format_args!("\n## {path}\n\n{about}\n"));
      self.push_line(format_args!("```ltx\n[{kind}.<name>.{path}]\n```\n"));
    }

    match part.container {
      GamePartContainer::Single => {}
      GamePartContainer::List => self.push_line(
        "A list of records: each field follows its record's number, as in `1.` and `2.`, or a record stands on one \
         line, `1 = { ... }`.\n",
      ),
      GamePartContainer::Map => self.push_line(
        "Parts under names of your own: each field follows its part's name, as in `closed.` and `opened.`, or a part \
         stands on one line, `closed = { ... }`.\n",
      ),
    }

    match part.paths.len() {
      0 | 1 => {}
      2..=Self::NAMED_PATHS => self.push_line(format_args!(
        "The same fields are written under {}.\n",
        Self::join_words(part.paths.iter().map(String::as_str))
      )),
      _ => self.push_line("The same fields are written under every other field that links here.\n"),
    }

    self.write_fields(&part.fields, path);

    if let Some(GameDefinitionVariantsDescription { field, variants }) = &part.variants {
      for variant in variants {
        self.push_line(format_args!("\n### {}\n", variant.name));
        self.push_line(format_args!("Beside `{field} = {}`:\n", variant.name));
        self.write_fields(&variant.fields, &variant.name);
      }
    }
  }

  /// Writes the table of `fields`, which stand in the section `path`, then the words they take.
  fn write_fields(&mut self, fields: &'a [GameFieldDescription], path: &'a str) {
    self.push_line("| Field | Takes | Left out | What it is |\n| --- | --- | --- | --- |");

    for field in fields {
      self.push_line(format_args!(
        "| `{}` | {} | {} | {} |",
        field.name,
        Markdown::escape_cell(&Self::describe_shape(&field.shape)),
        Self::describe_absence(field),
        Markdown::escape_prose_cell(&field.about)
      ));
    }

    for field in fields {
      self.write_words(field, path);
    }
  }

  /// Writes the meaning of each word `field` takes, or nothing for a field taking no words.
  ///
  /// `path` is the path of the section holding the field.
  fn write_words(&mut self, field: &'a GameFieldDescription, path: &'a str) {
    let words: &[GameWordDescription] = match field.shape.get_value() {
      Some(value) if !value.words.is_empty() => &value.words,
      _ => return,
    };

    if let Some((_, written)) = self.written.iter().find(|(written, _)| *written == words) {
      let title: &str = if written.is_empty() { &self.kind.name } else { written };
      let line: String = format!(
        "\nThe words of `{}` are under [{title}](#{}).",
        field.name,
        Self::create_anchor(title)
      );

      self.push_line(line);

      return;
    }

    self.written.push((words, path));
    self.text.push_str(&GameDocsText::list_words(&field.name, words));
  }

  /// Returns the values a field of `shape` takes, with links to parts and to the kinds it refers to.
  fn describe_shape(shape: &GameFieldShape) -> String {
    match shape {
      GameFieldShape::Value { value } => Self::describe_value(value),
      GameFieldShape::List { value } => format!("list of: {}", Self::describe_value(value)),
      GameFieldShape::NamedValues { value } => format!("under names of your own: {}", Self::describe_value(value)),
      GameFieldShape::Part { part, .. } => format!("[fields](#{})", Self::create_anchor(part)),
      GameFieldShape::Records { part } => format!("[records](#{})", Self::create_anchor(part)),
      GameFieldShape::Map { part } => format!("[named parts](#{})", Self::create_anchor(part)),
    }
  }

  fn describe_value(value: &GameValueDescription) -> String {
    match &value.reference {
      Some(kind) => format!("name of [{kind}]({kind}.md)"),
      None if GameDefinitionText::is_word(value) => String::from("a word below"),
      None => GameDefinitionText::describe_value(value),
    }
  }

  /// Returns the anchor of the heading `title`, which drops its dots.
  fn create_anchor(title: &str) -> String {
    title.replace('.', "")
  }

  /// Returns the table text for leaving `field` out.
  fn describe_absence(field: &GameFieldDescription) -> String {
    match (&field.default, &field.shape) {
      (Some(text), _) => format!("`{text}`"),
      (None, _) if field.is_required => String::from("**required**"),
      (None, GameFieldShape::Part { is_optional: false, .. }) => String::from("its defaults"),
      (None, _) => String::from("none"),
    }
  }

  /// Returns `words` as inline code, joined as in a sentence.
  fn join_words<'w>(words: impl Iterator<Item = &'w str>) -> String {
    let mut words: Vec<String> = words.map(|word| format!("`{word}`")).collect();
    let last: Option<String> = words.pop();

    match (words.is_empty(), last) {
      (_, None) => String::new(),
      (true, Some(last)) => last,
      (false, Some(last)) => format!("{} and {last}", words.join(", ")),
    }
  }

  fn push_line(&mut self, line: impl Display) {
    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "{line}");
  }
}
