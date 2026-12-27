use xrf_engine_target::XrayEngine;
use xrf_ltx::{LtxProvenance, Section, read_engine_bool, read_engine_floats, scan_engine_float};
use xrf_text::read_engine_integer;

use crate::section::environment_origin::EnvironmentOrigin;
use crate::section::environment_section::EnvironmentSection;
use crate::section::finding::{EnvironmentFinding, EnvironmentRule};
use crate::section::key::{EnvironmentKey, EnvironmentKeyUse, EnvironmentValue, EnvironmentValueKind};

/// Reads the sections of one config against a key table as one engine does, and reports what that engine would refuse
/// or misread.
pub(crate) struct EnvironmentSectionReader<'a> {
  pub engine: XrayEngine,
  /// Name of the section's kind in messages: `Weather`, `Sun`, `Thunderbolt`.
  pub subject: &'static str,
  /// The config the sections are read from, as a logical path.
  pub file: &'a str,
  /// Origin of each key, where the read records it.
  pub provenance: Option<&'a LtxProvenance>,
  pub findings: &'a mut Vec<EnvironmentFinding>,
}

impl<'a> EnvironmentSectionReader<'a> {
  /// Words written for a flag; `r_bool` reads any other as false, which is reported.
  const FLAG_WORDS: [&'static str; 8] = ["on", "yes", "true", "1", "off", "no", "false", "0"];

  pub(crate) fn get_engine(&self) -> XrayEngine {
    self.engine
  }

  pub(crate) fn get_file(&self) -> &'a str {
    self.file
  }

  /// Reads one section: each key of the table as the engine parses it, and the rest as written. Reports each missing
  /// key that the engine always requires.
  pub(crate) fn read<K: EnvironmentKey>(&mut self, name: &str, section: &Section) -> EnvironmentSection<K> {
    let mut read: EnvironmentSection<K> = EnvironmentSection::new(name, self.file);

    for (key_name, raw) in section {
      if let Some(origin) = self.provenance.and_then(|provenance| provenance.get(name, key_name)) {
        read
          .origins
          .insert(key_name.to_owned(), EnvironmentOrigin::from(origin));
      }

      match K::from_name(key_name) {
        Some(key) => {
          let value: EnvironmentValue = self.parse(name, key, raw);

          read.values.insert(key, value);
        }
        None => {
          read.extras.insert(key_name.to_owned(), raw.to_owned());
        }
      }
    }

    for key in K::ALL.iter().copied() {
      if matches!(key.get_use(self.engine), EnvironmentKeyUse::Required(_)) && !read.has(key) {
        self.report_missing(name, key.get_name());
      }
    }

    read
  }

  /// Reports a key the section does not write, where another key makes it required.
  pub(crate) fn require<K: EnvironmentKey>(&mut self, section: &EnvironmentSection<K>, key: K) {
    if !section.has(key) {
      self.report_missing(&section.name, key.get_name());
    }
  }

  /// Reports one finding about a section of this config.
  pub(crate) fn report(&mut self, rule: EnvironmentRule, section: &str, key: Option<&str>, message: String) {
    self.findings.push(EnvironmentFinding {
      file: self.file.to_owned(),
      key: key.map(str::to_owned),
      message,
      rule,
      section: Some(section.to_owned()),
    });
  }

  /// Reports one finding about this config as a whole.
  pub(crate) fn report_file(&mut self, rule: EnvironmentRule, message: String) {
    self.findings.push(EnvironmentFinding {
      file: self.file.to_owned(),
      key: None,
      message,
      rule,
      section: None,
    });
  }

  /// Returns the subject and section as messages name them: `Weather [12:00:00]`.
  pub(crate) fn describe(&self, section: &str) -> String {
    format!("{} [{section}]", self.subject)
  }

  fn report_missing(&mut self, section: &str, key: &str) {
    let message: String = format!("{} is missing required field [{key}]", self.describe(section));

    self.report(EnvironmentRule::Engine, section, Some(key), message);
  }

  fn parse<K: EnvironmentKey>(&mut self, section: &str, key: K, raw: &str) -> EnvironmentValue {
    let value: &str = raw.trim();
    // A key the engine does not read is kept but not checked.
    let is_read: bool = key.get_use(self.engine).is_read();
    let place: (&str, &str) = (section, key.get_name());

    match key.get_kind() {
      EnvironmentValueKind::Number => EnvironmentValue::Number(self.parse_number(place, value, is_read)),
      EnvironmentValueKind::Integer => EnvironmentValue::Integer(self.parse_integer(place, value, is_read)),
      EnvironmentValueKind::Vector { .. } => EnvironmentValue::Vector(self.read_vector(section, key, value)),
      EnvironmentValueKind::Flag => EnvironmentValue::Flag(self.parse_flag(place, value, is_read)),
      EnvironmentValueKind::LowerCaseFlag => EnvironmentValue::Flag(self.parse_lower_case_flag(place, value, is_read)),
      EnvironmentValueKind::Text => EnvironmentValue::Text(value.to_owned()),
      EnvironmentValueKind::List => EnvironmentValue::List(Self::split_list(value)),
    }
  }

