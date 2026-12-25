use xrf_collections::{BTreeMap, BTreeSet};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_text::DefinitionText;

/// One definition with every layer merged: its fields by their whole paths.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionEntry {
  /// Which layer declares it, by the layer's place in the load order.
  pub(crate) layer: usize,
  /// The header that declares it.
  pub(crate) location: DefinitionLocation,
  pub(crate) fields: BTreeMap<String, DefinitionText>,
}

impl DefinitionEntry {
  /// Returns the fields under `path` with what each path has past it: `rate` for `fire.rate` under `fire`.
  pub(crate) fn list_under<'a>(&'a self, path: &str) -> impl Iterator<Item = (&'a str, &'a DefinitionText)> {
    let prefix: String = format!("{path}.");

    self
      .fields
      .range(prefix.clone()..)
      .map_while(move |(path, text)| Some((path.strip_prefix(&prefix)?, text)))
  }

  /// Whether anything is written at `path` or under it.
  pub(crate) fn holds(&self, path: &str) -> bool {
    self.fields.contains_key(path) || self.list_under(path).next().is_some()
  }

  /// Returns the numbers the records of the list at `path` are written under, in order.
  pub(crate) fn list_numbers(&self, path: &str) -> BTreeSet<u32> {
    self
      .list_under(path)
      .filter_map(|(rest, _)| Self::parse_number(rest.split('.').next()?))
      .collect()
  }

  /// Returns the line to name for something wrong with `path`: the first field written at or under it, else the header.
  pub(crate) fn locate(&self, path: &str) -> &DefinitionLocation {
    self
      .fields
      .get(path)
      .into_iter()
      .chain(self.list_under(path).map(|(_, text)| text))
      .map(|text| &text.location)
      .min()
      .unwrap_or(&self.location)
  }

  /// Removes the field at `path` and everything under it; `false` where neither is set.
  pub(crate) fn unset(&mut self, path: &str) -> bool {
    let mut removed: Vec<String> = self
      .list_under(path)
      .map(|(rest, _)| format!("{path}.{rest}"))
      .collect();

    if self.fields.contains_key(path) {
      removed.push(String::from(path));
    }

    for path in &removed {
      self.fields.remove(path);
    }

    !removed.is_empty()
  }

  /// Checks that every numbered list of this definition, `key`, counts from 1 with no gap. A gap is most often a
  /// record a patch took out, whose place only its author knows. A record named by a word is for the kind's schema to
  /// tell.
  pub(crate) fn check_lists(&self, key: &DefinitionKey, issues: &mut DefinitionIssues) {
    for list in self.find_lists() {
      let mut names: BTreeMap<&str, &DefinitionLocation> = BTreeMap::new();

      for (rest, text) in self.list_under(list) {
        names
          .entry(rest.split('.').next().unwrap_or_default())
          .and_modify(|location| *location = (*location).min(&text.location))
          .or_insert(&text.location);
      }

      let mut numbers: BTreeMap<u32, &DefinitionLocation> = BTreeMap::new();

      for (name, location) in names {
        match Self::parse_number(name) {
          Some(number) => {
            numbers.insert(number, location);
          }
          None if Self::is_numbered(name) => issues.push(DefinitionIssue::of_field(
            location,
            key,
            &format!("{list}.{name}"),
            format!("'{name}' is no number of a list: write 1, 2, 3"),
          )),
          None => {}
        }
      }

      if let Some((expected, (number, location))) = (1_u32..)
        .zip(&numbers)
        .find(|(expected, (number, _))| expected != *number)
      {
        issues.push(DefinitionIssue::of_field(
          location,
          key,
          &format!("{list}.{number}"),
          format!("the list has no {expected}: number its records from 1 with no gap"),
        ));
      }
    }
  }

  /// Whether `name` is digits alone, as a record's is.
  pub(crate) fn is_numbered(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|it| it.is_ascii_digit())
  }

  /// Reads `name` as a record's number, which is written in one way alone: `1`, never `01`.
  fn parse_number(name: &str) -> Option<u32> {
    name.parse().ok().filter(|number: &u32| number.to_string() == name)
  }

  /// Returns the paths whose children any number names.
  fn find_lists(&self) -> BTreeSet<&str> {
    let mut lists: BTreeSet<&str> = BTreeSet::new();

    for path in self.fields.keys() {
      for (dot, _) in path.match_indices('.') {
        let child: &str = path[dot + 1..].split('.').next().unwrap_or_default();

        if Self::is_numbered(child) {
          lists.insert(&path[..dot]);
        }
      }
    }

    lists
  }
}
