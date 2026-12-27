use std::fmt::{Display, Write};
use std::ptr;

use xrf_text::Markdown;

use crate::documentation::definition_page_section::DefinitionPageSection;
use crate::schema::definition_choice_value::DefinitionChoiceValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;

/// Writes the Markdown page of one kind: a table of fields for the definition and for each part of it.
pub(crate) struct DefinitionPage<'a> {
  kind: &'a DefinitionKindSchema,
  sections: Vec<DefinitionPageSection>,
  /// Word lists already written, each with the path of its section, so a later field taking the same words links there.
  written: Vec<(&'static [DefinitionChoiceValue], String)>,
  text: String,
}

impl<'a> DefinitionPage<'a> {
  /// Most paths a section lists as holding the same fields.
  const NAMED_PATHS: usize = 4;

  pub(crate) fn write(kind: &'a DefinitionKindSchema) -> String {
    let mut page: Self = Self {
      kind,
      sections: DefinitionPageSection::list(kind.schema),
      written: Vec::new(),
      text: String::new(),
    };

    for index in 0..page.sections.len() {
      page.write_section(&page.sections[index].clone());
    }

    page.text
  }

  fn write_section(&mut self, section: &DefinitionPageSection) {
    let kind: &str = self.kind.name;
    let path: &str = section.get_path();
    let help: String = Markdown::escape_prose(section.schema.help);

    if path.is_empty() {
      self.push_line(format_args!("# {kind}\n\n{help}\n"));
      self.push_line(format_args!("```ltx\n[{kind}.<name>]\n```\n"));
    } else {
      self.push_line(format_args!("\n## {path}\n\n{help}\n"));
      self.push_line(format_args!("```ltx\n[{kind}.<name>.{path}]\n```\n"));
    }

    if section.is_record {
      self.push_line("A list of records: each field follows its record's number, as in `1.` and `2.`.\n");
    }

    match section.paths.len() {
      0 | 1 => {}
      2..=Self::NAMED_PATHS => self.push_line(format_args!(
        "The same fields are written under {}.\n",
        Self::join_words(section.paths.iter().map(String::as_str))
      )),
      _ => self.push_line("The same fields are written under every other field that links here.\n"),
    }

    self.push_line("| Field | Takes | Left out | What it is |\n| --- | --- | --- | --- |");

    for field in &section.schema.fields {
      self.push_line(format_args!(
        "| `{}` | {} | {} | {} |",
        field.name,
        Markdown::escape_cell(&self.describe_shape(field)),
        Self::describe_presence(field),
        Markdown::escape_prose_cell(field.help)
      ));
    }

    for field in &section.schema.fields {
      self.write_choices(field, path);
    }
  }

  /// Writes the meaning of each word `field` takes, words of one meaning together, or nothing for a field taking no
  /// words.
  ///
  /// `path` is the path of the section holding the field.
  fn write_choices(&mut self, field: &DefinitionFieldSchema, path: &str) {
    let (DefinitionShape::Value(value) | DefinitionShape::List(value)) = field.shape else {
      return;
    };
    let choices: &'static [DefinitionChoiceValue] = value.get_choices();

    if choices.is_empty() {
      return;
    }

    if let Some((_, written)) = self.written.iter().find(|(written, _)| ptr::eq(*written, choices)) {
      let title: &str = if written.is_empty() { self.kind.name } else { written };
      let line: String = format!(
        "\nThe words of `{}` are under [{title}](#{}).",
        field.name,
        Self::create_anchor(title)
      );

      self.push_line(line);

      return;
    }

    self.written.push((choices, String::from(path)));
    self.push_line(format_args!("\nThe words of `{}`:\n", field.name));

    for (index, choice) in choices.iter().enumerate() {
      if choices[..index].iter().any(|earlier| earlier.help == choice.help) {
        continue;
      }

      let words: Vec<String> = choices[index..]
        .iter()
        .filter(|other| other.help == choice.help)
        .map(|other| format!("`{}`", other.name))
        .collect();

      self.push_line(format_args!(
        "- {}: {}",
        words.join(", "),
        Markdown::escape_prose(choice.help)
      ));
    }
  }

  /// Returns the values `field` takes, with links to parts and to the kinds it refers to.
  fn describe_shape(&self, field: &DefinitionFieldSchema) -> String {
    match field.shape {
      DefinitionShape::Value(value) => Self::describe_value(field, value),
      DefinitionShape::List(value) => format!("list of: {}", Self::describe_value(field, value)),
      DefinitionShape::Part(part) => self.link_section("fields", part()),
      DefinitionShape::Records(record) => self.link_section("records", record()),
    }
  }

  fn describe_value(field: &DefinitionFieldSchema, value: DefinitionValueType) -> String {
    match value {
      DefinitionValueType::Choice(_) => String::from("a word below"),
      DefinitionValueType::Reference(kind) => format!("name of [{kind}]({kind}.md)"),
      _ => field.describe_value(value),
    }
  }

  fn link_section(&self, label: &str, schema: &'static DefinitionSchema) -> String {
    match DefinitionPageSection::find(&self.sections, schema) {
      Some(section) => format!("[{label}](#{})", Self::create_anchor(section.get_path())),
      None => String::from(label),
    }
  }

  /// Returns the anchor of the heading `title`, which drops its dots.
  fn create_anchor(title: &str) -> String {
    title.replace('.', "")
  }

  /// Returns the table text for leaving `field` out.
  fn describe_presence(field: &DefinitionFieldSchema) -> String {
    match field.presence {
      DefinitionPresence::Default(text) => format!("`{text}`"),
      DefinitionPresence::Required if field.is_required() => String::from("**required**"),
      DefinitionPresence::Required => String::from("its defaults"),
      DefinitionPresence::Optional => String::from("none"),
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
