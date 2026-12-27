use xrf_collections::{BTreeMap, BTreeSet};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_key::DefinitionKey;

/// Definition with every layer merged, its fields by their whole paths.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionEntry {
  /// Index in the load order of the layer that declares the definition.
  pub(crate) layer: usize,
  /// Location of the header that declares the definition.
  pub(crate) location: DefinitionLocation,
  pub(crate) fields: BTreeMap<String, DefinitionEntryField>,
}

impl DefinitionEntry {
  /// Returns the fields under `path`, each with the rest of its path: `rate` for `fire.rate` under `fire`.
  pub(crate) fn list_under<'a>(&'a self, path: &str) -> impl Iterator<Item = (&'a str, &'a DefinitionEntryField)> {
    let prefix: String = format!("{path}.");

    self
      .fields
      .range(prefix.clone()..)
      .map_while(move |(path, field)| Some((path.strip_prefix(&prefix)?, field)))
  }

  /// Returns whether anything is written at `path` or under it.
  pub(crate) fn holds(&self, path: &str) -> bool {
    self.fields.contains_key(path) || self.list_under(path).next().is_some()
  }

  /// Returns the numbers of the records in the list at `path`, in order.
  pub(crate) fn list_numbers(&self, path: &str) -> BTreeSet<u32> {
    self
      .list_under(path)
      .filter_map(|(rest, _)| Self::parse_number(rest.split('.').next()?))
      .collect()
  }

  /// Returns the names of the parts in the map at `path`, in order.
  pub(crate) fn list_names(&self, path: &str) -> BTreeSet<&str> {
    self
      .list_under(path)
      .filter_map(|(rest, _)| rest.split('.').next())
      .filter(|name| !Self::is_numbered(name))
      .collect()
  }

  /// Returns the line to report for an issue with `path`: the first field written at or under it, else the header.
  pub(crate) fn locate(&self, path: &str) -> &DefinitionLocation {
    self
      .fields
      .get(path)
      .into_iter()
      .chain(self.list_under(path).map(|(_, field)| field))
      .map(|field| &field.location)
      .min()
      .unwrap_or(&self.location)
  }

  /// Removes the field at `path` and everything under it, and returns whether anything was removed.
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

  /// Checks that every numbered list of this definition, `key`, counts from 1 with no gap.
  ///
  /// A gap usually comes from a record that a patch removed. A record named by a word is left for the kind's schema to
  /// report.
  pub(crate) fn check_lists(&self, key: &DefinitionKey, issues: &mut DefinitionIssues) {
    for list in self.find_lists() {
      let mut names: BTreeMap<&str, &DefinitionLocation> = BTreeMap::new();

      for (rest, field) in self.list_under(list) {
        names
          .entry(rest.split('.').next().unwrap_or_default())
          .and_modify(|location| *location = (*location).min(&field.location))
          .or_insert(&field.location);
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

  /// Returns whether `name` is only digits, as a record's name must be.
  pub(crate) fn is_numbered(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|it| it.is_ascii_digit())
  }

  /// Parses `name` as a record's number, accepting `1` but not `01`.
  fn parse_number(name: &str) -> Option<u32> {
    name.parse().ok().filter(|number: &u32| number.to_string() == name)
  }

  /// Returns the paths that have a child named by digits.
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
