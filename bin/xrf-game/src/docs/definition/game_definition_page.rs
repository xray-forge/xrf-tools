use xrf_game_wire::{
  GameAvailability, GameDefinitionKindDescription, GameDefinitionPartDescription, GameDefinitionVariantsDescription,
  GameFieldDescription, GameFieldShape, GamePartContainer, GameValueDescription, GameWordDescription,
};

use crate::docs::definition::game_definition_section::GameDefinitionSection;
use crate::docs::definition::game_definition_template::GameDefinitionTemplate;
use crate::docs::definition::game_definition_text::GameDefinitionText;
use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs_text::GameDocsText;

/// Words that an entry of the page lists.
struct ListedWords<'a> {
  words: &'a [GameWordDescription],
  /// Address of the entry.
  id: String,
}

/// Writer of the page of one kind: its template, then an entry for each field of the definition and of its parts.
pub(crate) struct GameDefinitionPage<'a> {
  /// Word lists written so far: a later field that takes the same words links to the earlier entry.
  listed: Vec<ListedWords<'a>>,
  sections: Vec<GameDefinitionSection>,
}

impl<'a> GameDefinitionPage<'a> {
  /// Most paths a section lists as holding the same fields.
  const NAMED_PATHS: usize = 4;

  /// Most words an entry names among what it takes, above the list of them all.
  const NAMED_WORDS: usize = 5;

  pub(crate) fn write(kind: &'a GameDefinitionKindDescription) -> String {
    let mut page: Self = Self {
      listed: Vec::new(),
      sections: Vec::new(),
    };

    for part in &kind.parts {
      page.add_part(part);
    }

    let name: &str = &kind.name;
    let about: &str = kind.parts.first().map_or("", |part| &part.about);
    let indexed: Vec<&GameDocsEntry> = page
      .sections
      .iter()
      .filter(|section| !section.is_variant)
      .flat_map(|section| &section.entries)
      .collect();
    let mut text: String = format!(
      "# `{name}` definitions\n\n{}\n\n```ltx\n[{name}.<name>]\n```\n\n## Template {{#kind-template}}\n\n::: details \
       Every field of the kind\n```ltx\n{}```\n:::\n\n## Fields {{#kind-fields}}\n{}",
      GameDocsText::format_about(about, GameAvailability::Release),
      GameDefinitionTemplate::write(kind),
      GameDocsEntry::write_index("Field", &indexed)
    );

    for section in &page.sections {
      text.push_str(&section.introduction);
      text.extend(section.entries.iter().map(|entry| entry.write(section.level)));
    }

    text
  }

  fn add_part(&mut self, part: &'a GameDefinitionPartDescription) {
    let path: &str = GameDefinitionText::get_name(part);
    // A field of a record or of a named part stands under its number or its name.
    let owner: String = match part.container {
      GamePartContainer::Single => String::from(path),
      GamePartContainer::List => format!("{path}.1"),
      GamePartContainer::Map => format!("{path}.name"),
    };
    let section: GameDefinitionSection = GameDefinitionSection {
      introduction: if path.is_empty() {
        String::new()
      } else {
        Self::write_introduction(part, path)
      },
      level: 3,
      entries: self.create_entries(&part.fields, &owner, &owner),
      is_variant: false,
    };

    self.sections.push(section);

    if let Some(GameDefinitionVariantsDescription { field, variants }) = &part.variants {
      for variant in variants {
        let id: String = format!("{owner}.{}", variant.name);
        let section: GameDefinitionSection = GameDefinitionSection {
          introduction: format!(
            "\n### `{field} = {}` {{#{id}}}\n\nFields beside `{owner}.{field} = {}`.\n",
            variant.name, variant.name
          ),
          level: 4,
          entries: self.create_entries(&variant.fields, &owner, &id),
          is_variant: true,
        };

        self.sections.push(section);
      }
    }
  }

