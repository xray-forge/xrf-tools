use std::fmt::{Arguments, Write};
use std::time::Duration;

/// Convert a duration to whole milliseconds, saturating at `u64::MAX`.
#[inline]
pub fn duration_to_millis(duration: Duration) -> u64 {
  u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// Format a duration the way every surface reports elapsed time, as `@xrf/format`'s `formatDuration` does: `742 ms`,
/// `3.2 s`, `1 m 12 s`, `2 h 30 m`.
///
/// A value is rounded to a unit's precision before the unit is chosen, so `59.96 s` reads `1 m 0 s`, never `60.0 s`,
/// and `119.6 s` reads `2 m 0 s`, never `1 m 60 s`. Halves round up, as JavaScript's `Math.round` does.
pub fn format_duration(duration: Duration) -> String {
  // Rounded from whole seconds and the nanoseconds past them, so no step divides a `u128` and none overflows.
  let seconds: u64 = duration.as_secs();
  let nanos: u64 = u64::from(duration.subsec_nanos());

  // Under 1000 rounded milliseconds the whole seconds are zero.
  if seconds == 0 {
    let milliseconds: u64 = (nanos + 500_000) / 1_000_000;

    if milliseconds < 1000 {
      return format_short(format_args!("{milliseconds} ms"));
    }
  }

  // Under 600 rounded tenths the whole seconds are under a minute.
  if seconds < 60 {
    let tenths: u64 = seconds * 10 + (nanos + 50_000_000) / 100_000_000;

    if tenths < 600 {
      return format_short(format_args!("{}.{} s", tenths / 10, tenths % 10));
    }
  }

  // The half second carries into the seconds' remainder, never into a sum that could pass `u64::MAX`.
  let carry: u64 = u64::from(nanos >= 500_000_000);
  let minutes: u64 = seconds / 60 + (seconds % 60 + carry) / 60;

  if minutes < 60 {
    return format_short(format_args!("{minutes} m {} s", (seconds % 60 + carry) % 60));
  }

  format_short(format_args!("{} h {} m", minutes / 60, minutes % 60))
}

/// Renders a duration label into a buffer sized for it up front: `format!` sizes its buffer from the literal text alone,
/// which here is a few bytes, so a label such as `32 h 36 m` would grow on the way. Every label fits 24 bytes.
fn format_short(arguments: Arguments<'_>) -> String {
  let mut text: String = String::with_capacity(24);

  // Writing to a `String` cannot fail.
  let _ = text.write_fmt(arguments);

  text
}

/// Serialize a `Duration` as whole milliseconds, the workspace wire format for durations.
pub mod duration_ms {
  use std::time::Duration;

  use serde::{Deserialize, Deserializer, Serializer};

  pub fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u64(super::duration_to_millis(*duration))
  }

  pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
    Ok(Duration::from_millis(u64::deserialize(deserializer)?))
  }
}

/// Serialize an optional `Duration` as whole milliseconds, or `null` when it was never measured.
pub mod optional_duration_ms {
  use std::time::Duration;

  use serde::{Deserialize, Deserializer, Serializer};

