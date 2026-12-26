/// Parameters of a music track in `game.ltx`: `from_hour, to_hour, volume, pause_from_s, pause_to_s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelMusicParameters {
  /// Hours of the day the track plays between.
  pub hours: [i64; 2],
  pub volume: f32,
  /// Shortest and longest pause after the track, in seconds.
  pub pause: [i64; 2],
}

impl Default for LevelMusicParameters {
  fn default() -> Self {
    Self {
      hours: [0, 0],
      volume: 1.0,
      pause: [0, 0],
    }
  }
}

impl LevelMusicParameters {
  /// Scans the parameters as `sscanf(params, "%d,%d,%f,%d,%d", ...)` does.
  ///
  /// Scanning stops at the first value or comma that fails, leaving later values at their defaults, 0 or a volume of 1.
  /// Spaces are skipped only before a number.
  pub(crate) fn scan(parameters: &str) -> Self {
    let mut scanned: Self = Self::default();

    // A failed value and those after it keep their defaults.
    let _ = scanned.scan_values(parameters);

    scanned
  }

  /// Stores each value of `parameters` in turn, stopping at the first that fails to scan.
  fn scan_values(&mut self, parameters: &str) -> Option<()> {
    let mut rest: &str;

    (self.hours[0], rest) = Self::scan_integer(parameters)?;
    (self.hours[1], rest) = Self::scan_integer(rest.strip_prefix(',')?)?;
    (self.volume, rest) = Self::scan_float(rest.strip_prefix(',')?)?;
    (self.pause[0], rest) = Self::scan_integer(rest.strip_prefix(',')?)?;
    (self.pause[1], _) = Self::scan_integer(rest.strip_prefix(',')?)?;

    Some(())
  }

  /// Scans `%d`: leading spaces, a sign, then at least one digit; values past `i64` saturate.
  fn scan_integer(text: &str) -> Option<(i64, &str)> {
    let text: &str = text.trim_start();
    let signed: usize = usize::from(text.starts_with(['+', '-']));
    let digits: usize = text[signed..].bytes().take_while(u8::is_ascii_digit).count();

    if digits == 0 {
      return None;
    }

    let (number, rest) = text.split_at(signed + digits);
    let value: i64 = number
      .parse::<i64>()
      .unwrap_or(if number.starts_with('-') { i64::MIN } else { i64::MAX });

    Some((value, rest))
  }

  /// Scans `%f`: leading spaces, a sign, digits with at most one point, and an optional exponent; or `inf`, `infinity`
  /// or `nan` in any case.
  fn scan_float(text: &str) -> Option<(f32, &str)> {
    let text: &str = text.trim_start();
    let bytes: &[u8] = text.as_bytes();
    let mut end: usize = usize::from(text.starts_with(['+', '-']));

    for word in ["infinity", "inf", "nan"] {
      if text
        .get(end..end + word.len())
        .is_some_and(|it| it.eq_ignore_ascii_case(word))
      {
        let (number, rest) = text.split_at(end + word.len());

        return number.parse::<f32>().ok().map(|value| (value, rest));
      }
    }

    let integer: usize = bytes[end..].iter().take_while(|it| it.is_ascii_digit()).count();

    end += integer;

    let fraction: usize = if bytes.get(end) == Some(&b'.') {
      bytes[end + 1..].iter().take_while(|it| it.is_ascii_digit()).count()
    } else {
      0
    };

    if bytes.get(end) == Some(&b'.') {
      end += 1 + fraction;
    }

    if integer + fraction == 0 {
      return None;
    }

    if matches!(bytes.get(end), Some(b'e' | b'E')) {
      let sign: usize = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
      let exponent: usize = bytes[end + 1 + sign..]
        .iter()
        .take_while(|it| it.is_ascii_digit())
        .count();

      if exponent > 0 {
        end += 1 + sign + exponent;
      }
    }

    let (number, rest) = text.split_at(end);

    number.parse::<f32>().ok().map(|value| (value, rest))
  }
}
