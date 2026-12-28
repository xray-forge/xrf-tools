//! Key editing of a post-process effect, as the SDK's editor does it through `CPostProcessParam`.

use xray_animation_envelope::AnimationEnvelope;

use crate::ppe_color_channel::PpeColorChannel;
use crate::ppe_color_map::PpeColorMap;
use crate::ppe_file::PpeFile;
use crate::ppe_parameter::PpeParameter;

impl PpeFile {
  /// Tolerance in seconds for matching a time to a key, as `FindKey` in `CPostProcessParam`'s `add_value`,
  /// `update_value` and `get_value`.
  pub const KEY_FIND_EPSILON: f32 = 0.01;

  /// Returns the envelope of a parameter's channel; the channel is ignored for a parameter that is not a colour.
  ///
  /// `None` for the colour map influence of an effect without a colour map.
  pub fn get_envelope(&self, parameter: PpeParameter, channel: PpeColorChannel) -> Option<&AnimationEnvelope> {
    Some(match parameter {
      PpeParameter::BaseColor => self.base_color.get_channel(channel),
      PpeParameter::AddColor => self.add_color.get_channel(channel),
      PpeParameter::GrayColor => self.gray_color.get_channel(channel),
      PpeParameter::GrayValue => &self.gray_value,
      PpeParameter::Blur => &self.blur,
      PpeParameter::DualityHorizontal => &self.duality_horizontal,
      PpeParameter::DualityVertical => &self.duality_vertical,
      PpeParameter::NoiseIntensity => &self.noise_intensity,
      PpeParameter::NoiseGranularity => &self.noise_granularity,
      PpeParameter::NoiseFps => &self.noise_fps,
      PpeParameter::ColorMapInfluence => &self.color_map.as_ref()?.influence,
    })
  }

  /// Returns the envelope [`Self::get_envelope`] finds, for editing.
  ///
  /// Asking for the influence gives an effect without a colour map one, which makes it version 2.
  pub fn get_envelope_mut(&mut self, parameter: PpeParameter, channel: PpeColorChannel) -> &mut AnimationEnvelope {
    match parameter {
      PpeParameter::BaseColor => self.base_color.get_channel_mut(channel),
      PpeParameter::AddColor => self.add_color.get_channel_mut(channel),
      PpeParameter::GrayColor => self.gray_color.get_channel_mut(channel),
      PpeParameter::GrayValue => &mut self.gray_value,
      PpeParameter::Blur => &mut self.blur,
      PpeParameter::DualityHorizontal => &mut self.duality_horizontal,
      PpeParameter::DualityVertical => &mut self.duality_vertical,
      PpeParameter::NoiseIntensity => &mut self.noise_intensity,
      PpeParameter::NoiseGranularity => &mut self.noise_granularity,
      PpeParameter::NoiseFps => &mut self.noise_fps,
      PpeParameter::ColorMapInfluence => &mut self.color_map.get_or_insert_with(PpeColorMap::default).influence,
    }
  }

  /// Sets the key at `time` to `value`, inserting it where there is none, as `CPostProcessParam::add_value`.
  ///
  /// Either way the key loses its tension, continuity and bias.
  pub fn insert_key(&mut self, parameter: PpeParameter, channel: PpeColorChannel, time: f32, value: f32) {
    let envelope: &mut AnimationEnvelope = self.get_envelope_mut(parameter, channel);

    envelope.insert_key(time, value);

    if let Some(index) = envelope.find_key(time, Self::KEY_FIND_EPSILON) {
      let interpolation = &mut envelope.keys[index].interpolation;

      interpolation.tension = 0.0;
      interpolation.continuity = 0.0;
      interpolation.bias = 0.0;
    }
  }

  /// Removes the key at `time`, from all three channels of a colour, as `CPostProcessParam::delete_value`.
  pub fn delete_key(&mut self, parameter: PpeParameter, time: f32) {
    if parameter.is_color() {
      for channel in PpeColorChannel::ALL {
        self.get_envelope_mut(parameter, channel).delete_key(time);
      }
    } else if parameter != PpeParameter::ColorMapInfluence || self.color_map.is_some() {
      self.get_envelope_mut(parameter, PpeColorChannel::Red).delete_key(time);
    }
  }

  /// Returns the key times of a parameter, as `get_key_time` lists them; for a colour, only its red channel's.
  pub fn get_key_times(&self, parameter: PpeParameter) -> Vec<f32> {
    self
      .get_envelope(parameter, PpeColorChannel::Red)
      .map(|envelope| envelope.keys.iter().map(|key| key.time).collect())
      .unwrap_or_default()
  }
}
