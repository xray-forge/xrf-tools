use std::time::Duration;

use xrf_ltx::Condlist;
use xrf_math::glam::{Vec3, Vec4};

/// Type of a config value, parsed from text as X-Ray does.
pub trait ConfigValue: Sized {
  fn parse(text: &str) -> Result<Self, String>;
}

impl ConfigValue for f32 {
  fn parse(text: &str) -> Result<Self, String> {
    text
      .trim()
      .parse::<Self>()
      .map_err(|_| format!("'{text}' is no number"))
  }
}

impl ConfigValue for u32 {
  /// Parses a non-negative integer. A fraction is truncated as `atoi` does, and a negative number is refused.
  fn parse(text: &str) -> Result<Self, String> {
    let number: f32 = f32::parse(text)?;

    if !(0.0..=Self::MAX as f32).contains(&number) {
      return Err(format!("'{text}' is no whole number from 0"));
    }

    Ok(number as Self)
  }
}

impl ConfigValue for i32 {
  /// Parses a signed integer, such as an item's `slot` of -1 for none, as `atoi` does.
  ///
  /// It takes the leading digits after a sign, so `-1d` is -1 and `2.5` is 2. Text without a leading digit is refused.
  fn parse(text: &str) -> Result<Self, String> {
    let trimmed: &str = text.trim();
    let unsigned: &str = trimmed.strip_prefix(['-', '+']).unwrap_or(trimmed);
    let digits: usize = unsigned.chars().take_while(char::is_ascii_digit).count();

    if digits == 0 {
      return Err(format!("'{text}' is no whole number"));
    }

    trimmed[..trimmed.len() - unsigned.len() + digits]
      .parse::<Self>()
      .map_err(|_| format!("'{text}' is past a whole number's bounds"))
  }
}

impl ConfigValue for bool {
  /// Parses a flag as `CInifile::r_bool` does: `on`, `yes`, `true` or `1`, or their opposites, in any case.
  fn parse(text: &str) -> Result<Self, String> {
    match text.trim().to_ascii_lowercase().as_str() {
      "on" | "yes" | "true" | "1" => Ok(true),
      "off" | "no" | "false" | "0" => Ok(false),
      _ => Err(format!("'{text}' is no flag: write true or false")),
    }
  }
}

impl ConfigValue for String {
  /// Parses trimmed text; empty text is an error.
  fn parse(text: &str) -> Result<Self, String> {
    let text: &str = text.trim();

    if text.is_empty() {
      return Err(Self::from("it is empty"));
    }

    Ok(Self::from(text))
  }
}

impl ConfigValue for Vec3 {
  /// Parses three comma-separated numbers, as `r_fvector3` does.
  fn parse(text: &str) -> Result<Self, String> {
    let numbers: Vec<f32> = text.split(',').map(f32::parse).collect::<Result<_, _>>()?;

    match numbers.as_slice() {
      [x, y, z] => Ok(Self::new(*x, *y, *z)),
      _ => Err(format!("'{text}' is not three numbers")),
    }
  }
}

impl ConfigValue for Vec4 {
  /// Parses four comma-separated numbers, as `r_fvector4` and `r_fcolor` do.
  fn parse(text: &str) -> Result<Self, String> {
    let numbers: Vec<f32> = text.split(',').map(f32::parse).collect::<Result<_, _>>()?;

    match numbers.as_slice() {
      [x, y, z, w] => Ok(Self::new(*x, *y, *z, *w)),
      _ => Err(format!("'{text}' is not four numbers")),
    }
  }
}

impl ConfigValue for Duration {
  /// Parses a time of day `hours:minutes:seconds` as `CALifeTimeManager` reads `start_time`, with hours below 24 and
  /// minutes and seconds below 60.
  fn parse(text: &str) -> Result<Self, String> {
    let parts: Vec<u32> = text
      .trim()
      .split(':')
      .map(|part| part.trim().parse::<u32>())
      .collect::<Result<_, _>>()
      .map_err(|_| format!("'{text}' is no time: write hours:minutes:seconds"))?;

    match parts.as_slice() {
      [hours, minutes, seconds] if *hours < 24 && *minutes < 60 && *seconds < 60 => Ok(Self::from_secs(
        u64::from(*hours) * 3_600 + u64::from(*minutes) * 60 + u64::from(*seconds),
      )),
      _ => Err(format!("'{text}' is no time of day: write hours:minutes:seconds")),
    }
  }
}

impl ConfigValue for Condlist {
  fn parse(text: &str) -> Result<Self, String> {
    // The inherent `parse` of a condlist takes precedence over this trait's.
    Self::parse(text).map_err(|error| format!("'{text}' is no condlist: {error}"))
  }
}
