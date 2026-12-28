use std::fmt::Write;

use xrf_text::Markdown;

use crate::docs::game_docs_text::GameDocsText;

/// Entry of a page for one setting, option, argument or field. Every text but the name is Markdown.
#[derive(Debug, Default)]
pub(crate) struct GameDocsEntry {
  /// Name as a line or a file writes it, which the heading shows as code.
  pub name: String,
  /// Address of the entry on its page.
  pub id: String,
  pub is_required: bool,
  /// Value used when it is left out.
  pub default: Option<String>,
  /// Values it takes.
  pub takes: Option<String>,
  /// Whether `values` lists everything it takes.
  pub is_listed: bool,
  /// Sentences that follow what it takes.
  pub notes: Vec<String>,
  pub about: String,
  /// List of its words with their meanings, or nothing.
  pub values: String,
}

impl GameDocsEntry {
  /// Fewest entries that need an index.
  const LEAST_INDEXED: usize = 8;

  /// Writes the entry under a heading of `level`.
  pub(crate) fn write(&self, level: usize) -> String {
    let mut facts: Vec<String> = Vec::new();

    if self.is_required {
      facts.push(String::from("Required."));
    }

    if let Some(default) = &self.default {
      facts.push(format!("Default: {default}."));
    }

    if let Some(takes) = self.takes.as_ref().filter(|_| !self.is_listed) {
      facts.push(format!("Takes: {takes}."));
    }

    facts.extend(self.notes.iter().cloned());

    let mut text: String = format!("\n{} `{}` {{#{}}}\n", "#".repeat(level), self.name, self.id);

    for paragraph in [&facts.join(" "), &self.about] {
      if !paragraph.is_empty() {
        // Writing to a `String` never fails.
        let _ = write!(text, "\n{paragraph}\n");
      }
    }

    text.push_str(&self.values);

    text
  }

  /// Writes the table that opens a long page, with a link to each of `entries` under the column `title`. Returns
  /// nothing for a page short enough to read without one.
  pub(crate) fn write_index(title: &str, entries: &[&Self]) -> String {
    if entries.len() < Self::LEAST_INDEXED {
      return String::new();
    }

    let mut text: String = format!("\n| {title} | Default | Takes |\n| --- | --- | --- |\n");

    for entry in entries {
      let default: &str = if entry.is_required {
        "required"
      } else {
        entry.default.as_deref().unwrap_or_default()
      };

      // Writing to a `String` never fails.
      let _ = writeln!(
        text,
        "| {} | {} | {} |",
        GameDocsText::format_link(&entry.name, &format!("#{}", entry.id)),
        Markdown::escape_cell(default),
        Markdown::escape_cell(entry.takes.as_deref().unwrap_or_default())
      );
    }

    text
  }
}
