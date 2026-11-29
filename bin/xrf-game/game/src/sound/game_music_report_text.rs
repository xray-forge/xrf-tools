use std::time::Duration;

use xrf_world::WorldSoundMusicReport;

/// How the level's music is said, by the console's `music` and the audio panel alike, so the two cannot drift.
pub(crate) struct GameMusicReportText;

impl GameMusicReportText {
  /// Why there is nothing to say where the level schedules no music.
  pub(crate) const NO_MUSIC: &'static str = "No music: the level schedules none";

  /// `music` a line each: the track playing, how far in and how long it plays, or how long until the next is picked;
  /// then whether a pick by hand or the schedule chose it, of how many tracks.
  pub(crate) fn describe(music: &WorldSoundMusicReport) -> Vec<String> {
    vec![
      match &music.track {
        Some(track) => format!(
          "Track {track} at {} of {}",
          Self::format_minutes(music.position),
          Self::format_minutes(music.length)
        ),
        None => format!("Between tracks: the next picked in {:.0} s", music.wait.as_secs_f32()),
      },
      music.chosen.as_ref().map_or_else(
        || format!("Picked by the schedule from {} tracks", music.tracks.len()),
        |chosen| format!("Chosen by hand: {chosen}, of {} tracks", music.tracks.len()),
      ),
    ]
  }

  /// `length` as a clock shows it, `m:ss`.
  fn format_minutes(length: Duration) -> String {
    let seconds: u64 = length.as_secs();

    format!("{}:{:02}", seconds / 60, seconds % 60)
  }
}
