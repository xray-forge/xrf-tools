use xrf_collections::BTreeMap;
use xrf_ltx::Section;
use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;
use crate::read::config_value::ConfigValue;

/// Typed reader of one config section; each unreadable key becomes an issue naming file, section and key. Keys X-Ray
/// reads only when present use [`Self::read`] or [`Self::read_or`] and default silently; keys it reads unconditionally
/// use [`Self::require`] or [`Self::require_or`], where missing is an issue. Wrongly typed values are always issues,
/// and the game continues with the default.
pub struct ConfigReader<'f, 'i> {
  file: &'f str,
  name: &'f str,
  section: &'f Section,
  issues: &'i mut ConfigIssues,
}

impl<'f, 'i> ConfigReader<'f, 'i> {
  /// Creates a reader of `section`, named `name` in `file`, collecting into `issues`.
  pub(crate) fn new(file: &'f str, name: &'f str, section: &'f Section, issues: &'i mut ConfigIssues) -> Self {
    Self {
      file,
      name,
      section,
      issues,
    }
  }

  /// Returns the section name.
  pub fn get_name(&self) -> &'f str {
    self.name
  }

  /// Returns whether the section holds `key`.
  pub fn has(&self, key: &str) -> bool {
    self.section.get(key).is_some()
  }

  /// Returns `key`'s trimmed text, for name lists or possibly empty values; `None` when missing.
  pub fn get_text(&self, key: &str) -> Option<&'f str> {
    self.section.get(key).map(str::trim)
  }

  /// Reads `key`; `None` when missing or, as an issue, mistyped.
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

  /// Reads `key`, or `default` when missing or mistyped.
  pub fn read_or<T: ConfigValue>(&mut self, key: &str, default: T) -> T {
    self.read(key).unwrap_or(default)
  }

  /// Reads `key`, parsing `default` when missing, as scripts default condlists (`spawn_point`, `self`); `None` with an
  /// issue when mistyped.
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

  /// Reads a key X-Ray requires; `None` with an issue when missing.
  pub fn require<T: ConfigValue>(&mut self, key: &str) -> Option<T> {
    if !self.has(key) {
      self.push_key(key, String::from("is missing"));

      return None;
    }

    self.read(key)
  }

  /// Reads a key X-Ray requires, or `default` when missing or mistyped.
  pub fn require_or<T: ConfigValue>(&mut self, key: &str, default: T) -> T {
    self.require(key).unwrap_or(default)
  }

  /// Returns the names in list `key` as `utils.parse_names` splits them: runs of letters, digits, `_`, `-`, `.` and
  /// `\`; empty when missing.
  pub fn read_names(&self, key: &str) -> Vec<String> {
    self.section.get(key).map(Self::split_names).unwrap_or_default()
  }

  /// Returns keys in `CInifile::r_line` order: sorted by name, each once.
  pub fn get_keys(&self) -> Vec<&'f str> {
    let mut keys: Vec<&str> = self.section.iter().map(|(key, _)| key).collect();

    keys.sort_unstable();
    keys.dedup();
    keys
  }

  /// Reads every key except `except` as `T`; mistyped ones are issues and skipped.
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

  /// Records a failure of the whole section.
  pub fn push_issue(&mut self, message: impl Into<String>) {
    self.push(None, message.into(), Severity::Failure);
  }

  /// Records a failure of `key`: a value the game cannot read or use.
  pub fn push_key(&mut self, key: &str, message: impl Into<String>) {
    self.push(Some(key), message.into(), Severity::Failure);
  }

  /// Records a warning of `key`: a value that reads, and that the game does nothing or less with.
  pub fn push_key_warning(&mut self, key: &str, message: impl Into<String>) {
    self.push(Some(key), message.into(), Severity::Warning);
  }

  /// Records an issue of the section, or of its `key`.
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
