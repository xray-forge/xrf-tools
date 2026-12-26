use xrf_collections::BTreeMap;
use xrf_ltx::Section;
use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;
use crate::read::config_value::ConfigValue;

/// Typed reader of a config section, which adds an issue with file, section and key for each value that does not read.
///
/// Use [`Self::read`] or [`Self::read_or`] for keys X-Ray reads only when present, which default silently. Use
/// [`Self::require`] or [`Self::require_or`] for keys it always reads, where a missing one is an issue. A value of the
/// wrong type is always an issue.
pub struct ConfigReader<'f, 'i> {
  file: &'f str,
  name: &'f str,
  section: &'f Section,
  issues: &'i mut ConfigIssues,
}

impl<'f, 'i> ConfigReader<'f, 'i> {
  /// Creates a reader of `section`, called `name` in `file`, that adds to `issues`.
  pub(crate) fn new(file: &'f str, name: &'f str, section: &'f Section, issues: &'i mut ConfigIssues) -> Self {
    Self {
      file,
      name,
      section,
      issues,
    }
  }

  /// Returns the section's name.
  pub fn get_name(&self) -> &'f str {
    self.name
  }

  /// Returns whether the section has `key`.
  pub fn has(&self, key: &str) -> bool {
    self.section.get(key).is_some()
  }

  /// Returns the trimmed text of `key`, or `None` when it is missing. Use it for name lists and values that may be
  /// empty.
  pub fn get_text(&self, key: &str) -> Option<&'f str> {
    self.section.get(key).map(str::trim)
  }

  /// Reads `key`, or returns `None` when it is missing, or of the wrong type with an issue.
  pub fn read<T: ConfigValue>(&mut self, key: &str) -> Option<T> {
    let text: &str = self.section.get(key)?;

    match T::parse(text) {
      Ok(value) => Some(value),
      Err(reason) => {
        self.push_key(key, reason);

        None
      }
    }
  }

  /// Reads `key`, or returns `default` when it is missing or of the wrong type.
  pub fn read_or<T: ConfigValue>(&mut self, key: &str, default: T) -> T {
    self.read(key).unwrap_or(default)
  }

  /// Reads `key`, or parses `default` when it is missing, as scripts do for condlists (`spawn_point`, `self`). Returns
  /// `None` with an issue for the wrong type.
  pub fn read_or_parse<T: ConfigValue>(&mut self, key: &str, default: &str) -> Option<T> {
    let text: &str = self.get_text(key).unwrap_or(default);

    match T::parse(text) {
      Ok(value) => Some(value),
      Err(reason) => {
        self.push_key(key, reason);

        None
      }
    }
  }

  /// Reads a key that X-Ray requires, or returns `None` with an issue when it is missing or of the wrong type.
  pub fn require<T: ConfigValue>(&mut self, key: &str) -> Option<T> {
    if !self.has(key) {
      self.push_key(key, String::from("is missing"));

      return None;
    }

    self.read(key)
  }

  /// Reads a key that X-Ray requires, or returns `default` with an issue when it is missing or of the wrong type.
  pub fn require_or<T: ConfigValue>(&mut self, key: &str, default: T) -> T {
    self.require(key).unwrap_or(default)
  }

  /// Returns the names in list `key`, or none when it is missing, split as `utils.parse_names` does: runs of letters,
  /// digits, `_`, `-`, `.` and `\`.
  pub fn read_names(&self, key: &str) -> Vec<String> {
    self.section.get(key).map(Self::split_names).unwrap_or_default()
  }

  /// Returns the keys in the order of `CInifile::r_line`: sorted by name, each once.
  pub fn get_keys(&self) -> Vec<&'f str> {
    let mut keys: Vec<&str> = self.section.iter().map(|(key, _)| key).collect();

    keys.sort_unstable();
    keys.dedup();
    keys
  }

  /// Reads every key except those in `except` as a `T`. One of the wrong type is an issue and is skipped.
  pub fn read_all<T: ConfigValue>(&mut self, except: &[&str]) -> BTreeMap<String, T> {
    let mut values: BTreeMap<String, T> = BTreeMap::new();

    for key in self.get_keys() {
      if except.contains(&key) {
        continue;
      }

      if let Some(value) = self.read(key) {
        values.insert(String::from(key), value);
      }
    }

    values
  }

  /// Adds a failure of the whole section.
  pub fn push_issue(&mut self, message: impl Into<String>) {
    self.push(None, message.into(), Severity::Failure);
  }

  /// Adds a failure of `key`: a value the game cannot read or use.
  pub fn push_key(&mut self, key: &str, message: impl Into<String>) {
    self.push(Some(key), message.into(), Severity::Failure);
  }

  /// Adds a warning of `key`: a value that reads but that the game ignores or uses only in part.
  pub fn push_key_warning(&mut self, key: &str, message: impl Into<String>) {
    self.push(Some(key), message.into(), Severity::Warning);
  }

  /// Adds an issue of the section, or of its `key`.
  fn push(&mut self, key: Option<&str>, message: String, severity: Severity) {
    self.issues.push(ConfigIssue {
      file: String::from(self.file),
      section: Some(String::from(self.name)),
      key: key.map(String::from),
      message,
      severity,
    });
  }

  /// Splits `value` into names as [`Self::read_names`] does.
  pub fn split_names(value: &str) -> Vec<String> {
    value
      .split(|character: char| !(character.is_alphanumeric() || matches!(character, '_' | '-' | '.' | '\\')))
      .filter(|name| !name.is_empty())
      .map(String::from)
      .collect()
  }
}
