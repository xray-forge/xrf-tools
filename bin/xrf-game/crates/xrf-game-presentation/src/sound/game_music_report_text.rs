use std::time::Duration;

use xrf_world::WorldSoundMusicReport;

/// Text of the level music report, shared by the console's `music` and the audio panel.
pub struct GameMusicReportText;

impl GameMusicReportText {
  /// Text when the level schedules no music.
  pub const NO_MUSIC: &'static str = "No music: the level schedules none";

  /// Returns the lines of `music`.
  ///
  /// They are the playing track with its position and length, or the time until the next pick, then whether a manual
  /// pick or the schedule chose it and the number of tracks.
  pub fn describe(music: &WorldSoundMusicReport) -> Vec<String> {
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

  /// Formats `length` as `m:ss`.
  fn format_minutes(length: Duration) -> String {
    let seconds: u64 = length.as_secs();

    format!("{}:{:02}", seconds / 60, seconds % 60)
  }
}
