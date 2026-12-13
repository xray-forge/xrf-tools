use serde_json::Value;
use xrf_setting_schema::SettingField;

use crate::game_setting_entry::GameSettingEntry;
use crate::game_setting_kind::GameSettingKind;
use crate::game_settings::GameSettings;
use crate::game_settings_group::GameSettingsGroup;

/// Setting details for `help <setting>` beyond its value: kind, variant words and number bounds. A setting its group's
/// schema describes is told as the schema says (`GameSettingsGroup::describe_setting`); one it does not, such as a key
/// binding or the window's size, is probed from the settings themselves (`GameSettings::with_setting`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameSettingDescription {
  /// Value kind.
  pub kind: GameSettingKind,
  /// Variant words as the settings file writes them, `none` last when it may be unset; empty for other kinds.
  pub variants: Vec<String>,
  /// Lower bound as the console writes it; `None` when only the type limits it.
  pub lowest: Option<String>,
  /// Upper bound as the console writes it; `None` when only the type limits it.
  pub highest: Option<String>,
  /// Whether a number may be none, unset, as well.
  pub is_optional: bool,
}

impl GameSettingDescription {
  /// Invalid word whose refusal lists the variants.
  const WORD_PROBE: &'static str = "?";

  /// `f32` extremes, beyond every fraction setting's bounds.
  const FRACTION_PROBES: [&'static str; 2] = ["-3.4028235e38", "3.4028235e38"];

  /// Lowest whole number probe for settings that refuse negatives.
  const WHOLE_LOWEST_PROBE: &'static str = "0";

  /// Highest whole number probes, widest type first; the first accepted is used.
  const WHOLE_HIGHEST_PROBES: [&'static str; 4] = ["18446744073709551615", "4294967295", "65535", "255"];

  /// Describes the setting at dotted snake-case `path` in `settings`; `None` when it names none.
  pub fn of(settings: &GameSettings, path: &str) -> Option<Self> {
    let tree: Value = serde_json::to_value(settings).ok()?;
    let held: &Value = path.split('.').try_fold(&tree, |node, segment| {
      node.get(GameSettings::format_camel_case(segment))
    })?;

    match GameSettingsGroup::describe_setting(path) {
      Some(field) => Some(Self::of_field(field)),
      None => Self::probe(settings, path, held),
    }
  }

  /// Returns `help`'s lines: kind, with variants or bounds when present, and whether none unsets it.
  pub fn get_lines(&self) -> Vec<String> {
    let kind: String = match (&self.lowest, &self.highest) {
      _ if self.kind == GameSettingKind::Variant => format!("one of {}", self.variants.join(", ")),
      (Some(lowest), Some(highest)) => format!("{}, held from {lowest} to {highest}", self.kind.describe()),
      (Some(lowest), None) => format!("{}, held to {lowest} at least", self.kind.describe()),
      (None, Some(highest)) => format!("{}, held to {highest} at most", self.kind.describe()),
      (None, None) => String::from(self.kind.describe()),
    };

    if self.is_optional {
      vec![kind, format!("or {}, which unsets it", GameSettings::UNSET)]
    } else {
      vec![kind]
    }
  }

  /// Describes a setting as its schema describes it, bounds written as the console writes them.
  fn of_field(field: SettingField) -> Self {
    match field {
      SettingField::Flag => Self::of_kind(GameSettingKind::Flag),
      SettingField::Choice { values } => Self {
        variants: values,
        ..Self::of_kind(GameSettingKind::Variant)
      },
      SettingField::List { .. } => Self::of_kind(GameSettingKind::List),
      SettingField::Number(number) => {
        let write = |bound: f32| {
          if number.is_integer {
            format!("{bound}")
          } else {
            GameSettings::format_value(&Value::from(f64::from(bound)))
          }
        };

        Self {
          kind: if number.is_integer {
            GameSettingKind::WholeNumber
          } else {
            GameSettingKind::Number
          },
          variants: Vec::new(),
          lowest: Some(write(number.min)),
          highest: Some(write(number.max)),
          is_optional: number.is_optional,
        }
      }
    }
  }

  /// Describes a setting no schema describes by probing what the settings accept in place of `held`, its value; `None`
  /// for a group.
  fn probe(settings: &GameSettings, path: &str, held: &Value) -> Option<Self> {
    let numbers = |lowest: &[&str], highest: &[&str], kind: GameSettingKind| Self {
      lowest: Self::find_bound(settings, path, lowest),
      highest: Self::find_bound(settings, path, highest),
      ..Self::of_kind(kind)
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

  /// Creates a description of `kind` without variants or bounds.
  fn of_kind(kind: GameSettingKind) -> Self {
    Self {
      kind,
      variants: Vec::new(),
      lowest: None,
      highest: None,
      is_optional: false,
    }
  }

  /// Describes a word or optional (`is_unset`) setting by probing an invalid word: variants from the refusal, any text
  /// when accepted, nothing for an unset one otherwise.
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

  /// Reads the backticked variants a refusal lists after `expected`.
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

  /// Returns the bound of the setting at `path` from the first accepted probe: the value it reads back as. `None` when
  /// it reads back unchanged or accepts no probe.
  fn find_bound(settings: &GameSettings, path: &str, probes: &[&str]) -> Option<String> {
    probes.iter().find_map(|probe| {
      let set: GameSettings = settings.with_setting(path, probe).ok()?;
      let entry: GameSettingEntry = set.get_entries().into_iter().find(|entry| entry.path == path)?;

      Some((!Self::is_same_number(&entry.value, probe)).then_some(entry.value))
    })?
  }

  /// Returns whether `held` equals `probe` as stored: whole numbers as written, fractions via `f32` round-trip.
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
