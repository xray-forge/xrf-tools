use serde::{Deserialize, Serialize};
use xrf_animation_envelope::{AnimationChannel, AnimationEnvelope};
use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::ppe_color_channel::PpeColorChannel;

/// One colour parameter of a post-process effect, `CPostProcessColor`. By default a zero base and no keys, as
/// `CPostProcessColor` starts one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PpeColor {
  /// `m_fBase`, stored ahead of the envelopes and never read at runtime - `update` assembles the colour from the
  /// three envelopes alone.
  pub base: f32,
  pub red: AnimationEnvelope,
  pub green: AnimationEnvelope,
  pub blue: AnimationEnvelope,
}

impl PpeColor {
  pub fn get_channel(&self, channel: PpeColorChannel) -> &AnimationEnvelope {
    match channel {
      PpeColorChannel::Red => &self.red,
      PpeColorChannel::Green => &self.green,
      PpeColorChannel::Blue => &self.blue,
    }
  }

  pub fn get_channel_mut(&mut self, channel: PpeColorChannel) -> &mut AnimationEnvelope {
    match channel {
      PpeColorChannel::Red => &mut self.red,
      PpeColorChannel::Green => &mut self.green,
      PpeColorChannel::Blue => &mut self.blue,
    }
  }

  /// Reads a colour, `CPostProcessColor::load`.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends inside one of the three envelopes.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      base: reader.read_f32()?,
      red: AnimationEnvelope::read::<D>(reader)?,
      green: AnimationEnvelope::read::<D>(reader)?,
      blue: AnimationEnvelope::read::<D>(reader)?,
    })
  }

  /// Writes a colour, `CPostProcessColor::save`.
  ///
  /// # Errors
  ///
  /// Returns an error when an envelope carries more keys than its `u16` count holds.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_f32(self.base)?;

    for envelope in self.get_envelopes() {
      envelope.write(writer)?;
    }

    Ok(())
  }

  /// The three channels' envelopes, in the order the format stores and the engine assembles them.
  pub fn get_envelopes(&self) -> [&AnimationEnvelope; 3] {
    PpeColorChannel::ALL.map(|channel| self.get_channel(channel))
  }

  /// The three channels under their own names, in the order the file stores them.
  pub fn get_channels(&self) -> [AnimationChannel<'_>; 3] {
    PpeColorChannel::ALL.map(|channel| AnimationChannel::new(channel.get_name(), self.get_channel(channel)))
  }

  /// The three channels' values at a time in seconds, `CPostProcessColor::update`: what the effect adds to the
  /// identity's colour, with `base` playing no part.
  pub fn evaluate(&self, time: f32) -> [f32; 3] {
    self.get_envelopes().map(|channel| channel.evaluate(time))
  }

  /// Seconds the longest of the three channels spans, `CPostProcessColor::get_length`.
  pub fn get_length_seconds(&self) -> f32 {
    self
      .get_envelopes()
      .into_iter()
      .filter_map(AnimationEnvelope::get_duration_seconds)
      .fold(0.0, f32::max)
  }

  /// Keys across all three channels.
  pub fn get_keys_count(&self) -> usize {
    self.get_envelopes().into_iter().map(|channel| channel.keys.len()).sum()
  }
}
