use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_animation_envelope::{AnimationChannel, AnimationEnvelope};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::ppe_color::PpeColor;
use crate::ppe_color_map::PpeColorMap;
use crate::ppe_named_color::PpeNamedColor;
use crate::ppe_parameter::PpeParameter;

/// Post-process effect, `.ppe`: the parameters of `BasicPostProcessAnimator` (`pp_params`), in stored order.
///
/// The default is a version 1 effect without keys, as `BasicPostProcessAnimator::Create` starts one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PpeFile {
  /// `pp_base_color`, added to the identity's base colour.
  pub base_color: PpeColor,
  /// `pp_add_color`, added to the identity's add colour.
  pub add_color: PpeColor,
  /// `pp_gray_color`, added to the identity's gray colour.
  pub gray_color: PpeColor,
  /// `pp_gray_value`, the amount of gray.
  pub gray_value: AnimationEnvelope,
  /// `pp_blur`.
  pub blur: AnimationEnvelope,
  /// `pp_dual_h`, the horizontal doubling of the screen.
  pub duality_horizontal: AnimationEnvelope,
  /// `pp_dual_v`, the vertical doubling of the screen.
  pub duality_vertical: AnimationEnvelope,
  /// `pp_noise_i`.
  pub noise_intensity: AnimationEnvelope,
  /// `pp_noise_g`.
  pub noise_granularity: AnimationEnvelope,
  /// `pp_noise_f`, the noise's frames per second, in hundredths.
  pub noise_fps: AnimationEnvelope,
  /// `pp_cm_influence` and its gradient, which only version 2 carries; it decides [`Self::get_version`].
  pub color_map: Option<PpeColorMap>,
}

impl PpeFile {
  /// First version, which ends after the noise parameters.
  pub const FIRST_VERSION: u32 = 1;

  /// Version that appended the colour grading.
  pub const COLOR_MAP_VERSION: u32 = 2;

  /// Version `BasicPostProcessAnimator::Save` writes, `POSTPROCESS_FILE_VERSION`.
  pub const CURRENT_VERSION: u32 = Self::COLOR_MAP_VERSION;

  /// Versions the crate reads and writes.
  pub const SUPPORTED_VERSIONS: [u32; 2] = [Self::FIRST_VERSION, Self::COLOR_MAP_VERSION];

  /// Reads an effect from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or is not a valid effect.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Post process effect file was not read")?)
  }

  /// Reads an effect from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a valid effect.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read(&mut ChunkReader::from_file(file)?)
  }

  /// Reads an effect from bytes, such as an archived entry's.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a valid effect.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads an effect from a reader at its first byte, as `BasicPostProcessAnimator::Load`.
  ///
  /// The engine reads any version below 2 as version 1 and any other as version 2, and ignores bytes past the colour
  /// map. Both are refused here, since writing such a file back would change its version or drop its tail.
  ///
  /// # Errors
  ///
  /// Returns an error for an unsupported version, or a payload that does not match the parameters its version declares.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let version: u32 = reader.read_u32()?;

    if !Self::SUPPORTED_VERSIONS.contains(&version) {
      return Err(XrfError::unsupported(format!(
        "Unexpected post process effect version {version} on read, only versions {:?} are implemented",
        Self::SUPPORTED_VERSIONS
      )));
    }

    let effect: Self = Self {
      base_color: PpeColor::read::<D>(reader)?,
      add_color: PpeColor::read::<D>(reader)?,
      gray_color: PpeColor::read::<D>(reader)?,
      gray_value: AnimationEnvelope::read::<D>(reader)?,
      blur: AnimationEnvelope::read::<D>(reader)?,
      duality_horizontal: AnimationEnvelope::read::<D>(reader)?,
      duality_vertical: AnimationEnvelope::read::<D>(reader)?,
      noise_intensity: AnimationEnvelope::read::<D>(reader)?,
      noise_granularity: AnimationEnvelope::read::<D>(reader)?,
      noise_fps: AnimationEnvelope::read::<D>(reader)?,
      color_map: if version >= Self::COLOR_MAP_VERSION {
        // As in the extended tree's `fade_in_out.ppe`, whose colour map the engine reads from the memory after the
        // file.
        if reader.is_ended() {
          return Err(XrfError::invalid(format!(
            "Post process effect of version {version} ends before its colour map, which the engine then reads past \
             the end of the file"
          )));
        }

        Some(PpeColorMap::read::<D>(reader)?)
      } else {
        None
      },
    };

    reader.ensure_read("Expect all data to be read from post process effect file")?;

    Ok(effect)
  }

  /// Writes the effect in its own version, where the engine's save always writes version 2.
  ///
  /// # Errors
  ///
  /// Returns an error when an envelope carries more keys than its `u16` count holds.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.get_version())?;

    for parameter in self.get_colors() {
      parameter.color.write(writer)?;
    }

    for value in self.get_values() {
      value.envelope.write(writer)?;
    }

    if let Some(color_map) = &self.color_map {
      color_map.write(writer)?;
    }

    Ok(())
  }
}

