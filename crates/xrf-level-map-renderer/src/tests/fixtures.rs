use xrf_environment::{EnvironmentSection, WeatherKeyframe, WeatherTime};

/// Creates a keyframe at midnight that leaves every key at its default.
pub(crate) fn new_keyframe() -> WeatherKeyframe {
  WeatherKeyframe {
    time: Some(WeatherTime::from_seconds(0)),
    section: EnvironmentSection::new("00:00:00", "environment\\weathers\\fixture.ltx"),
  }
}
