use serde::Serialize;
use xray_anm::AnmFile;
use xrf_error::XrfResult;

use crate::describe::animation::ArchiveAnimationChannel;
use crate::describe::source::ArchiveDescribeSource;

/// Description of one object motion.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAnmDescription {
  /// Name the editor saved the motion under, absent for 1,051 of the 1,221 shipped animations.
  pub name: Option<String>,
  pub version: u16,
  pub frame_start: i32,
  pub frame_end: i32,
  /// Number of frames in the range, both ends included, as the engine's `Length` counts them.
  pub frames: u32,
  pub fps: f32,
  /// Duration the engine plays the motion for, in seconds. A camera effect takes its lifetime from it.
  pub duration_seconds: f32,
  /// Number of keys in all channels.
  pub keys: usize,
  /// Time of the last key of any channel in seconds, absent when nothing is keyed.
  pub keyed_seconds: Option<f32>,
  /// One entry per channel, in the engine's channel order for every version of the file.
  pub channels: Vec<ArchiveAnimationChannel>,
}

impl ArchiveAnmDescription {
  /// Reads the object motion of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, has an unsupported version, or does not hold exactly six
  /// envelopes.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    Ok(Self::of(&AnmFile::read_from_bytes(source.read_bytes(name)?)?))
  }

  /// Describes a parsed object motion.
  pub fn of(file: &AnmFile) -> Self {
    let channels: Vec<ArchiveAnimationChannel> = ArchiveAnimationChannel::of_all(file.get_channels());

    Self {
      name: Some(file.name.clone()).filter(|name| !name.is_empty()),
      version: file.version,
      frame_start: file.frame_start,
      frame_end: file.frame_end,
      frames: file.get_frame_count(),
      fps: file.fps,
      duration_seconds: file.get_duration_seconds(),
      keys: file.get_keys_count(),
      keyed_seconds: channels
        .iter()
        .filter_map(|channel| channel.last_seconds)
        .reduce(f32::max),
      channels,
    }
  }
}

#[cfg(test)]
mod tests {
  use xray_animation_envelope::{AnimationEnvelope, AnimationKey};
  use xray_anm::{AnmChannel, AnmFile};

  use super::ArchiveAnmDescription;

  fn key(value: f32, time: f32) -> AnimationKey {
    AnimationKey {
      value,
      time,
      ..AnimationKey::default()
    }
  }

  fn animation(frame_start: i32, frame_end: i32, keys: Vec<AnimationKey>) -> AnmFile {
    let mut channels: [AnimationEnvelope; 6] = Default::default();

    channels[AnmChannel::PositionX.get_index()].keys = keys;

    AnmFile {
      name: String::new(),
      frame_start,
      frame_end,
      fps: 30.0,
      version: AnmFile::CURRENT_VERSION,
      channels,
    }
  }

  #[test]
  fn an_animation_is_as_long_as_the_engine_would_play_it() {
    let described: ArchiveAnmDescription = ArchiveAnmDescription::of(&animation(0, 59, vec![key(0.0, 0.0)]));

    assert_eq!(described.frames, 60);
    assert_eq!(described.duration_seconds, 2.0);
    assert_eq!(described.channels.len(), AnmChannel::ALL.len());
    assert_eq!(described.channels[3].name, "rotation heading");
  }

  #[test]
  fn an_animation_saved_under_no_name_carries_none_rather_than_an_empty_one() {
    assert_eq!(ArchiveAnmDescription::of(&animation(0, 59, Vec::new())).name, None);

    let mut named: AnmFile = animation(0, 59, Vec::new());

    named.name = String::from("camera_shake");

    assert_eq!(
      ArchiveAnmDescription::of(&named).name,
      Some(String::from("camera_shake"))
    );
  }

  #[test]
  fn the_keyed_reach_is_the_furthest_key_of_any_channel() {
    // `camera_effects\earthquake_00.anm`: its keys run to 9.967 s, but its range declares 4.
    let described: ArchiveAnmDescription =
      ArchiveAnmDescription::of(&animation(0, 119, vec![key(0.0, 0.0), key(1.0, 9.967)]));

    assert_eq!(described.duration_seconds, 4.0);
    assert_eq!(described.keyed_seconds, Some(9.967));
    assert_eq!(described.keys, 2);
  }

  #[test]
  fn an_animation_keyed_on_nothing_reaches_nowhere() {
    let described: ArchiveAnmDescription = ArchiveAnmDescription::of(&animation(0, 59, Vec::new()));

    assert_eq!(described.keys, 0);
    assert_eq!(described.keyed_seconds, None);
  }
}
