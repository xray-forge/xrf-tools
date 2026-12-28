use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use xrf_bytes::LittleEndian;
use xrf_error::{XrfError, XrfResult};

use crate::parameters::xray_sound_comment_version::XraySoundCommentVersion;
use crate::parameters::xray_sound_game_type::XraySoundGameType;

/// Parameters of a sound as a source in the world, `SoundSourceInfo` (`xrSound/SoundRender_Source.h`), which the SDK's
/// sound editor edits as `ESoundThumbnail`. The default is what the engine uses for a sound that carries none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySoundParameters {
  /// Distance within which the sound plays at full volume, in metres.
  pub min_distance: f32,
  /// Distance past which the sound is not heard, in metres.
  pub max_distance: f32,
  /// Volume before distance is applied, where 1 is as recorded.
  pub base_volume: f32,
  pub game_type: XraySoundGameType,
  /// Distance past which the AI does not hear the sound, in metres.
  pub max_ai_distance: f32,
}

impl XraySoundParameters {
  /// Smallest maximum distance and maximum AI distance `CSoundRender_Source::LoadWave` accepts, in metres.
  pub const MINIMUM_MAX_DISTANCE: f32 = 0.1;

  /// Minimum distances the SDK's sound editor accepts, `ESoundThumbnail::FillProp`.
  pub const MIN_DISTANCE_RANGE: RangeInclusive<f32> = 0.01..=1000.0;

  /// Maximum distances the SDK's sound editor accepts. The maximum AI distance also stays within the maximum distance.
  pub const MAX_DISTANCE_RANGE: RangeInclusive<f32> = Self::MINIMUM_MAX_DISTANCE..=1000.0;

  /// Base volumes the SDK's sound editor accepts.
  pub const BASE_VOLUME_RANGE: RangeInclusive<f32> = 0.0..=2.0;

  /// Reads the parameter block of the first comment as `CSoundRender_Source::LoadWave` does, or returns `None` when
  /// [`XraySoundCommentVersion::read`] finds no version.
  ///
  /// Version 1 stores no base volume, which reads as 1. Versions 1 and 2 store no maximum AI distance, which reads as
  /// the maximum distance.
  pub(crate) fn read(comment: &[u8]) -> XrfResult<Option<(XraySoundCommentVersion, Self)>> {
    let Some(version) = XraySoundCommentVersion::read(comment) else {
      return Ok(None);
    };
    let mut fields: &[u8] = &comment[XraySoundCommentVersion::SIZE..];
    let mut take = |field: &str| -> XrfResult<&[u8]> {
      fields
        .split_off(..size_of::<u32>())
        .ok_or_else(|| XrfError::invalid(format!("X-Ray sound comment ends before {field}")))
    };

    let min_distance: f32 = LittleEndian::read_f32(take("minimum distance")?);
    let max_distance: f32 = LittleEndian::read_f32(take("maximum distance")?);
    let base_volume: f32 = match version {
      XraySoundCommentVersion::V1 => 1.0,
      XraySoundCommentVersion::V2 | XraySoundCommentVersion::V3 => LittleEndian::read_f32(take("base volume")?),
    };
    let game_type: XraySoundGameType = XraySoundGameType::from(LittleEndian::read_u32(take("game type")?));
    let max_ai_distance: f32 = match version {
      XraySoundCommentVersion::V1 | XraySoundCommentVersion::V2 => max_distance,
      XraySoundCommentVersion::V3 => LittleEndian::read_f32(take("maximum AI distance")?),
    };
    let parameters: Self = Self {
      min_distance,
      max_distance,
      base_volume,
      game_type,
      max_ai_distance,
    };

    parameters.validate()?;

    Ok(Some((version, parameters)))
  }

  /// Returns the version 3 parameter block, the comment `CSoundManager::MakeGameSound` writes.
  ///
  /// # Errors
  ///
  /// Returns an error for parameters [`Self::validate`] refuses.
  pub fn write(&self) -> XrfResult<Vec<u8>> {
    self.validate()?;

    let mut comment: Vec<u8> = Vec::with_capacity(24);

    comment.extend_from_slice(&XraySoundCommentVersion::CURRENT.get_code().to_le_bytes());
    comment.extend_from_slice(&self.min_distance.to_le_bytes());
    comment.extend_from_slice(&self.max_distance.to_le_bytes());
    comment.extend_from_slice(&self.base_volume.to_le_bytes());
    comment.extend_from_slice(&u32::from(self.game_type).to_le_bytes());
    comment.extend_from_slice(&self.max_ai_distance.to_le_bytes());

    Ok(comment)
  }

  /// Checks that the engine would load a sound with these parameters.
  ///
  /// # Errors
  ///
  /// Returns an error for a non-finite parameter, or a maximum or maximum AI distance below
  /// [`Self::MINIMUM_MAX_DISTANCE`].
  pub fn validate(&self) -> XrfResult {
    match self.get_defect() {
      Some(defect) => Err(XrfError::invalid(defect)),
      None => Ok(()),
    }
  }

  /// Clamps every parameter to the ranges of the SDK's sound editor, and the maximum AI distance to the maximum
  /// distance as `ESoundThumbnail::OnMaxDistChange` does.
  pub fn clamp(&mut self) {
    self.min_distance = Self::clamp_value(self.min_distance, &Self::MIN_DISTANCE_RANGE);
    self.max_distance = Self::clamp_value(self.max_distance, &Self::MAX_DISTANCE_RANGE);
    self.base_volume = Self::clamp_value(self.base_volume, &Self::BASE_VOLUME_RANGE);
    self.max_ai_distance = Self::clamp_value(
      self.max_ai_distance,
      &(*Self::MAX_DISTANCE_RANGE.start()..=self.max_distance),
    );
  }

  /// Returns the reason the engine would refuse the parameters, if any.
  fn get_defect(&self) -> Option<&'static str> {
    if ![
      self.min_distance,
      self.max_distance,
      self.base_volume,
      self.max_ai_distance,
    ]
    .iter()
    .all(|value| value.is_finite())
    {
      return Some("X-Ray sound parameters must be finite numbers");
    }

    if self.max_distance < Self::MINIMUM_MAX_DISTANCE || self.max_ai_distance < Self::MINIMUM_MAX_DISTANCE {
      return Some("X-Ray sound maximum and maximum AI distances must be at least 0.1");
    }

    None
  }

  fn clamp_value(value: f32, range: &RangeInclusive<f32>) -> f32 {
    value.clamp(*range.start(), *range.end())
  }
}

impl Default for XraySoundParameters {
  /// Returns the defaults of `SoundSourceInfo`, which `ESoundThumbnail` also starts with.
  fn default() -> Self {
    Self {
      min_distance: 1.0,
      max_distance: 300.0,
      base_volume: 1.0,
      game_type: XraySoundGameType::default(),
      max_ai_distance: 300.0,
    }
  }
}