impl PpeFile {
  /// Returns the version: 2 with a colour grading, and 1 without.
  pub const fn get_version(&self) -> u32 {
    if self.color_map.is_some() {
      Self::COLOR_MAP_VERSION
    } else {
      Self::FIRST_VERSION
    }
  }

  /// Returns the three colour parameters with their display names, in stored order.
  pub const fn get_colors(&self) -> [PpeNamedColor<'_>; 3] {
    [
      PpeNamedColor {
        name: PpeParameter::BaseColor.get_name(),
        color: &self.base_color,
      },
      PpeNamedColor {
        name: PpeParameter::AddColor.get_name(),
        color: &self.add_color,
      },
      PpeNamedColor {
        name: PpeParameter::GrayColor.get_name(),
        color: &self.gray_color,
      },
    ]
  }

  /// Returns the seven scalar parameters with their display names, in stored order.
  pub fn get_values(&self) -> [AnimationChannel<'_>; 7] {
    [
      AnimationChannel::new(PpeParameter::GrayValue.get_name(), &self.gray_value),
      AnimationChannel::new(PpeParameter::Blur.get_name(), &self.blur),
      AnimationChannel::new(PpeParameter::DualityHorizontal.get_name(), &self.duality_horizontal),
      AnimationChannel::new(PpeParameter::DualityVertical.get_name(), &self.duality_vertical),
      AnimationChannel::new(PpeParameter::NoiseIntensity.get_name(), &self.noise_intensity),
      AnimationChannel::new(PpeParameter::NoiseGranularity.get_name(), &self.noise_granularity),
      AnimationChannel::new(PpeParameter::NoiseFps.get_name(), &self.noise_fps),
    ]
  }

  /// Returns every envelope, in stored order.
  pub fn get_envelopes(&self) -> impl Iterator<Item = &AnimationEnvelope> {
    self
      .get_colors()
      .into_iter()
      .flat_map(|parameter| parameter.color.get_envelopes())
      .chain(self.get_values().into_iter().map(|value| value.envelope))
      .chain(self.color_map.as_ref().map(|color_map| &color_map.influence))
  }

  /// Returns every envelope with its display name, in stored order: each colour's channels, such as `base color red`,
  /// the scalars, then the colour grading's influence.
  pub fn get_channels(&self) -> Vec<AnimationChannel<'_>> {
    let colors = self.get_colors().into_iter().flat_map(|parameter| {
      parameter
        .color
        .get_channels()
        .map(|channel| AnimationChannel::new(format!("{} {}", parameter.name, channel.name), channel.envelope))
    });
    let influence = self
      .color_map
      .as_ref()
      .map(|color_map| AnimationChannel::new(PpeColorMap::INFLUENCE_NAME, &color_map.influence));

    colors.chain(self.get_values()).chain(influence).collect()
  }

  /// Returns the effect's length in seconds, as `BasicPostProcessAnimator::GetLength`.
  ///
  /// It is the longest span from a parameter's first key to its last, not the time of the last key.
  pub fn get_length_seconds(&self) -> f32 {
    self
      .get_envelopes()
      .filter_map(AnimationEnvelope::get_duration_seconds)
      .fold(0.0, f32::max)
  }

  /// Returns the number of keys across every parameter.
  pub fn get_keys_count(&self) -> usize {
    self.get_envelopes().map(|envelope| envelope.keys.len()).sum()
  }

  /// Returns whether any parameter has a key.
  pub fn is_keyed(&self) -> bool {
    self.get_envelopes().any(|envelope| !envelope.keys.is_empty())
  }
}
