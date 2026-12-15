use std::time::{SystemTime, UNIX_EPOCH};

use xrf_game_save::{SaveHeader, SaveListing};

/// How a listed save is told to a person: the level it stands on, its time of day, its tick and how long ago it was
/// written, or why its front does not read. The console's `saves` and the saves window share it.
pub(crate) struct GameSaveListing;

impl GameSaveListing {
  /// Describes `listing` as one line, its age counted to `now_unix_ms`.
  pub(crate) fn describe(listing: &SaveListing, now_unix_ms: u64) -> String {
    match &listing.summary {
      Ok(summary) => {
        let header: &SaveHeader = &summary.header;
        let minutes: u32 = (header.moment.time_of_day_s.max(0.0) / 60.0) as u32;

        format!(
          "{}, {:02}:{:02}, tick {}, {}",
          header.origin.level.name,
          minutes / 60 % 24,
          minutes % 60,
          header.moment.tick,
          Self::describe_age(now_unix_ms.saturating_sub(header.moment.written_unix_ms))
        )
      }
      Err(error) => format!("does not read: {error}"),
    }
  }

  /// Returns the wall clock now, in milliseconds since the Unix epoch, as saves are stamped and their ages counted.
  pub(crate) fn get_now_unix_ms() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| u64::try_from(since.as_millis()).unwrap_or(u64::MAX))
  }

  /// Describes an age of `age_ms` in its largest whole unit.
  fn describe_age(age_ms: u64) -> String {
    let seconds: u64 = age_ms / 1000;

    match seconds {
      0..60 => format!("{seconds} s ago"),
      60..3600 => format!("{} min ago", seconds / 60),
      3600..86_400 => format!("{} h ago", seconds / 3600),
      _ => format!("{} d ago", seconds / 86_400),
    }
  }
}