  /// Writes the heading of `part`, at `path`, and what its fields have in common.
  fn write_introduction(part: &GameDefinitionPartDescription, path: &str) -> String {
    let mut text: String = format!(
      "\n## Fields of `{path}` {{#{}}}\n\n{}\n",
      Self::get_section_id(path),
      GameDocsText::format_about(&part.about, GameAvailability::Release)
    );

    match part.container {
      GamePartContainer::Single => {}
      GamePartContainer::List => text.push_str(&format!(
        "\nA list of records numbered from 1. The fields below are those of the first. A record may also stand on one \
         line, as `{path}.1 = {{ ... }}`.\n"
      )),
      GamePartContainer::Map => text.push_str(&format!(
        "\nParts under names of your own, for which `name` stands below. A part may also stand on one line, as \
         `{path}.name = {{ ... }}`.\n"
      )),
    }

    match part.paths.len() {
      0 | 1 => {}
      2..=Self::NAMED_PATHS => text.push_str(&format!(
        "\nThe same fields are written under {}.\n",
        GameDocsText::join_words(part.paths.iter().map(String::as_str))
      )),
      _ => text.push_str("\nThe same fields are written under every other field that links here.\n"),
    }

    text
  }

  /// Creates the entries of `fields`, written under the path `owner` and addressed under `id`.
  fn create_entries(&mut self, fields: &'a [GameFieldDescription], owner: &str, id: &str) -> Vec<GameDocsEntry> {
    let join = |parent: &str, name: &str| -> String {
      if parent.is_empty() {
        String::from(name)
      } else {
        format!("{parent}.{name}")
      }
    };

    fields
      .iter()
      .map(|field| {
        let id: String = join(id, &field.name);
        let words: &'a [GameWordDescription] = field
          .shape
          .get_value()
          .map(|value| value.words.as_slice())
          .unwrap_or_default();
        let written: Option<String> = self
          .listed
          .iter()
          .find(|listed| !words.is_empty() && listed.words == words)
          .map(|listed| listed.id.clone());

        if !words.is_empty() && written.is_none() {
          self.listed.push(ListedWords { words, id: id.clone() });
        }

        GameDocsEntry {
          name: join(owner, &field.name),
          is_required: field.is_required,
          default: Self::describe_absence(field),
          takes: Some(Self::describe_shape(&field.shape, written.as_deref())),
          is_listed: written.is_none()
            && matches!(&field.shape, GameFieldShape::Value { value } if GameDefinitionText::is_word(value)),
          about: GameDocsText::format_about(&field.about, GameAvailability::Release),
          values: if written.is_none() {
            GameDocsText::list_words(words)
          } else {
            String::new()
          },
          id,
          ..GameDocsEntry::default()
        }
      })
      .collect()
  }

  /// Returns the values a field of `shape` takes, with links to parts and to the kinds it refers to.
  ///
  /// `written` is the address of an earlier entry that lists the same words.
  fn describe_shape(shape: &GameFieldShape, written: Option<&str>) -> String {
    match shape {
      GameFieldShape::Value { value } => Self::describe_value(value, written),
      GameFieldShape::List { value } => format!("list of: {}", Self::describe_value(value, written)),
      GameFieldShape::NamedValues { value } => {
        format!("under names of your own: {}", Self::describe_value(value, written))
      }
      GameFieldShape::Part { part, .. } => format!("[fields](#{})", Self::get_section_id(part)),
      GameFieldShape::Records { part } => format!("[records](#{})", Self::get_section_id(part)),
      GameFieldShape::Map { part } => format!("[named parts](#{})", Self::get_section_id(part)),
    }
  }

  fn describe_value(value: &GameValueDescription, written: Option<&str>) -> String {
    if let Some(kind) = &value.reference {
      return format!("name of [`{kind}`](./{kind}.md)");
    }

    if !GameDefinitionText::is_word(value) {
      let text: String = GameDefinitionText::describe_value(value);

      return match written {
        Some(id) => format!("{text}, as in [`{id}`](#{id})"),
        None => text,
      };
    }

    match written {
      Some(id) => format!("a word of [`{id}`](#{id})"),
      None if value.words.len() <= Self::NAMED_WORDS => {
        GameDocsText::format_words(value.words.iter().map(|word| word.name.as_str()))
      }
      None => String::from("a word of its list"),
    }
  }

  /// Returns the address of the section that holds the fields of the part at `path`.
  fn get_section_id(path: &str) -> String {
    format!("{path}-fields")
  }

  /// Describes leaving `field` out, or returns nothing for a required one.
  fn describe_absence(field: &GameFieldDescription) -> Option<String> {
    match (&field.default, &field.shape) {
      (Some(text), _) => Some(format!("`{text}`")),
      (None, _) if field.is_required => None,
      (None, GameFieldShape::Part { is_optional: false, .. }) => Some(String::from("its defaults")),
      (None, _) => Some(String::from("none")),
    }
  }
}
