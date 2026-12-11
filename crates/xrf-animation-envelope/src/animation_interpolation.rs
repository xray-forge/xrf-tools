use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead};
use xrf_error::XrfResult;

/// The curve parameters every key carries, `st_Key`'s tension, continuity, bias and `param`. Zero by default, as
/// `st_Key::st_Key` leaves them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimationInterpolation {
  pub tension: f32,
  pub continuity: f32,
  pub bias: f32,
  pub parameters: [f32; 4],
}

impl AnimationInterpolation {
  /// The low end of the range a key's curve parameters are quantised across, `st_Key::Load_2`'s `-32`.
  const PARAMETER_MINIMUM: f32 = -32.0;

  /// The high end of the range a key's curve parameters are quantised across, `st_Key::Load_2`'s `32`.
  const PARAMETER_MAXIMUM: f32 = 32.0;

  /// Bytes the quantised form occupies: seven `u16`.
  pub const SERIALIZED_SIZE: u64 = 7 * 2;

  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      tension: reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
      continuity: reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
      bias: reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
      parameters: [
        reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
        reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
        reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
        reader.read_f32_q16(Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?,
      ],
    })
  }

  pub(crate) fn read_wide<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      tension: reader.read_f32()?,
      continuity: reader.read_f32()?,
      bias: reader.read_f32()?,
      parameters: [
        reader.read_f32()?,
        reader.read_f32()?,
        reader.read_f32()?,
        reader.read_f32()?,
      ],
    })
  }

  pub(crate) fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_f32_q16(self.tension, Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?;
    writer.write_f32_q16(self.continuity, Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?;
    writer.write_f32_q16(self.bias, Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?;

    for parameter in self.parameters {
      writer.write_f32_q16(parameter, Self::PARAMETER_MINIMUM, Self::PARAMETER_MAXIMUM)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkReader, ChunkWriter};
  use xrf_error::XrfResult;

  use crate::animation_interpolation::AnimationInterpolation;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AnimationInterpolation = AnimationInterpolation {
      tension: -32.0,
      continuity: 32.0,
      bias: -32.0,
      parameters: [32.0, -32.0, 32.0, -32.0],
    };
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 14);
    assert_eq!(writer.buffer, [0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0]);

    let mut reader = ChunkReader::from_vec(writer.buffer)?;

    assert_eq!(AnimationInterpolation::read(&mut reader)?, original);
    reader.ensure_read("Expect all interpolation parameters to be read")?;

    Ok(())
  }

  #[test]
  fn test_quantized_bytes_round_trip() -> XrfResult {
    let bytes: Vec<u8> = vec![0, 0, 1, 0, 255, 127, 0, 128, 254, 255, 255, 255, 0, 64];
    let mut reader = ChunkReader::from_vec(bytes.clone())?;
    let interpolation: AnimationInterpolation = AnimationInterpolation::read(&mut reader)?;
    let values: [f32; 7] = [
      interpolation.tension,
      interpolation.continuity,
      interpolation.bias,
      interpolation.parameters[0],
      interpolation.parameters[1],
      interpolation.parameters[2],
      interpolation.parameters[3],
    ];
    let expected: [f32; 7] = [-32.0, -31.999_023, -0.000_488, 0.000_488, 31.999_023, 32.0, -15.999_756];

    for (value, expected) in values.into_iter().zip(expected) {
      assert!((value - expected).abs() < 0.000_01, "Expected {expected}, got {value}");
    }

    reader.ensure_read("Expect all quantized parameters to be read")?;

    let mut writer: ChunkWriter = ChunkWriter::new();

    interpolation.write(&mut writer)?;

    assert_eq!(writer.buffer, bytes);

    Ok(())
  }

  #[test]
  fn test_read_wide() -> XrfResult {
    let bytes: Vec<u8> = [-1.25_f32, 2.5, -3.75, 4.0, -5.5, 6.25, 33.5]
      .into_iter()
      .flat_map(f32::to_le_bytes)
      .collect();
    let mut reader = ChunkReader::from_vec(bytes)?;

    assert_eq!(
      AnimationInterpolation::read_wide(&mut reader)?,
      AnimationInterpolation {
        tension: -1.25,
        continuity: 2.5,
        bias: -3.75,
        parameters: [4.0, -5.5, 6.25, 33.5],
      }
    );
    reader.ensure_read("Expect all wide interpolation parameters to be read")?;

    Ok(())
  }

  #[test]
  fn test_read_truncated_parameters() -> XrfResult {
    for length in 1..14 {
      let mut reader = ChunkReader::from_vec(vec![0; length])?;

      assert!(AnimationInterpolation::read(&mut reader).is_err());
    }

    for length in 1..28 {
      let mut reader = ChunkReader::from_vec(vec![0; length])?;

      assert!(AnimationInterpolation::read_wide(&mut reader).is_err());
    }

    Ok(())
  }
}
