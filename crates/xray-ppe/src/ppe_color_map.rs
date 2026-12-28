use serde::{Deserialize, Serialize};
use xray_animation_envelope::AnimationEnvelope;
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::ppe_parameter::PpeParameter;

/// Colour grading of a post-process effect, which version 2 appends.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PpeColorMap {
  /// Share of the graded colour mixed in over time, `pp_cm_influence`.
  pub influence: AnimationEnvelope,
  /// Gradient texture the grading samples, `cm_tex1`; empty in an effect that grades nothing.
  pub texture: String,
}

impl PpeColorMap {
  /// Display name of the influence channel.
  pub const INFLUENCE_NAME: &'static str = PpeParameter::ColorMapInfluence.get_name();

  /// Reads the colour grading of a version 2 effect.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends inside the envelope or before the texture name terminates.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      influence: AnimationEnvelope::read::<D>(reader)?,
      texture: reader.read_w1251_string()?,
    })
  }

  /// Writes the colour grading.
  ///
  /// # Errors
  ///
  /// Returns an error when the envelope carries more keys than its `u16` count holds.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.influence.write(writer)?;
    writer.write_w1251_string(&self.texture)?;

    Ok(())
  }

  /// Returns whether the effect names a grading texture, whatever its influence.
  pub fn is_used(&self) -> bool {
    !self.texture.is_empty()
  }
}