  #[expect(
    clippy::ref_option,
    reason = "serde's `serialize_with` hands the field over as `&Option<Duration>`"
  )]
  pub fn serialize<S: Serializer>(duration: &Option<Duration>, serializer: S) -> Result<S::Ok, S::Error> {
    match duration {
      Some(duration) => serializer.serialize_some(&super::duration_to_millis(*duration)),
      None => serializer.serialize_none(),
    }
  }

  pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Duration>, D::Error> {
    Ok(Option::<u64>::deserialize(deserializer)?.map(Duration::from_millis))
  }
}

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use serde::{Deserialize, Serialize};

  use crate::duration::{duration_to_millis, format_duration};

  #[test]
  fn test_duration_to_millis() {
    assert_eq!(duration_to_millis(Duration::ZERO), 0);
    assert_eq!(duration_to_millis(Duration::from_millis(742)), 742);
    assert_eq!(duration_to_millis(Duration::from_micros(1500)), 1);
    assert_eq!(duration_to_millis(Duration::MAX), u64::MAX);
  }

  /// The `u128` rounding the formatter used before it rounded from seconds and nanoseconds, kept as the reference.
  fn format_duration_by_nanos(duration: Duration) -> String {
    let nanos: u128 = duration.as_nanos();
    let round = |unit: u128| (nanos + unit / 2) / unit;

    match (round(1_000_000), round(100_000_000), round(1_000_000_000)) {
      (milliseconds, _, _) if milliseconds < 1000 => format!("{milliseconds} ms"),
      (_, tenths, _) if tenths < 600 => format!("{}.{} s", tenths / 10, tenths % 10),
      (_, _, seconds) if seconds / 60 < 60 => format!("{} m {} s", seconds / 60, seconds % 60),
      (_, _, seconds) => format!("{} h {} m", seconds / 3600, seconds / 60 % 60),
    }
  }

  #[test]
  fn test_rounds_as_the_nanosecond_arithmetic_did_at_every_boundary() {
    let boundaries: [u64; 5] = [0, 59, 60, 3599, 3600];
    let nanos: [u32; 8] = [
      0,
      499_999,
      500_000,
      49_999_999,
      50_000_000,
      499_999_999,
      500_000_000,
      999_999_999,
    ];

    for seconds in boundaries.into_iter().chain([u64::MAX - 1, u64::MAX]) {
      for nanos in nanos {
        let duration: Duration = Duration::new(seconds, nanos);

        assert_eq!(
          format_duration(duration),
          format_duration_by_nanos(duration),
          "{duration:?}"
        );
      }
    }

    for milliseconds in (0..200_000).step_by(7) {
      let duration: Duration = Duration::from_micros(milliseconds * 1000 + 499);

      assert_eq!(format_duration(duration), format_duration_by_nanos(duration));
    }
  }

  #[test]
  fn test_serializes_durations_as_millisecond_counts() {
    #[derive(Serialize)]
    struct Measured {
      #[serde(with = "crate::duration::duration_ms")]
      duration: Duration,
      #[serde(with = "crate::duration::optional_duration_ms")]
      optional: Option<Duration>,
    }

    assert_eq!(
      serde_json::to_value(Measured {
        duration: Duration::from_millis(742),
        optional: Some(Duration::from_millis(7)),
      })
      .unwrap(),
      serde_json::json!({ "duration": 742, "optional": 7 })
    );

    assert_eq!(
      serde_json::to_value(Measured {
        duration: Duration::ZERO,
        optional: None,
      })
      .unwrap(),
      serde_json::json!({ "duration": 0, "optional": serde_json::Value::Null })
    );
  }

  #[test]
  fn test_reads_back_a_millisecond_count() {
    #[derive(Debug, Deserialize, PartialEq)]
    struct Measured {
      #[serde(with = "crate::duration::duration_ms")]
      duration: Duration,
      #[serde(with = "crate::duration::optional_duration_ms")]
      optional: Option<Duration>,
    }

    assert_eq!(
      serde_json::from_str::<Measured>(r#"{"duration":742,"optional":null}"#).unwrap(),
      Measured {
        duration: Duration::from_millis(742),
        optional: None,
      }
    );
  }

  // The cases below are `@xrf/format`'s own (`packages/xrf-format/src/duration.test.ts`): both sides render one way.

  #[test]
  fn test_format_duration_keeps_sub_second_runs_in_milliseconds() {
    assert_eq!(format_duration(Duration::ZERO), "0 ms");
    assert_eq!(format_duration(Duration::from_millis(123)), "123 ms");
    assert_eq!(format_duration(Duration::from_millis(999)), "999 ms");
    assert_eq!(format_duration(Duration::from_micros(123_456)), "123 ms");
  }

  #[test]
  fn test_format_duration_switches_to_seconds_with_one_decimal() {
    assert_eq!(format_duration(Duration::from_millis(1000)), "1.0 s");
    assert_eq!(format_duration(Duration::from_millis(3240)), "3.2 s");
    assert_eq!(format_duration(Duration::from_millis(59_400)), "59.4 s");
  }

  #[test]
  fn test_format_duration_switches_to_minutes_and_seconds() {
    assert_eq!(format_duration(Duration::from_secs(60)), "1 m 0 s");
    // 2^64 seconds once the last half second rounds up, as the `u128` arithmetic this replaced wrote it.
    assert_eq!(format_duration(Duration::MAX), "5124095576030431 h 0 m");
    assert_eq!(format_duration(Duration::from_millis(98_431)), "1 m 38 s");
    assert_eq!(format_duration(Duration::from_secs(185)), "3 m 5 s");
    assert_eq!(format_duration(Duration::from_secs(3599)), "59 m 59 s");
  }

  /// Rounded to a unit before the unit is chosen: a value that rounds up carries into the next unit.
  #[test]
  fn test_format_duration_never_reads_a_unit_at_its_own_carry() {
    assert_eq!(format_duration(Duration::from_micros(999_600)), "1.0 s");
    assert_eq!(format_duration(Duration::from_millis(59_960)), "1 m 0 s");
    assert_eq!(format_duration(Duration::from_millis(119_700)), "2 m 0 s");
    assert_eq!(format_duration(Duration::from_millis(3_599_700)), "1 h 0 m");
  }

  #[test]
  fn test_format_duration_drops_the_seconds_past_an_hour() {
    assert_eq!(format_duration(Duration::from_secs(3600)), "1 h 0 m");
    assert_eq!(format_duration(Duration::from_secs(9000)), "2 h 30 m");
    assert_eq!(format_duration(Duration::from_secs(180_000)), "50 h 0 m");
  }

  #[test]
  fn test_format_duration_rounds_a_half_up_and_never_overflows() {
    assert_eq!(format_duration(Duration::from_micros(500)), "1 ms");
    assert_eq!(format_duration(Duration::from_millis(1050)), "1.1 s");
    assert!(format_duration(Duration::MAX).ends_with(" m"));
  }
}