  /// Parses a number as `atof` does, and reports text that is not one.
  fn parse_number(&mut self, (section, name): (&str, &str), value: &str, is_read: bool) -> f32 {
    let number: Option<(f32, usize)> = scan_engine_float(value);

    match number {
      _ if !is_read => {}
      None => {
        let message: String = format!(
          "{} has [{name}] = '{value}', which is not a number; the engine reads it as 0",
          self.describe(section)
        );

        self.report(EnvironmentRule::Engine, section, Some(name), message);
      }
      // `atof` stops after the number, so `0.25f` still reads as 0.25: written loosely, not misread.
      Some((read, used)) if used != value.len() => {
        let message: String = format!(
          "{} has [{name}] = '{value}', whose trailing text the engine ignores, reading {read}",
          self.describe(section)
        );

        self.report(EnvironmentRule::Convention, section, Some(name), message);
      }
      Some(_) => {}
    }

    number.map_or(0.0, |(number, _)| number)
  }

  /// Parses a whole number as `atoi` does, and reports text that is not one.
  fn parse_integer(&mut self, (section, name): (&str, &str), value: &str, is_read: bool) -> i32 {
    let integer: i32 = read_engine_integer(value);

    if is_read && value.parse::<i32>().is_err() {
      let message: String = format!(
        "{} has [{name}] = '{value}', which is not a whole number; the engine reads it as {integer}",
        self.describe(section)
      );

      self.report(EnvironmentRule::Engine, section, Some(name), message);
    }

    integer
  }

  /// Parses a flag as `CInifile::r_bool` does, and reports an unknown word, which reads as false.
  fn parse_flag(&mut self, (section, name): (&str, &str), value: &str, is_read: bool) -> bool {
    if is_read && !Self::FLAG_WORDS.iter().any(|word| value.eq_ignore_ascii_case(word)) {
      self.report_false_flag(section, name, value);
    }

    read_engine_bool(value)
  }

  /// Parses a flag as [`Self::parse_flag`] does, but reads a true word with a capital as false, and reports it.
  fn parse_lower_case_flag(&mut self, (section, name): (&str, &str), value: &str, is_read: bool) -> bool {
    let flag: bool = self.parse_flag((section, name), value, is_read);
    let has_capital: bool = value.bytes().any(|byte| byte.is_ascii_uppercase());

    if is_read && flag && has_capital {
      self.report_false_flag(section, name, value);
    }

    flag && !has_capital
  }

  fn report_false_flag(&mut self, section: &str, name: &str, value: &str) {
    let message: String = format!(
      "{} has [{name}] = '{value}', which the engine reads as false",
      self.describe(section)
    );

    self.report(EnvironmentRule::Convention, section, Some(name), message);
  }

  /// Parses a vector as `sscanf` does, and reports missing, malformed or extra components.
  fn read_vector<K: EnvironmentKey>(&mut self, section: &str, key: K, value: &str) -> Vec<f32> {
    let EnvironmentValueKind::Vector { least, most } = key.get_kind() else {
      return Vec::new();
    };
    let components: Vec<f32> = read_engine_floats(value, usize::from(most));

    if !key.get_use(self.engine).is_read() {
      return components;
    }

    let name: &str = key.get_name();
    let written: usize = if value.is_empty() { 0 } else { value.split(',').count() };
    let is_clean: bool = value
      .split(',')
      .take(usize::from(most))
      .all(|token| token.trim().parse::<f32>().is_ok());

    if components.len() < usize::from(least) || !is_clean {
      let message: String = format!(
        "{} has [{name}] = '{value}'; the engine reads {} of {least} components from it and leaves the rest at zero",
        self.describe(section),
        components.len().min(usize::from(least)),
      );

      self.report(EnvironmentRule::Engine, section, Some(name), message);
    } else if written > usize::from(most) {
      let message: String = format!(
        "{} has [{name}] = '{value}' with {written} components; the engine reads the first {most}",
        self.describe(section)
      );

      self.report(EnvironmentRule::Convention, section, Some(name), message);
    }

    components
  }

  /// Splits a list as `_GetItemCount` counts it, each item trimmed as `_GetItem` does.
  ///
  /// Counting stops at the first doubled comma and leaves out an empty last item: `a,` is one item, `a,,b` is `a` and
  /// an empty one, and empty text is none.
  fn split_list(value: &str) -> Vec<String> {
    let mut count: usize = 0;
    let mut rest: &str = value;

    while let Some(comma) = rest.find(',') {
      rest = &rest[comma + 1..];
      count += 1;

      if rest.starts_with(',') {
        break;
      }
    }

    if !rest.is_empty() {
      count += 1;
    }

    value
      .split(',')
      .take(count)
      .map(|item| item.trim().to_owned())
      .collect()
  }
}
