use serde::Serialize;
use xrf_game_objects::EntityName;

/// Line of a `[spawn]` section: an item made `count` times, each with `probability`
/// (`CSE_ALifeObject::spawn_supplies`). Condition and attachments are not kept.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SupplyItem {
  pub entity: EntityName,
  pub count: u32,
  pub probability: f32,
}

impl SupplyItem {
  const PROBABILITY_KEY: &'static str = "prob=";

  /// Reads the line `key = value`. The count is the first comma item, and the probability follows `prob=`. A
  /// missing or zero value of either counts as 1.
  pub fn of_line(key: &str, value: &str) -> Self {
    let probability: f32 = Self::read_after(value, Self::PROBABILITY_KEY).unwrap_or(0.0);

    Self {
      entity: EntityName::of_section(key),
      count: Self::read_count(value),
      probability: if probability == 0.0 { 1.0 } else { probability },
    }
  }

  /// Returns the count from the first comma item of `value` as C's `atoi` reads it, or 1 for none or zero.
  pub(crate) fn read_count(value: &str) -> u32 {
    let first: &str = value.split(',').next().unwrap_or_default().trim_start();
    let digits: &str = &first[..first
      .find(|letter: char| !letter.is_ascii_digit())
      .unwrap_or(first.len())];

    digits.parse::<u32>().ok().filter(|count| *count > 0).unwrap_or(1)
  }

  /// Returns the number after `key` in `value` as C's `atof` reads it, or `None` without the key.
  pub(crate) fn read_after(value: &str, key: &str) -> Option<f32> {
    let rest: &str = &value[value.find(key)? + key.len()..];
    let end: usize = rest
      .find(|letter: char| !(letter.is_ascii_digit() || letter == '.' || letter == '-'))
      .unwrap_or(rest.len());

    Some(rest[..end].parse::<f32>().unwrap_or(0.0))
  }
}
