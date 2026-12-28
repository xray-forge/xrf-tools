use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};

/// Stored width of an evaluation function's real numbers: the result range and every weight.
///
/// The SDK's builder writes either (`DOUBLE_DATA_FORMAT` and `FLOAT_DATA_FORMAT` in `utils/efc/fitter.cpp`), narrowing
/// with a plain cast. The engine's `vfLoadEF` ignores the field and reads floats, so a double file loads as garbage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EfdDataFormat {
  /// Eight-byte reals, as the builder fits them.
  Double,
  /// Four-byte reals, the layout of every shipped function and the only one the engine reads.
  Float,
}

impl EfdDataFormat {
  /// Returns the format a header's `u32` names.
  ///
  /// # Errors
  ///
  /// Returns an error for a value the builder never writes.
  pub fn from_value(value: u32) -> XrfResult<Self> {
    match value {
      0 => Ok(Self::Double),
      1 => Ok(Self::Float),
      _ => Err(XrfError::unsupported(format!(
        "Unexpected evaluation function data format {value}, the builder writes only 0 (double) and 1 (float)"
      ))),
    }
  }

  /// Returns the `u32` a header stores for this format.
  pub const fn to_value(self) -> u32 {
    match self {
      Self::Double => 0,
      Self::Float => 1,
    }
  }

  /// Returns whether the engine reads a function in this format correctly.
  pub const fn is_engine_readable(self) -> bool {
    matches!(self, Self::Float)
  }

  /// Returns the bytes one real occupies.
  pub const fn get_real_size(self) -> u64 {
    match self {
      Self::Double => 8,
      Self::Float => 4,
    }
  }

  /// Reads one real at this format's width.
  pub(crate) fn read_real<D: ChunkDataSource>(self, reader: &mut ChunkReader<D>) -> XrfResult<f64> {
    Ok(match self {
      Self::Double => reader.read_f64()?,
      Self::Float => f64::from(reader.read_f32()?),
    })
  }

  /// Writes one real at this format's width, narrowing it for the float layout as the builder's cast does.
  pub(crate) fn write_real(self, writer: &mut ChunkWriter, value: f64) -> XrfResult {
    match self {
      Self::Double => writer.write_f64(value)?,
      Self::Float => writer.write_f32(value as f32)?,
    }

    Ok(())
  }
}
