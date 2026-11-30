use serde_json::Value;

use crate::game_setting_entry::GameSettingEntry;
use crate::game_setting_kind::GameSettingKind;
use crate::game_settings::GameSettings;

/// What `help <setting>` says of one setting past its value: the kind of value it takes, the words a variant takes, and
/// the bounds a number is held to. Each is asked of the settings themselves, as a value set at the path reads: the kind
/// from the value held there, the words from the refusal of one no variant has, and a bound from what a value past
/// any bound is held to (`GameSettings::with_setting`), so it says what setting a value does and never more.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameSettingDescription {
  /// The kind of value it takes.
  pub kind: GameSettingKind,
  /// The words a variant takes, as the settings file writes them, `none` last for one that may be left unset; empty for
  /// any other kind.
  pub variants: Vec<String>,
  /// The least a number is held to, as the console writes it; none where nothing below the type's own bound is.
  pub lowest: Option<String>,
  /// The most a number is held to, as the console writes it; none where nothing past the type's own bound is.
  pub highest: Option<String>,
}

impl GameSettingDescription {
  /// A word no variant has, set to learn the variants from its refusal.
  const WORD_PROBE: &'static str = "?";

  /// The least and the most a fraction can be set to: `f32`'s own bounds, past which no setting's bound lies.
  const FRACTION_PROBES: [&'static str; 2] = ["-3.4028235e38", "3.4028235e38"];

  /// The least a whole number can be set to where it holds none below zero.
  const WHOLE_LOWEST_PROBE: &'static str = "0";

  /// The most a whole number can be set to, by the widest type first, the first the setting takes asked.
  const WHOLE_HIGHEST_PROBES: [&'static str; 4] = ["18446744073709551615", "4294967295", "65535", "255"];

  /// What the setting at `path` (dotted, in snake case) in `settings` takes; none where the path names no setting.
  pub fn of(settings: &GameSettings, path: &str) -> Option<Self> {
    let tree: Value = serde_json::to_value(settings).ok()?;
    let held: &Value = path.split('.').try_fold(&tree, |node, segment| {
      node.get(GameSettings::format_camel_case(segment))
    })?;
    let numbers = |lowest: &[&str], highest: &[&str], kind: GameSettingKind| Self {
      kind,
      variants: Vec::new(),
      lowest: Self::find_bound(settings, path, lowest),
      highest: Self::find_bound(settings, path, highest),
    };

    Some(match held {
      Value::Bool(_) => Self::of_kind(GameSettingKind::Flag),
      Value::Number(number) if number.is_f64() => numbers(
        &Self::FRACTION_PROBES[..1],
        &Self::FRACTION_PROBES[1..],
        GameSettingKind::Number,
      ),
      Value::Number(_) => numbers(
        &[Self::WHOLE_LOWEST_PROBE],
        &Self::WHOLE_HIGHEST_PROBES,
        GameSettingKind::WholeNumber,
      ),
      Value::Array(_) => Self::of_kind(GameSettingKind::List),
      Value::Object(_) => return None,
      Value::String(_) | Value::Null => Self::of_word(settings, path, held.is_null()),
    })
  }

  /// `help`'s lines for it: its kind, with its words or its bounds where it has them.
  pub fn get_lines(&self) -> Vec<String> {
    let kind: String = match (&self.lowest, &self.highest) {
      _ if self.kind == GameSettingKind::Variant => format!("one of {}", self.variants.join(", ")),
      (Some(lowest), Some(highest)) => format!("{}, held from {lowest} to {highest}", self.kind.describe()),
      (Some(lowest), None) => format!("{}, held to {lowest} at least", self.kind.describe()),
      (None, Some(highest)) => format!("{}, held to {highest} at most", self.kind.describe()),
      (None, None) => String::from(self.kind.describe()),
    };

    vec![kind]
  }

  /// One of `kind` with no words and no bounds.
  fn of_kind(kind: GameSettingKind) -> Self {
    Self {
      kind,
      variants: Vec::new(),
      lowest: None,
      highest: None,
    }
  }

  /// What a setting holding a word or nothing (`is_unset`) takes, by what setting a word no variant has answers: the
  /// variants its refusal lists, any text where it is taken, and nothing known of one unset otherwise.
  fn of_word(settings: &GameSettings, path: &str, is_unset: bool) -> Self {
    match settings.with_setting(path, Self::WORD_PROBE) {
      Ok(_) => Self::of_kind(GameSettingKind::Text),
      Err(reason) if reason.contains("unknown variant") => {
        let mut variants: Vec<String> = Self::read_variants(&reason);

        // An optional variant takes `none` too, which leaves it unset.
        if !variants.iter().any(|variant| variant == GameSettings::UNSET)
          && settings.with_setting(path, GameSettings::UNSET).is_ok()
        {
          variants.push(String::from(GameSettings::UNSET));
        }

        Self {
          variants,
          ..Self::of_kind(GameSettingKind::Variant)
        }
      }
      Err(_) if is_unset => Self::of_kind(GameSettingKind::Unset),
      Err(_) => Self::of_kind(GameSettingKind::Text),
    }
  }

  /// The variants a refusal of an unknown one lists after `expected`, each in backticks, as the settings file writes
  /// them.
  fn read_variants(reason: &str) -> Vec<String> {
    reason
      .split_once("expected")
      .map(|(_, expected)| {
        expected
          .split('`')
          .skip(1)
          .step_by(2)
          .map(GameSettings::format_snake_case)
          .collect()
      })
      .unwrap_or_default()
  }

  /// The bound the setting at `path` is held to past the first of `probes` it takes: what it reads once set to that
  /// probe, none where it reads as the probe, as a number past no bound does, or where it takes none of them.
  fn find_bound(settings: &GameSettings, path: &str, probes: &[&str]) -> Option<String> {
    probes.iter().find_map(|probe| {
      let set: GameSettings = settings.with_setting(path, probe).ok()?;
      let entry: GameSettingEntry = set.get_entries().into_iter().find(|entry| entry.path == path)?;

      Some((!Self::is_same_number(&entry.value, probe)).then_some(entry.value))
    })?
  }

  /// Whether `held` and `probe` are the same number as the settings hold it: a whole one as written, a fraction probe
  /// read back through an `f32`, whose rounding writes it otherwise.
  fn is_same_number(held: &str, probe: &str) -> bool {
    if held == probe || !probe.contains('e') {
      return held == probe;
    }

    held.parse::<f32>().is_ok_and(|held| {
      probe
        .parse::<f32>()
        .is_ok_and(|probe| held.to_bits() == probe.to_bits())
    })
  }
}
