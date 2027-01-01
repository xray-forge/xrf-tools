use std::borrow::Cow;

use xrf_definition::DefinitionKey;
use xrf_game_config::SectionNames;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;

/// Square table of relations as X-Ray reads it (`CIni_Table`): the number at which each name regards every one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct RelationMatrix {
  /// Names of the definitions, in the order of the config.
  names: Vec<String>,
  /// Name at each place of the config's list, those left out too, as a spawn names one by its place.
  places: Vec<String>,
  /// A row for each name that regards, with a number for each name regarded.
  rows: Vec<Vec<i32>>,
}

impl RelationMatrix {
  /// Key of the names, each followed by the number of its team (`CIni_IdToIndex`).
  const NAMES: &'static str = "communities";

  /// Reads the table of the section `table`, whose rows and columns are the names that the section `list` gives.
  /// Without names it is empty.
  ///
  /// A name that no definition can have, or that is there twice, is noted and left out, and so is its column. A missing
  /// number is 0, as in X-Ray.
  pub(crate) fn read(
    reader: &ConfigReader<'_>,
    list: &str,
    table: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let Some(listed) = reader.find(list).and_then(|section| section.get(Self::NAMES)) else {
      return Self::default();
    };
    let listed: Vec<&str> = Self::split_items(listed).into_iter().step_by(2).collect();
    let section: Option<ConfigSection<'_>> = reader.find(table);
    let mut names: Vec<String> = Vec::new();
    let mut places: Vec<String> = Vec::new();
    let mut columns: Vec<usize> = Vec::new();

    for (column, key) in listed.iter().enumerate() {
      let name: String = SectionNames::get_name(key).into_owned();

      places.push(name.clone());

      if let Err(problem) = DefinitionKey::check_name(&name) {
        notes.push(DefinitionImportNote::of_key(
          list,
          Self::NAMES,
          format!("'{key}' is left out: {problem}"),
        ));
      } else if names.contains(&name) {
        notes.push(DefinitionImportNote::of_key(
          list,
          Self::NAMES,
          format!("'{key}' is there twice, and only the first is imported"),
        ));
      } else {
        names.push(name);
        columns.push(column);
      }
    }

    if section.is_none() {
      notes.push(DefinitionImportNote::of_section(
        table,
        "is missing, so each regards every other at 0",
      ));
    }

    let rows: Vec<Vec<i32>> = columns
      .iter()
      .map(|row| {
        let numbers: Vec<i32> = section.map_or_else(Vec::new, |section| {
          Self::read_row(section, listed[*row], listed.len(), notes)
        });

        columns
          .iter()
          .map(|column| numbers.get(*column).copied().unwrap_or_default())
          .collect()
      })
      .collect();

    Self { names, places, rows }
  }

  /// Returns the numbers of the row `key` of `section`, and notes a row that is missing or has not `count` of them.
  fn read_row(section: ConfigSection<'_>, key: &str, count: usize, notes: &mut Vec<DefinitionImportNote>) -> Vec<i32> {
    let Some(text) = section.get(key) else {
      notes.push(DefinitionImportNote::of_key(
        section.get_name(),
        key,
        "is missing, so it regards every other at 0",
      ));

      return Vec::new();
    };
    let numbers: Vec<i32> = Self::split_items(text)
      .into_iter()
      .map(|item| section.read_i32(key, item))
      .collect();

    if numbers.len() != count {
      notes.push(DefinitionImportNote::of_key(
        section.get_name(),
        key,
        format!(
          "has {} numbers for {count} names, and is imported as X-Ray reads it: by place, and 0 past the last",
          numbers.len()
        ),
      ));
    }

    numbers
  }

  /// Splits the list `text` at its commas. A comma at the end begins no item, as in X-Ray (`_GetItemCount`).
  fn split_items(text: &str) -> Vec<&str> {
    let text: &str = text.trim();

    if text.is_empty() {
      return Vec::new();
    }

    text
      .strip_suffix(',')
      .unwrap_or(text)
      .split(',')
      .map(str::trim)
      .collect()
  }

  pub(crate) fn get_names(&self) -> &[String] {
    &self.names
  }

  /// Finds the definition of the config's `name`, or `None` for one that is not listed or is left out.
  pub(crate) fn find(&self, name: &str) -> Option<&str> {
    let name: Cow<'_, str> = SectionNames::get_name(name);

    self.names.iter().find(|it| **it == name).map(String::as_str)
  }

  /// Finds the definition at `place` of the config's list, as [`Self::find`] does by name.
  pub(crate) fn find_at(&self, place: usize) -> Option<&str> {
    self.find(self.places.get(place)?)
  }

  /// Returns the numbers at which the name at `holder` regards each name.
  pub(crate) fn get_row(&self, holder: usize) -> &[i32] {
    &self.rows[holder]
  }

  /// Iterates over every cell: who regards, who is regarded, and the number.
  pub(crate) fn iter_cells(&self) -> impl Iterator<Item = (&str, &str, i32)> {
    self.names.iter().zip(&self.rows).flat_map(|(holder, row)| {
      self
        .names
        .iter()
        .zip(row)
        .map(|(target, number)| (holder.as_str(), target.as_str(), *number))
    })
  }
}
